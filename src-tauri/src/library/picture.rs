//! Comprueba una imagen elegida por la persona antes de copiarla.
//!
//! La firma y la cabecera tienen que ser coherentes con los bytes leídos.
//! No se descodifica el mapa de bits: una cabecera válida con píxeles rotos
//! puede pasar, y entonces la interfaz muestra el icono si WebView2 no la pinta.

use crate::tags::COVER_LIMIT;

const MAX_EDGE: u32 = 8192;
const MAX_PIXELS: u64 = 16_777_216;

const INVALID: &str = "El archivo no es una imagen admitida.";
const INCOMPLETE: &str = "La imagen está incompleta o dañada.";
const TOO_BIG: &str = "La imagen es demasiado grande.";

pub fn check_user_image(bytes: &[u8]) -> Result<&'static str, String> {
    if bytes.is_empty() || bytes.len() > COVER_LIMIT {
        return Err(INVALID.into());
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        check_jpeg(bytes)?;
        return Ok("jpg");
    }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        check_png(bytes)?;
        return Ok("png");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        check_gif(bytes)?;
        return Ok("gif");
    }
    if bytes.starts_with(b"BM") {
        check_bmp(bytes)?;
        return Ok("bmp");
    }
    Err(INVALID.into())
}

fn check_dims(width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err(INVALID.into());
    }
    if width > MAX_EDGE || height > MAX_EDGE || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(TOO_BIG.into());
    }
    Ok(())
}

fn check_jpeg(bytes: &[u8]) -> Result<(), String> {
    let mut index = 2;
    let mut saw_frame = false;
    while index < bytes.len() {
        if bytes[index] != 0xFF {
            return Err(INCOMPLETE.into());
        }
        index += 1;
        while index < bytes.len() && bytes[index] == 0xFF {
            index += 1;
        }
        if index >= bytes.len() {
            return Err(INCOMPLETE.into());
        }
        let marker = bytes[index];
        index += 1;
        if marker == 0xD9 {
            return if saw_frame {
                Ok(())
            } else {
                Err(INCOMPLETE.into())
            };
        }
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        if marker == 0x00 || marker == 0xD8 || index + 1 >= bytes.len() {
            return Err(INCOMPLETE.into());
        }
        let length = u16::from_be_bytes([bytes[index], bytes[index + 1]]) as usize;
        if length < 2 || index + length > bytes.len() {
            return Err(INCOMPLETE.into());
        }
        if is_sof(marker) {
            check_sof(&bytes[index..index + length])?;
            saw_frame = true;
        }
        if marker == 0xDA {
            return scan_entropy(&bytes[index + length..], saw_frame);
        }
        index += length;
    }
    Err(INCOMPLETE.into())
}

fn is_sof(marker: u8) -> bool {
    matches!(
        marker,
        0xC0 | 0xC1 | 0xC2 | 0xC3 | 0xC5 | 0xC6 | 0xC7 | 0xC9 | 0xCA | 0xCB | 0xCD | 0xCE | 0xCF
    )
}

fn check_sof(segment: &[u8]) -> Result<(), String> {
    if segment.len() < 8 {
        return Err(INCOMPLETE.into());
    }
    let height = u16::from_be_bytes([segment[3], segment[4]]);
    let width = u16::from_be_bytes([segment[5], segment[6]]);
    let components = segment[7] as usize;
    if components == 0 || segment.len() < 8 + components * 3 {
        return Err(INCOMPLETE.into());
    }
    check_dims(u32::from(width), u32::from(height))
}

fn scan_entropy(data: &[u8], saw_frame: bool) -> Result<(), String> {
    let mut index = 0;
    while index + 1 < data.len() {
        if data[index] != 0xFF {
            index += 1;
            continue;
        }
        let marker = data[index + 1];
        if marker == 0x00 || marker == 0xFF || (0xD0..=0xD7).contains(&marker) {
            index += 2;
            continue;
        }
        if marker == 0xD9 {
            return if saw_frame {
                Ok(())
            } else {
                Err(INCOMPLETE.into())
            };
        }
        return Err(INCOMPLETE.into());
    }
    Err(INCOMPLETE.into())
}

fn check_png(bytes: &[u8]) -> Result<(), String> {
    let mut index = 8;
    let mut saw_header = false;
    while index + 8 <= bytes.len() {
        let length = u32::from_be_bytes(bytes[index..index + 4].try_into().unwrap()) as usize;
        let kind = &bytes[index + 4..index + 8];
        let data_end = index + 8 + length;
        let chunk_end = data_end
            .checked_add(4)
            .ok_or_else(|| INCOMPLETE.to_string())?;
        if chunk_end > bytes.len() {
            return Err(INCOMPLETE.into());
        }
        if kind == b"IHDR" {
            if saw_header || length != 13 {
                return Err(INCOMPLETE.into());
            }
            let data = &bytes[index + 8..data_end];
            let width = u32::from_be_bytes(data[0..4].try_into().unwrap());
            let height = u32::from_be_bytes(data[4..8].try_into().unwrap());
            if !png_depth(data[9], data[8]) {
                return Err(INVALID.into());
            }
            check_dims(width, height)?;
            saw_header = true;
        }
        if kind == b"IEND" {
            if !saw_header || length != 0 || chunk_end != bytes.len() {
                return Err(INCOMPLETE.into());
            }
            return Ok(());
        }
        index = chunk_end;
    }
    Err(INCOMPLETE.into())
}

fn png_depth(color: u8, depth: u8) -> bool {
    match color {
        0 => matches!(depth, 1 | 2 | 4 | 8 | 16),
        2 | 4 | 6 => matches!(depth, 8 | 16),
        3 => matches!(depth, 1 | 2 | 4 | 8),
        _ => false,
    }
}

fn check_gif(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() < 13 {
        return Err(INCOMPLETE.into());
    }
    let width = u32::from(u16::from_le_bytes([bytes[6], bytes[7]]));
    let height = u32::from(u16::from_le_bytes([bytes[8], bytes[9]]));
    check_dims(width, height)?;
    let mut index: usize = 13;
    if bytes[10] & 0x80 != 0 {
        index = index
            .checked_add(color_table_size(bytes[10]))
            .filter(|next| *next <= bytes.len())
            .ok_or_else(|| INCOMPLETE.to_string())?;
    }
    while index < bytes.len() {
        match bytes[index] {
            0x3B => {
                return if index + 1 == bytes.len() {
                    Ok(())
                } else {
                    Err(INCOMPLETE.into())
                };
            }
            0x21 => {
                if index + 2 > bytes.len() {
                    return Err(INCOMPLETE.into());
                }
                index = skip_subblocks(bytes, index + 2)?;
            }
            0x2C => {
                if index + 10 > bytes.len() {
                    return Err(INCOMPLETE.into());
                }
                let packed = bytes[index + 9];
                index += 10;
                if packed & 0x80 != 0 {
                    index = index
                        .checked_add(color_table_size(packed))
                        .filter(|next| *next <= bytes.len())
                        .ok_or_else(|| INCOMPLETE.to_string())?;
                }
                if index >= bytes.len() {
                    return Err(INCOMPLETE.into());
                }
                index = skip_subblocks(bytes, index + 1)?;
            }
            _ => return Err(INCOMPLETE.into()),
        }
    }
    Err(INCOMPLETE.into())
}

fn color_table_size(packed: u8) -> usize {
    3 * (1usize << ((packed & 0x07) + 1))
}

fn skip_subblocks(bytes: &[u8], mut index: usize) -> Result<usize, String> {
    loop {
        if index >= bytes.len() {
            return Err(INCOMPLETE.into());
        }
        let size = bytes[index] as usize;
        index += 1;
        if size == 0 {
            return Ok(index);
        }
        index = index
            .checked_add(size)
            .filter(|next| *next <= bytes.len())
            .ok_or_else(|| INCOMPLETE.to_string())?;
    }
}

fn check_bmp(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() < 26 {
        return Err(INCOMPLETE.into());
    }
    let declared = u32::from_le_bytes(bytes[2..6].try_into().unwrap()) as usize;
    if declared != bytes.len() {
        return Err(INCOMPLETE.into());
    }
    let offset = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let header = u32::from_le_bytes(bytes[14..18].try_into().unwrap());
    let (width, height) = match header {
        12 => {
            let width = u32::from(u16::from_le_bytes([bytes[18], bytes[19]]));
            let height = u32::from(u16::from_le_bytes([bytes[20], bytes[21]]));
            (width, height)
        }
        40 | 108 | 124 => {
            let width = i32::from_le_bytes(bytes[18..22].try_into().unwrap());
            let height = i32::from_le_bytes(bytes[22..26].try_into().unwrap());
            if width <= 0 {
                return Err(INVALID.into());
            }
            (width as u32, height.unsigned_abs())
        }
        _ => return Err(INVALID.into()),
    };
    if offset < 14 + header as usize || offset > bytes.len() {
        return Err(INCOMPLETE.into());
    }
    check_dims(width, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg(height: u16, width: u16) -> Vec<u8> {
        let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 0x08];
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&[0x01, 0x01, 0x11, 0x00, 0xFF, 0xD9]);
        bytes
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
        bytes.extend_from_slice(&[0, 0, 0, 0]);
        bytes.extend_from_slice(&0u32.to_be_bytes());
        bytes.extend_from_slice(b"IEND");
        bytes.extend_from_slice(&[0, 0, 0, 0]);
        bytes
    }

    fn bmp(width: i32, height: i32, declared: u32) -> Vec<u8> {
        let mut bytes = vec![0u8; 58];
        bytes[0] = b'B';
        bytes[1] = b'M';
        bytes[2..6].copy_from_slice(&declared.to_le_bytes());
        bytes[10..14].copy_from_slice(&54u32.to_le_bytes());
        bytes[14..18].copy_from_slice(&40u32.to_le_bytes());
        bytes[18..22].copy_from_slice(&width.to_le_bytes());
        bytes[22..26].copy_from_slice(&height.to_le_bytes());
        bytes[26..28].copy_from_slice(&1u16.to_le_bytes());
        bytes[28..30].copy_from_slice(&24u16.to_le_bytes());
        bytes
    }

    #[test]
    fn signatures_decide_the_format_and_truncated_headers_fail() {
        assert_eq!(check_user_image(&jpeg(1, 1)).unwrap(), "jpg");
        assert_eq!(check_user_image(&png(2, 2)).unwrap(), "png");
        assert_eq!(
            check_user_image(b"GIF89a\x01\x00\x01\x00\x00\x00\x00;").unwrap(),
            "gif"
        );
        assert_eq!(check_user_image(&bmp(1, 1, 58)).unwrap(), "bmp");
        assert!(check_user_image(b"not-an-image").is_err());
        assert!(check_user_image(b"RIFF\x00\x00\x00\x00WEBP").is_err());
        assert!(check_user_image(b"II*\0\x00\x00\x00\x00").is_err());
        assert!(check_user_image(&jpeg(1, 1)[..jpeg(1, 1).len() - 2]).is_err());
        assert!(check_user_image(&png(1, 1)[..20]).is_err());
        assert!(check_user_image(b"GIF89a\x01\x00\x01\x00\x00\x00\x00,").is_err());
        assert!(check_user_image(&bmp(1, 1, 100)).is_err());
        assert!(check_user_image(b"BM\x00\x00").is_err());
    }

    #[test]
    fn oversized_dimensions_are_rejected_without_a_full_decode() {
        assert_eq!(check_user_image(&png(9000, 1)).unwrap_err(), TOO_BIG);
        assert_eq!(check_user_image(&jpeg(5000, 5000)).unwrap_err(), TOO_BIG);
        assert_eq!(check_user_image(&png(4096, 4096)).unwrap(), "png");
    }
}
