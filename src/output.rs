use base64::{engine::general_purpose::STANDARD, Engine};
use flate2::{Compress, Compression, FlushCompress, Status};
use std::io::{self, Write};
pub use windowseat::png::png;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Encoding {
    Raw,
    Zlib,
}

pub struct Encoder {
    parts: Vec<(Compress, Vec<u8>)>,
    compressed: Vec<u8>,
    encoded: Vec<u8>,
    pub packet: Vec<u8>,
    pub encoding: Encoding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub x: u16,
    pub y: u16,
    pub cols: u16,
    pub rows: u16,
    pub terminal_cols: u16,
    pub native: Option<(u32, u32)>,
    pub offset: (u16, u16),
}

impl Placement {
    pub fn fit(resolution: (u32, u32), cells: (u16, u16), pixels: (u16, u16)) -> Self {
        let (cols, rows) = (cells.0.max(1), cells.1.max(1));
        let ratio = f64::from(resolution.0) / f64::from(resolution.1);
        let width = f64::from(pixels.0);
        let height = f64::from(pixels.1);
        if width >= f64::from(cols) && height >= f64::from(rows) {
            let h = height.min(width / ratio).min(2160.0).min(3840.0 / ratio);
            let w = (h * ratio).round().max(1.0);
            let h = h.round().max(1.0);
            let cell_w = width / f64::from(cols);
            let cell_h = height / f64::from(rows);
            let left = (width - w) * 0.5;
            let top = (height - h) * 0.5;
            return Self {
                x: (left / cell_w) as u16,
                y: (top / cell_h) as u16,
                cols: (w / cell_w).ceil() as u16,
                rows: (h / cell_h).ceil() as u16,
                terminal_cols: cols,
                native: Some((w as u32, h as u32)),
                offset: ((left % cell_w) as u16, (top % cell_h) as u16),
            };
        }
        let max_height = f64::from(rows) * 16.0;
        let max_width = f64::from(cols) * 8.0;
        let h = max_height.min(max_width / ratio);
        let c = (h * ratio / 8.0).round().clamp(1.0, f64::from(cols)) as u16;
        let r = (h / 16.0).round().clamp(1.0, f64::from(rows)) as u16;
        Self {
            x: (cols - c) / 2,
            y: (rows - r) / 2,
            cols: c,
            rows: r,
            terminal_cols: cols,
            native: None,
            offset: (0, 0),
        }
    }
}

pub fn resize_nearest(
    source: &[u8],
    (width, height): (u32, u32),
    target: &mut Vec<u8>,
    (w, h): (u32, u32),
) {
    let stride = w as usize * 3;
    let input_stride = width as usize * 3;
    target.resize(stride * h as usize, 0);
    let mut previous = usize::MAX;
    for y in 0..h as usize {
        let yy = y * height as usize / h as usize;
        if yy == previous {
            target.copy_within((y - 1) * stride..y * stride, y * stride);
            continue;
        }
        previous = yy;
        let row = &source[yy * input_stride..(yy + 1) * input_stride];
        for (x, pixel) in target[y * stride..(y + 1) * stride]
            .chunks_exact_mut(3)
            .enumerate()
        {
            let col = x * width as usize / w as usize * 3;
            pixel.copy_from_slice(&row[col..col + 3]);
        }
    }
}

impl Encoder {
    pub fn new(encoding: Encoding) -> Self {
        Self {
            parts: Vec::new(),
            compressed: Vec::new(),
            encoded: Vec::new(),
            packet: Vec::new(),
            encoding,
        }
    }

    // A sync flush ends on a byte boundary. Independent raw DEFLATE streams
    // can then share one zlib wrapper if only the final part sets BFINAL.
    fn compress_frame(&mut self, raw: &[u8]) -> io::Result<()> {
        use rayon::prelude::*;
        let count = (raw.len() / 196_608).clamp(1, rayon::current_num_threads().min(8));
        self.parts.resize_with(count, || {
            (Compress::new(Compression::fast(), false), Vec::new())
        });
        let size = raw.len().div_ceil(count).max(1);
        let encode = |(codec, bytes): &mut (Compress, Vec<u8>), input: &[u8], last: bool| {
            codec.reset();
            bytes.clear();
            bytes.reserve(input.len() + input.len() / 100 + 64);
            let flush = if last {
                FlushCompress::Finish
            } else {
                FlushCompress::Sync
            };
            let status = codec.compress_vec(input, bytes, flush)?;
            if codec.total_in() != input.len() as u64
                || bytes.len() == bytes.capacity()
                || status != if last { Status::StreamEnd } else { Status::Ok }
            {
                return Err(io::Error::other("Incomplete frame compression"));
            }
            Ok(())
        };
        self.parts
            .par_iter_mut()
            .enumerate()
            .try_for_each(|(i, part)| {
                let input = &raw[i * size..((i + 1) * size).min(raw.len())];
                encode(part, input, i + 1 == count)
            })?;
        self.compressed.clear();
        self.compressed.extend_from_slice(&[0x78, 0x01]);
        for (_, bytes) in &self.parts {
            self.compressed.extend_from_slice(bytes);
        }
        self.compressed
            .extend_from_slice(&simd_adler32::adler32(&raw).to_be_bytes());
        Ok(())
    }

    pub fn frame(
        &mut self,
        raw: &[u8],
        (width, height): (u32, u32),
        placement: Placement,
        id: u32,
        old: Option<u32>,
    ) -> io::Result<()> {
        self.packet.clear();
        let data = if self.encoding == Encoding::Zlib {
            self.compress_frame(raw)?;
            &self.compressed[..]
        } else {
            raw
        };
        self.encoded.resize(data.len().div_ceil(3) * 4, 0);
        STANDARD
            .encode_slice(data, &mut self.encoded)
            .map_err(io::Error::other)?;
        let chunks = self.encoded.len().div_ceil(4096);
        let Placement {
            x,
            y,
            cols,
            rows,
            offset: (ox, oy),
            ..
        } = placement;
        write!(self.packet, "\x1b[?2026h\x1b[{};{}H", y + 1, x + 1)?;
        for (index, chunk) in self.encoded.chunks(4096).enumerate() {
            let more = u8::from(index + 1 < chunks);
            if index == 0 {
                let compression = if self.encoding == Encoding::Zlib {
                    ",o=z"
                } else {
                    ""
                };
                write!(self.packet, "\x1b_Ga=T,f=24,s={width},v={height},i={id},p=1,C=1,q=2,z=-1,m={more}{compression}")?;
                if placement.native.is_some() {
                    write!(self.packet, ",X={ox},Y={oy};")?;
                } else {
                    write!(self.packet, ",c={cols},r={rows};")?;
                }
            } else {
                write!(self.packet, "\x1b_Gm={more};")?;
            }
            self.packet.extend_from_slice(chunk);
            self.packet.extend_from_slice(b"\x1b\\");
        }
        if let Some(old) = old {
            delete(&mut self.packet, old)?;
        }
        Ok(())
    }
}

pub fn delete(out: &mut impl Write, id: u32) -> io::Result<()> {
    write!(out, "\x1b_Ga=d,d=I,i={id},q=2;\x1b\\")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn frame_stream_round_trips_across_worker_and_size_changes() {
        let mut encoder = Encoder::new(Encoding::Zlib);
        let mut state = 1984_u64;
        let mut raw = vec![0; 960 * 540 * 3];
        for byte in &mut raw {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            *byte = (state >> 56) as u8;
        }
        for workers in [4, 1, 3] {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(workers)
                .build()
                .unwrap();
            for input in [&raw[..], &raw[..320 * 180 * 3], &raw[..raw.len() - 3]] {
                pool.install(|| encoder.compress_frame(input)).unwrap();
                let mut decoder = flate2::read::ZlibDecoder::new(&encoder.compressed[..]);
                let mut result = Vec::new();
                decoder.read_to_end(&mut result).unwrap();
                assert_eq!(decoder.total_in(), encoder.compressed.len() as u64);
                assert!(result == input);
            }
            raw.fill(42);
        }
    }
}
