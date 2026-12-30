use crate::output::{self, Placement};
use crossterm::{
    cursor::{Hide, Show},
    execute,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};

pub struct Screen {
    pub out: io::Stdout,
    pub ids: [u32; 2],
    entered: bool,
}

impl Screen {
    pub fn enter(check_graphics: bool) -> io::Result<Self> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(io::Error::other(
                "Open Windowseat in Ghostty or use --export to render a PNG.",
            ));
        }
        terminal::enable_raw_mode()?;
        let first = std::process::id().saturating_mul(2).max(2);
        let mut screen = Self {
            out: io::stdout(),
            ids: [first, first + 1],
            entered: false,
        };
        // Orca advertises Kitty uploads in the environment and does not answer the query.
        let advertised = std::env::var("ORCA_IMAGE_PROTOCOL").is_ok_and(|value| value == "kitty");
        if check_graphics && !advertised && !graphics_available(&mut screen.out)? {
            return Err(io::Error::other(
                "Kitty graphics are unavailable. Open Windowseat in Ghostty or use --export FILE.png.",
            ));
        }
        screen.entered = true;
        execute!(
            screen.out,
            EnterAlternateScreen,
            Hide,
            Clear(ClearType::All)
        )?;
        Ok(screen)
    }

    pub fn placement(&self, resolution: (u32, u32)) -> io::Result<Placement> {
        let cells = terminal::size()?;
        let pixels = terminal::window_size()
            .map(|size| (size.width, size.height))
            .unwrap_or_default();
        Ok(Placement::fit(resolution, cells, pixels))
    }

    pub fn clear(&mut self) -> io::Result<()> {
        for id in self.ids {
            output::delete(&mut self.out, id)?;
        }
        execute!(self.out, Clear(ClearType::All))
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        if self.entered {
            let _ = self.out.write_all(b"\x1b[?2026l");
            for id in self.ids {
                let _ = output::delete(&mut self.out, id);
            }
            let _ = execute!(self.out, Show, LeaveAlternateScreen);
        }
        let _ = terminal::disable_raw_mode();
    }
}

fn graphics_available(out: &mut impl Write) -> io::Result<bool> {
    const REPLY: &[u8] = b"\x1b_Gi=31;";
    out.write_all(b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[c")?;
    out.flush()?;
    let deadline = Instant::now() + Duration::from_millis(250);
    let mut buffer = [0; 512];
    let mut received = 0;
    let mut graphics = None;
    let mut fd = libc::pollfd {
        fd: libc::STDIN_FILENO,
        events: libc::POLLIN,
        revents: 0,
    };
    while received < buffer.len() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        // Read the short terminal response before crossterm starts polling for input events.
        let ready = unsafe { libc::poll(&mut fd, 1, remaining.as_millis().max(1) as i32) };
        if ready < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        if ready == 0 || fd.revents & libc::POLLIN == 0 {
            break;
        }
        let tail = &mut buffer[received..];
        // The read is bounded by the remaining capacity of the response buffer.
        let count = unsafe { libc::read(fd.fd, tail.as_mut_ptr().cast(), tail.len()) };
        if count < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        if count == 0 {
            break;
        }
        received += count as usize;
        let input = &buffer[..received];
        if let Some(start) = input.windows(REPLY.len()).position(|bytes| bytes == REPLY) {
            let status = &input[start + REPLY.len()..];
            if let Some(end) = status.windows(2).position(|bytes| bytes == b"\x1b\\") {
                graphics = Some(&status[..end] == b"OK");
            }
        }
        if input.split(|&byte| byte == b'\x1b').any(|sequence| {
            sequence.strip_prefix(b"[?").is_some_and(|attributes| {
                attributes
                    .iter()
                    .find(|byte| !byte.is_ascii_digit() && **byte != b';')
                    == Some(&b'c')
            })
        }) {
            return Ok(graphics.unwrap_or(false));
        }
    }
    // Some compatible hosts forward images but omit terminal query responses.
    Ok(graphics.unwrap_or(true))
}

#[derive(Default)]
pub struct Metrics {
    pub generation: std::time::Duration,
    pub encoding: std::time::Duration,
    pub transfer: std::time::Duration,
    pub bytes: usize,
    pub frames: usize,
    generation_samples: Vec<std::time::Duration>,
    encoding_samples: Vec<std::time::Duration>,
    transfer_samples: Vec<std::time::Duration>,
    capture_samples: bool,
    last_flush: Option<Instant>,
    intervals: Vec<Duration>,
    longest: Option<(Duration, f64)>,
}

impl Metrics {
    pub fn with_samples(capture_samples: bool) -> Self {
        Self {
            capture_samples,
            ..Self::default()
        }
    }

    pub fn record_generation(&mut self, elapsed: std::time::Duration) {
        self.generation += elapsed;
        if self.capture_samples {
            self.generation_samples.push(elapsed);
        }
    }

    pub fn record_encoding(&mut self, elapsed: std::time::Duration) {
        self.encoding += elapsed;
        if self.capture_samples {
            self.encoding_samples.push(elapsed);
        }
    }

    pub fn record_transfer(&mut self, elapsed: std::time::Duration) {
        self.transfer += elapsed;
        if self.capture_samples {
            self.transfer_samples.push(elapsed);
        }
    }

    // Measure delivery to the terminal, including time spent waiting for the
    // next frame. Exclude startup and intentional pauses.
    pub fn record_flush(&mut self, now: Instant, elapsed: f64, paused: bool) {
        if paused || !self.capture_samples {
            self.last_flush = None;
            return;
        }
        if let Some(previous) = self.last_flush.replace(now) {
            let interval = now.duration_since(previous);
            self.intervals.push(interval);
            if self.longest.is_none_or(|(longest, _)| interval > longest) {
                self.longest = Some((interval, elapsed));
            }
        }
    }

    pub fn print(&self, start: std::time::Instant, cpu_start: f64) {
        if let Some((longest, elapsed)) = self.longest {
            println!(
                "{} terminal flush intervals · p50 {:.2} ms · p95 {:.2} ms · max {:.2} ms at {:.3}s",
                self.intervals.len(),
                percentile_ms(&self.intervals, 0.50),
                percentile_ms(&self.intervals, 0.95),
                longest.as_secs_f64() * 1000.0,
                elapsed,
            );
        }
        let wall = start.elapsed().as_secs_f64().max(0.000_001);
        let n = self.frames.max(1) as f64;
        let (cpu, peak) = resources();
        let terminal = std::env::var("TERM").unwrap_or_else(|_| "unknown".into());
        println!(
            "{} · {} frames in {:.2}s ({:.1} fps), generation {:.2} ms/frame (p50 {:.2}, p95 {:.2}), encoding {:.2} ms/frame (p50 {:.2}, p95 {:.2}), write {:.2} ms/frame (p50 {:.2}, p95 {:.2}), {:.2} MB/s, CPU {:.1}%, peak RSS {:.1} MiB",
            terminal,
            self.frames, wall, self.frames as f64 / wall,
            self.generation.as_secs_f64() * 1000.0 / n,
            percentile_ms(&self.generation_samples, 0.50),
            percentile_ms(&self.generation_samples, 0.95),
            self.encoding.as_secs_f64() * 1000.0 / n,
            percentile_ms(&self.encoding_samples, 0.50),
            percentile_ms(&self.encoding_samples, 0.95),
            self.transfer.as_secs_f64() * 1000.0 / n,
            percentile_ms(&self.transfer_samples, 0.50),
            percentile_ms(&self.transfer_samples, 0.95),
            self.bytes as f64 / wall / 1e6,
            (cpu - cpu_start) / wall * 100.0, peak as f64 / 1_048_576.0,
        );
    }
}

fn percentile_ms(samples: &[std::time::Duration], quantile: f64) -> f64 {
    let mut values: Vec<_> = samples
        .iter()
        .map(|sample| sample.as_secs_f64() * 1000.0)
        .collect();
    if values.is_empty() {
        return 0.0;
    }
    values.sort_unstable_by(f64::total_cmp);
    values[((values.len() - 1) as f64 * quantile).round() as usize]
}

pub fn resources() -> (f64, u64) {
    // getrusage writes a complete rusage on success.
    unsafe {
        let mut usage = std::mem::MaybeUninit::uninit();
        if libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) != 0 {
            return (0.0, 0);
        }
        let usage = usage.assume_init();
        let cpu = |time: libc::timeval| time.tv_sec as f64 + time.tv_usec as f64 / 1e6;
        let scale = if cfg!(target_os = "macos") { 1 } else { 1024 };
        (
            cpu(usage.ru_utime) + cpu(usage.ru_stime),
            usage.ru_maxrss as u64 * scale,
        )
    }
}

#[test]
fn flush_intervals_skip_pauses_and_retain_the_worst_journey_time() {
    let start = Instant::now();
    for enabled in [false, true] {
        let mut metrics = Metrics::with_samples(enabled);
        for (ms, paused) in [
            (0, false),
            (33, false),
            (100, false),
            (101, true),
            (5000, false),
            (5032, false),
        ] {
            metrics.record_flush(
                start + Duration::from_millis(ms),
                ms as f64 / 1000.0,
                paused,
            );
        }
        if enabled {
            assert_eq!(metrics.intervals.len(), 3);
            assert_eq!(percentile_ms(&metrics.intervals, 0.50), 33.0);
            assert_eq!(metrics.longest, Some((Duration::from_millis(67), 0.1)));
        } else {
            assert!(metrics.intervals.is_empty());
            assert!(metrics.longest.is_none());
        }
    }
}
