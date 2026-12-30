use windowseat::{
    collision, diagnostic, director, geography, navigation, presets, render, scene, simulation,
    transport, weather, world,
};
mod audio;
mod cli;
#[cfg(test)]
mod native_checks;
mod output;
mod persistence;
mod review;
mod terminal;
use cli::Options;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use output::{Encoder, Placement};
use persistence::State;
use presets::{Camera, Mode};
use render::Renderer;
use simulation::{Engine, Ride};
use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use terminal::{Metrics, Screen};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn benchmark(opt: &Options, count: usize) -> Result<()> {
    let mut ride = opt.ride.clone();
    let mut engine = Engine::new(&ride);
    let mut renderer = Renderer::new(&ride, opt.cache);
    let mut encoder = Encoder::new(opt.encoding);
    let mut rgb = Vec::new();
    let mut metrics = Metrics::with_samples(true);
    let mut sink = std::fs::File::create("/dev/null")?;
    let placement = Placement::fit(opt.resolution, (120, 34), (0, 0));
    let (width, height) = opt.resolution;
    let (cpu, _) = terminal::resources();
    let start = Instant::now();
    for frame in 0..count {
        let mark = Instant::now();
        engine.advance(&mut ride, opt.ride.elapsed + frame as f64 / 30.0);
        renderer.frame(&ride, width, height, &mut rgb);
        metrics.record_generation(mark.elapsed());
        let mark = Instant::now();
        let id = 2 + u32::from(opt.double_buffer && frame % 2 == 1);
        let old = (opt.double_buffer && frame > 0).then_some(5 - id);
        encoder.frame(&rgb, opt.resolution, placement, id, old)?;
        metrics.record_encoding(mark.elapsed());
        let mark = Instant::now();
        sink.write_all(&encoder.packet)?;
        sink.write_all(b"\x1b[?2026l")?;
        metrics.record_transfer(mark.elapsed());
        metrics.bytes += encoder.packet.len();
        metrics.frames += 1;
    }
    print!("{width}x{height} {:?} (/dev/null) · ", opt.encoding);
    metrics.print(start, cpu);
    println!(
        "Average Kitty packet {:.1} KiB",
        metrics.bytes as f64 / count as f64 / 1024.0
    );
    Ok(())
}

fn simulate(opt: &Options, seconds: f64) -> Result<()> {
    let mut ride = opt.ride.clone();
    let mut engine = Engine::new(&ride);
    engine.advance(&mut ride, opt.ride.elapsed);
    let mut world = world::World::for_ride(&ride);
    let mut peak = 0;
    let mut stops = 0;
    let mut last_station = None;
    let mut last = ride.pose().point;
    let mut meters = 0.0;
    let initial_clock = ride.clock();
    let mut timeline = opt.timeline.then(review::Timeline::default);
    for step in 0..=seconds.ceil() as u64 {
        engine.advance(&mut ride, opt.ride.elapsed + (step as f64).min(seconds));
        let point = ride.pose().point;
        if ride.mode == Mode::Train && point.x < last.x {
            return Err(format!("Route moved backward at {} seconds", ride.elapsed).into());
        }
        meters += (point.x - last.x).hypot(point.z - last.z);
        last = point;
        if ride.mode == Mode::Train {
            let journey = ride.train();
            if !ride.still
                && journey.dwell_left > 0.0
                && Some(journey.current.number) != last_station
            {
                stops += 1;
                last_station = Some(journey.current.number);
            }
            if let Some(timeline) = &mut timeline {
                timeline.sample(&ride, &world, &journey);
            }
        }
        world.load(point.x);
        peak = peak.max(world.count());
        if peak > world::CACHE_LIMIT {
            return Err("Chunk cache exceeded its limit".into());
        }
    }
    if let Some(timeline) = timeline {
        timeline.finish(ride.elapsed);
    }
    println!("seed {} generation {} · {seconds:.0}s simulated · {:.1} km covered · {stops} stops · {peak} cached chunks peak · clock {} to {}",
        ride.seed, world::GENERATION, meters/1000.0,clock_text(initial_clock),clock_text(ride.clock()));
    Ok(())
}

fn clock_text(minutes: f32) -> String {
    let minute = minutes.floor() as u32;
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

fn route_text(ride: &Ride, rate: f64, paused: bool) -> String {
    let weather = weather::conditions(ride).name;
    let clock = clock_text(ride.clock());
    let speed = if paused || ride.still { 0.0 } else { rate };
    if ride.mode != Mode::Train {
        let pose = ride.pose();
        if ride.mode == Mode::Lookout {
            return format!(
                "lookout · {:.1}, {:+.1} m · bearing {:.0}° · {clock} · {weather} · seed {}",
                pose.point.x, pose.point.z, pose.heading, ride.seed
            );
        }
        let control = if let Some(contact) = ride.obstruction() {
            if ride.traffic_release(contact).is_some() {
                "car pulling over".to_string()
            } else {
                format!("waiting at {}", contact.obstacle)
            }
        } else if ride.navigation.is_some_and(|nav| nav.course.is_some()) {
            "manual".to_string()
        } else {
            "following".to_string()
        };
        let altitude = geography::Geography::new(ride.seed, ride.region).elevation(pose.point);
        if ride.landscape == presets::Landscape::Shore {
            return format!(
                "{} · {control} · {:.0} km/h · shore · {clock} · {weather} · seed {}",
                ride.mode,
                pose.speed * 3.6 * speed,
                ride.seed
            );
        }
        let stations = transport::around(ride.seed, ride.region, pose.point.x);
        let nearest = stations
            .iter()
            .min_by(|a, b| {
                (a.x - pose.point.x)
                    .abs()
                    .total_cmp(&(b.x - pose.point.x).abs())
            })
            .unwrap();
        return format!(
            "{} · {control} · {:.0} km/h · bearing {:03}° · km {:.1}, {:+.0} m · elev {altitude:.0} m · {} {:.1} km · {clock} · {weather} · seed {}",
            ride.mode,pose.speed*3.6*speed,pose.heading.rem_euclid(360.0).round() as u16 % 360,
            pose.point.x/1000.0,pose.point.z,nearest.name,(nearest.x-pose.point.x).abs()/1000.0,ride.seed
        );
    }
    let train = ride.train();
    let moving = train.speed * 3.6 * speed;
    if train.dwell_left > 0.0 {
        format!(
            "{} · departure in {:.0}s · {clock} · {weather} · seed {}",
            train.current.name,
            train.dwell_left / rate.max(0.25),
            ride.seed
        )
    } else {
        let eta = (train.eta / rate.max(0.25)).round() as u64;
        format!(
            "{} → {} · {:.0} km/h · {:.1} km · {:02}:{:02} · {clock} · {weather} · seed {}",
            train.current.name,
            train.next.name,
            moving,
            (train.next.x - train.x) / 1000.0,
            eta / 60,
            eta % 60,
            ride.seed
        )
    }
}

fn wrap_overlay(message: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut columns = 0;
    for word in message.split_whitespace() {
        let word: String = word
            .chars()
            .filter(|ch| !ch.is_control())
            .take(width)
            .collect();
        let size = word.chars().count();
        let fits = columns + usize::from(columns != 0) + size <= width;
        if !fits {
            lines.push(String::new());
            columns = 0;
        }
        let line = lines.last_mut().expect("overlay has at least one line");
        if columns != 0 {
            line.push(' ');
            columns += 1;
        }
        line.push_str(&word);
        columns += size;
    }
    lines
}

fn save_snapshot(ride: &Ride, resolution: (u32, u32)) -> Result<PathBuf> {
    let (w, h) = resolution;
    let mut rgb = Vec::new();
    Renderer::new(ride, true).frame(ride, w, h, &mut rgb);
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let path = PathBuf::from(format!("windowseat-{}-{stamp}.png", ride.seed));
    output::png(&path, w, h, &rgb)?;
    Ok(path)
}

struct Playback {
    anchor: Instant,
    at: f64,
    rate: f64,
    paused: bool,
}

impl Playback {
    fn elapsed(&self, now: Instant) -> f64 {
        if self.paused {
            self.at
        } else {
            self.at + now.duration_since(self.anchor).as_secs_f64() * self.rate
        }
    }

    fn set(&mut self, now: Instant, at: f64) {
        self.anchor = now;
        self.at = at;
    }
}

fn advance_playback(
    engine: &mut Engine,
    recording: &mut Option<windowseat::experience::Sampler>,
    ride: &mut Ride,
    elapsed: f64,
) -> Result<()> {
    if let Some(sampler) = recording {
        let camera = ride.camera;
        let old_mode = ride.mode;
        *ride = sampler.state_at(elapsed.max(sampler.recording().initial.elapsed))?;
        if ride.mode == old_mode {
            ride.camera = camera;
        }
    } else {
        engine.advance(ride, elapsed);
    }
    Ok(())
}

fn ride(opt: &Options) -> Result<()> {
    configure_live_rendering_threads();
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [
        signal_hook::consts::SIGINT,
        signal_hook::consts::SIGTERM,
        signal_hook::consts::SIGHUP,
    ] {
        signal_hook::flag::register(signal, Arc::clone(&stop))?;
    }
    let mut screen = Screen::enter(opt.check_graphics)?;
    let mut placement = screen.placement(opt.resolution)?;
    let mut ride = opt.ride.clone();
    let mut engine = Engine::new(&ride);
    let mut recording = opt.recording.clone().map(|r| r.prepare()).transpose()?;
    let mut internal = Vec::new();
    let mut native = Vec::new();
    let mut renderer = render::LiveView::new(&ride, opt.cache);
    let mut encoder = Encoder::new(opt.encoding);
    let mut metrics = Metrics::with_samples(opt.frames.is_some());
    let mut old = None;
    let mut refresh = true;
    let mut overlay = false;
    let mut toast: Option<(String, Instant)> = None;
    let mut previous_contact = None;
    let mut text_rows = 0u16;
    let (cpu, _) = terminal::resources();
    let start = Instant::now();
    let mut play = Playback {
        anchor: start,
        at: ride.elapsed,
        rate: 1.0,
        paused: false,
    };
    let mut next = start;
    let period = Duration::from_secs_f64(1.0 / 30.0);
    let dir = opt
        .state_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map_or_else(std::env::temp_dir, |p| p.to_path_buf());
    let mut audio = audio::Audio::new(opt.volume, dir);
    while !stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        advance_playback(&mut engine, &mut recording, &mut ride, play.elapsed(now))?;
        let contact = ride.obstruction();
        if contact != previous_contact {
            if let Some(contact) = contact {
                let message = if ride.traffic_release(contact).is_some() {
                    "Car pulling over".to_string()
                } else {
                    format!("Stopped · {} ahead · R to turn around", contact.obstacle)
                };
                toast = Some((message, now + Duration::from_secs(3)));
                refresh = true;
            } else if previous_contact
                .is_some_and(|contact| ride.traffic_release(contact).is_some())
            {
                toast = Some(("Road clear".into(), now + Duration::from_secs(2)));
                refresh = true;
            }
            previous_contact = contact;
        }
        if toast.as_ref().is_some_and(|(_, until)| now >= *until) {
            toast = None;
            refresh = true;
        }
        if now >= next && (refresh || !play.paused || renderer.changing()) {
            let mark = Instant::now();
            let id = screen.ids[if opt.double_buffer {
                metrics.frames % 2
            } else {
                0
            }];
            let scene = renderer.frame(&ride, now, opt.resolution, &mut internal);
            if let Err(error) = audio.update(&ride, &scene, play.rate, !play.paused) {
                toast = Some((error.to_string(), now + Duration::from_secs(5)));
                audio.volume = 0.;
                audio.stop();
            }
            let resolution = placement.native.unwrap_or(opt.resolution);
            let rgb = if resolution == opt.resolution {
                &internal
            } else {
                output::resize_nearest(&internal, opt.resolution, &mut native, resolution);
                &native
            };
            metrics.record_generation(mark.elapsed());
            let mark = Instant::now();
            encoder.frame(rgb, resolution, placement, id, old.filter(|old| *old != id))?;
            if overlay || toast.is_some() || text_rows != 0 {
                let row = placement.y.saturating_add(placement.rows).max(1);
                let message = if let Some((text, _)) = &toast {
                    Some(text.clone())
                } else if overlay {
                    Some(route_text(&ride, play.rate, play.paused))
                } else {
                    None
                };
                let width = placement.terminal_cols.saturating_sub(2).max(1) as usize;
                let lines = message.map_or_else(Vec::new, |text| wrap_overlay(&text, width));
                let count = (lines.len() as u16).min(row);
                for i in 0..text_rows.max(count) {
                    write!(
                        encoder.packet,
                        "\x1b[{};1H\x1b[2K",
                        row.saturating_sub(i).max(1)
                    )?;
                }
                for (i, line) in lines.into_iter().take(count as usize).enumerate() {
                    let y = row - count + 1 + i as u16;
                    write!(
                        encoder.packet,
                        "\x1b[{y};1H\x1b[48;2;31;28;45m\x1b[38;2;240;216;194m {line} \x1b[0m"
                    )?;
                }
                text_rows = count;
            }
            metrics.record_encoding(mark.elapsed());
            let mark = Instant::now();
            {
                let mut out = screen.out.lock();
                out.write_all(&encoder.packet)?;
                out.write_all(b"\x1b[?2026l")?;
                out.flush()?;
            }
            let flushed = Instant::now();
            metrics.record_transfer(flushed.duration_since(mark));
            metrics.record_flush(flushed, ride.elapsed, play.paused);
            metrics.bytes += encoder.packet.len();
            metrics.frames += 1;
            old = Some(id);
            // Coalesce input and resize events and never catch up in bursts.
            next = now + period;
            refresh = false;
            if opt.frames == Some(metrics.frames) {
                break;
            }
        }
        let wait = if play.paused && !refresh && !renderer.changing() {
            period
        } else {
            next.saturating_duration_since(Instant::now())
        };
        let event = match event::poll(wait) {
            Ok(true) => event::read(),
            Ok(false) => continue,
            Err(error) => Err(error),
        };
        match event {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error.into()),
            Ok(Event::Resize(..)) => {
                screen.clear()?;
                placement = screen.placement(opt.resolution)?;
                old = None;
                text_rows = 0;
                refresh = true;
            }
            Ok(Event::Key(key)) if key.kind != KeyEventKind::Release => {
                let now = Instant::now();
                advance_playback(&mut engine, &mut recording, &mut ride, play.elapsed(now))?;
                let mut message = None;
                let old_camera = ride.camera;
                let old_mode = ride.mode;
                if matches!(
                    key.code,
                    KeyCode::Left | KeyCode::Right | KeyCode::Char('g' | 'G' | 'n' | 'N')
                ) {
                    audio.stop();
                }
                match key.code {
                    KeyCode::Char('q' | 'Q') | KeyCode::Esc => break,
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                    KeyCode::Char(' ') => {
                        play.paused = !play.paused;
                        if play.paused {
                            audio.stop();
                        }
                    }
                    KeyCode::Tab => overlay = !overlay,
                    KeyCode::Left => {
                        ride.elapsed = (ride.elapsed - 30.0).max(
                            recording
                                .as_ref()
                                .map_or(0., |r| r.recording().initial.elapsed),
                        )
                    }
                    KeyCode::Right => ride.elapsed = (ride.elapsed + 30.0).min(1.0e12),
                    KeyCode::Up => play.rate = (play.rate * 1.5).min(8.0),
                    KeyCode::Down => play.rate = (play.rate / 1.5).max(0.25),
                    KeyCode::Char(key @ '1'..='9') => {
                        let Some(camera) = Camera::by_id(key as u32 - '1' as u32) else {
                            continue;
                        };
                        ride.camera = camera;
                    }
                    KeyCode::Char('c' | 'C') => ride.change_mode(Mode::Cycle),
                    KeyCode::Char('o' | 'O') => ride.change_mode(Mode::Lookout),
                    KeyCode::Char('t' | 'T') if !ride.landscape.supports(Mode::Train) => {
                        message = Some("The shore has no rail route".into())
                    }
                    KeyCode::Char('t' | 'T') => ride.change_mode(Mode::Train),
                    KeyCode::Char('w' | 'W') => ride.change_mode(Mode::Walk),
                    KeyCode::Char('d' | 'D') => ride.change_mode(Mode::Drive),
                    KeyCode::Char('a' | 'A') => ride.change_mode(Mode::Sail),
                    KeyCode::Char('j' | 'J') if ride.mode.steerable() => ride.steer(-12.0, 0.0),
                    KeyCode::Char('l' | 'L') if ride.mode.steerable() => ride.steer(12.0, 0.0),
                    KeyCode::Char('i' | 'I') if ride.mode.steerable() => ride.steer(0.0, 0.20),
                    KeyCode::Char('k' | 'K') if ride.mode.steerable() => ride.steer(0.0, -0.20),
                    KeyCode::Char('f' | 'F') if ride.mode.steerable() => {
                        if ride.navigation.is_some_and(|nav| nav.course.is_some()) {
                            ride.follow();
                            message = Some("Following the route".into());
                        } else {
                            ride.steer(0.0, 0.0);
                            message = Some("Manual steering".into());
                        }
                    }
                    KeyCode::Char('r' | 'R') if ride.mode.steerable() => ride.turn_around(),
                    KeyCode::Char('g' | 'G') => {
                        ride.cycle_world();
                        message = Some(format!("World {}", ride.region));
                    }
                    KeyCode::Char('n' | 'N') => {
                        ride.seed = world::fresh_seed();
                        ride.elapsed = 0.0;
                        ride.reset_route();
                        message = Some(format!("Seed {}", ride.seed));
                    }
                    KeyCode::Char('b' | 'B') => {
                        if opt.save && opt.frames.is_none() {
                            message = Some(match State::record(&opt.state_path, &ride, true) {
                                Ok(number) => format!("Bookmark {number} saved"),
                                Err(error) => error.to_string(),
                            });
                        }
                    }
                    KeyCode::Char('s' | 'S') => {
                        message = Some(match save_snapshot(&ride, opt.resolution) {
                            Ok(path) => format!("Saved {}", path.display()),
                            Err(error) => error.to_string(),
                        });
                    }
                    KeyCode::Char('m' | 'M' | '-' | '_' | '+' | '=') => {
                        audio.volume = match key.code {
                            KeyCode::Char('-' | '_') => (audio.volume - 0.1).max(0.0),
                            KeyCode::Char('+' | '=') => (audio.volume + 0.1).min(1.0),
                            _ if audio.volume == 0.0 => 0.26,
                            _ => 0.0,
                        };
                        message = Some(format!("Ambience {:.0}%", audio.volume * 100.0));
                    }
                    _ => continue,
                }
                // Taking control branches from this instant. Camera and playback
                // changes leave the recorded input stream intact.
                if old_mode != ride.mode
                    || matches!(key.code, KeyCode::Char(ch) if "gGnNjJlLiIkKfFrR".contains(ch))
                {
                    recording = None;
                }
                let jump = matches!(
                    key.code,
                    KeyCode::Left | KeyCode::Right | KeyCode::Char('n' | 'N' | 'g' | 'G')
                ) || (ride.mode != Mode::Train
                    && matches!(key.code, KeyCode::Char('r' | 'R' | 'f' | 'F')));
                if old_mode != ride.mode || jump {
                    renderer.change(now, None);
                } else if old_camera != ride.camera {
                    renderer.change(now, Some(old_camera));
                }
                if let Some(message) = message {
                    toast = Some((message, now + Duration::from_secs(3)));
                }
                play.set(now, ride.elapsed);
                refresh = true;
            }
            _ => {}
        }
    }
    audio.stop();
    let (dropped, underruns) = audio.counters();
    drop(audio);
    drop(screen);
    if dropped + underruns > 0 {
        eprintln!("Audio dropped {dropped} cues, reported {underruns} underruns");
    }
    if opt.frames.is_some() {
        metrics.print(start, cpu);
    } else if opt.save {
        State::record(&opt.state_path, &ride, false)?;
    }
    Ok(())
}

/// Keep interactive rendering from fanning out across every available core.
/// Benchmarks retain Rayon defaults, and users can override the live limit with
/// RAYON_NUM_THREADS when their machine and display can use more workers.
fn configure_live_rendering_threads() {
    let requested = std::env::var("RAYON_NUM_THREADS").ok();
    let workers = live_worker_count(
        requested.as_deref(),
        std::thread::available_parallelism().map_or(1, |count| count.get()),
    );
    let _ = rayon::ThreadPoolBuilder::new()
        .num_threads(workers)
        .build_global();
}

fn live_worker_count(requested: Option<&str>, available: usize) -> usize {
    requested
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|&count| count > 0)
        .unwrap_or_else(|| available.min(2).max(1))
}

fn work() -> Result<()> {
    let Some((mut opt, state)) = cli::parse()? else {
        return Ok(());
    };
    if opt.share || opt.export.is_some() {
        let elapsed = opt.ride.elapsed;
        Engine::new(&opt.ride).advance(&mut opt.ride, elapsed);
    }
    if opt.list {
        for (i, ride) in state.bookmarks.iter().enumerate() {
            println!("{}. {}", i + 1, persistence::moment(ride));
        }
    } else if opt.share {
        println!("{}", persistence::moment(&opt.ride));
    } else if let Some(path) = &opt.export {
        let mut rgb = Vec::new();
        let (w, h) = opt.resolution;
        if opt.diagnostic {
            let mut world = world::World::for_ride(&opt.ride);
            let scene = scene::Scene::sample(&mut world, &opt.ride);
            diagnostic::DiagnosticRenderer::default().frame(&scene, w, h, &mut rgb);
        } else {
            Renderer::new(&opt.ride, opt.cache).frame(&opt.ride, w, h, &mut rgb);
        }
        output::png(path, w, h, &rgb)?;
        println!("{}", path.display());
    } else if let Some(count) = opt.benchmark {
        return benchmark(&opt, count);
    } else if let Some(seconds) = opt.simulate {
        return simulate(&opt, seconds);
    } else {
        return ride(&opt);
    }
    Ok(())
}

fn main() {
    if let Err(error) = work() {
        let _ = writeln!(io::stderr(), "windowseat: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod live_worker_tests {
    use super::live_worker_count;

    #[test]
    fn live_workers_default_to_two_and_allow_explicit_limits() {
        assert_eq!(live_worker_count(None, 8), 2);
        assert_eq!(live_worker_count(None, 1), 1);
        assert_eq!(live_worker_count(Some("1"), 8), 1);
        assert_eq!(live_worker_count(Some("4"), 8), 4);
        assert_eq!(live_worker_count(Some("0"), 8), 2);
        assert_eq!(live_worker_count(Some("invalid"), 8), 2);
    }
}
