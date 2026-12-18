use flate2::Compression;
use std::io::{self, Write};
use std::path::Path;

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
