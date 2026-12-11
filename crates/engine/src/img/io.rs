//! Texture file reading and writing.
//!
//! * TGA: read with the `image` crate (RLE + either origin), written as
//!   uncompressed 32-bit top-left origin (what the game and our Python
//!   pipelines use).
//! * DDS: the UI atlases we edit are uncompressed 32-bit with channel masks;
//!   read and written here without extra dependencies. Block-compressed DDS
//!   files (item icons etc.) are never edited and are copied byte-for-byte.

use anyhow::{bail, Context, Result};
use image::RgbaImage;
use std::path::Path;

pub fn read_texture(path: &Path) -> Result<RgbaImage> {
    let data = crate::disk::read(path).with_context(|| format!("reading {}", path.display()))?;
    decode_texture(&data, path)
}

pub fn decode_texture(data: &[u8], path: &Path) -> Result<RgbaImage> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "dds" => decode_dds(data),
        "tga" => Ok(image::load_from_memory_with_format(data, image::ImageFormat::Tga)?.to_rgba8()),
        _ => Ok(image::load_from_memory(data)?.to_rgba8()),
    }
}

pub fn encode_texture(img: &RgbaImage, name: &str) -> Vec<u8> {
    if name.to_ascii_lowercase().ends_with(".dds") {
        encode_dds(img)
    } else {
        encode_tga(img)
    }
}

pub fn encode_tga(img: &RgbaImage) -> Vec<u8> {
    let (w, h) = img.dimensions();
    let mut out = Vec::with_capacity(18 + (w * h * 4) as usize);
    out.extend_from_slice(&[0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    out.extend_from_slice(&(w as u16).to_le_bytes());
    out.extend_from_slice(&(h as u16).to_le_bytes());
    out.push(32);
    out.push(0x28); // 8 alpha bits, top-left origin
    for p in img.pixels() {
        out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
    }
    out
}

fn u32le(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

pub fn decode_dds(d: &[u8]) -> Result<RgbaImage> {
    if d.len() < 128 || &d[0..4] != b"DDS " {
        bail!("not a DDS file");
    }
    let h = u32le(d, 12);
    let w = u32le(d, 16);
    let pf_flags = u32le(d, 80);
    let bits = u32le(d, 88);
    let masks = [u32le(d, 92), u32le(d, 96), u32le(d, 100), u32le(d, 104)];
    if pf_flags & 0x4 != 0 {
        bail!("block-compressed DDS is not editable");
    }
    if bits != 32 {
        bail!("unsupported DDS bit depth {bits}");
    }
    let has_alpha = pf_flags & 0x1 != 0;
    let need = 128 + (w * h * 4) as usize;
    if d.len() < need {
        bail!("truncated DDS");
    }
    let ch = |px: u32, m: u32| -> u8 {
        if m == 0 {
            return 0;
        }
        let shift = m.trailing_zeros();
        let max = m >> shift;
        (((px & m) >> shift) * 255 / max.max(1)) as u8
    };
    let mut img = RgbaImage::new(w, h);
    for (i, p) in img.pixels_mut().enumerate() {
        let px = u32le(d, 128 + i * 4);
        p.0 = [
            ch(px, masks[0]),
            ch(px, masks[1]),
            ch(px, masks[2]),
            if has_alpha { ch(px, masks[3]) } else { 255 },
        ];
    }
    Ok(img)
}

/// Uncompressed A8R8G8B8, no mipmaps (same as the Python pipeline's ImageMagick call).
pub fn encode_dds(img: &RgbaImage) -> Vec<u8> {
    let (w, h) = img.dimensions();
    let mut hd = vec![0u8; 128];
    hd[0..4].copy_from_slice(b"DDS ");
    let put = |hd: &mut Vec<u8>, o: usize, v: u32| hd[o..o + 4].copy_from_slice(&v.to_le_bytes());
    put(&mut hd, 4, 124);
    put(&mut hd, 8, 0x1 | 0x2 | 0x4 | 0x8 | 0x1000); // caps|height|width|pitch|pixelformat
    put(&mut hd, 12, h);
    put(&mut hd, 16, w);
    put(&mut hd, 20, w * 4);
    put(&mut hd, 76, 32);
    put(&mut hd, 80, 0x41); // RGB | ALPHAPIXELS
    put(&mut hd, 88, 32);
    put(&mut hd, 92, 0x00ff_0000);
    put(&mut hd, 96, 0x0000_ff00);
    put(&mut hd, 100, 0x0000_00ff);
    put(&mut hd, 104, 0xff00_0000);
    put(&mut hd, 108, 0x1000); // DDSCAPS_TEXTURE
    let mut out = hd;
    out.reserve((w * h * 4) as usize);
    for p in img.pixels() {
        out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut img = RgbaImage::new(3, 2);
        for (i, p) in img.pixels_mut().enumerate() {
            p.0 = [i as u8 * 40, 255 - i as u8, 7, 100 + i as u8];
        }
        let t = image::load_from_memory_with_format(&encode_tga(&img), image::ImageFormat::Tga).unwrap().to_rgba8();
        assert_eq!(t, img);
        assert_eq!(decode_dds(&encode_dds(&img)).unwrap(), img);
    }
}
