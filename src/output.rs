use base64::{engine::general_purpose::STANDARD, Engine};
use flate2::{Compress, Compression, FlushCompress, Status};
use std::io::{self, Write};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Encoding {
    Raw,
    Zlib,
}

pub struct Encoder {
    compression: Compress,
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
            compression: Compress::new(Compression::fast(), true),
            compressed: Vec::new(),
            encoded: Vec::new(),
            packet: Vec::new(),
            encoding,
        }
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
            self.compression.reset();
            self.compressed.clear();
            self.compressed.reserve(raw.len() + raw.len() / 100 + 64);
            let status =
                self.compression
                    .compress_vec(raw, &mut self.compressed, FlushCompress::Finish)?;
            if status != Status::StreamEnd {
                return Err(io::Error::other("Incomplete frame compression"));
            }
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

pub fn png(path: &Path, width: u32, height: u32, rgb: &[u8]) -> io::Result<()> {
    let mut image = Vec::new();
    let mut compressed = flate2::write::ZlibEncoder::new(Vec::new(), Compression::default());
    let mut sub = vec![0; width as usize * 3 + 1];
    sub[0] = 1;
    for row in rgb.chunks_exact(width as usize * 3) {
        sub[1..4].copy_from_slice(&row[..3]);
        for (index, &channel) in row.iter().enumerate().skip(3) {
            sub[index + 1] = channel.wrapping_sub(row[index - 3]);
        }
        compressed.write_all(&sub)?;
    }
    image.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut header = [0; 13];
    header[..4].copy_from_slice(&width.to_be_bytes());
    header[4..8].copy_from_slice(&height.to_be_bytes());
    header[8..10].copy_from_slice(&[8, 2]);
    chunk(&mut image, b"IHDR", &header)?;
    chunk(&mut image, b"IDAT", &compressed.finish()?)?;
    chunk(&mut image, b"IEND", &[])?;
    std::fs::write(path, image)
}

fn chunk(out: &mut impl Write, kind: &[u8; 4], bytes: &[u8]) -> io::Result<()> {
    let mut crc = crc32fast::Hasher::new();
    crc.update(kind);
    crc.update(bytes);
    out.write_all(&(bytes.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(bytes)?;
    out.write_all(&crc.finalize().to_be_bytes())
}
