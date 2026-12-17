use std::fmt;

const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const PNG_METADATA: &[&[u8; 4]] = &[b"tEXt", b"zTXt", b"iTXt", b"eXIf", b"tIME"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageError {
    UnknownFormat,
    Truncated,
    Malformed,
}

impl fmt::Display for ImageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::UnknownFormat => "not a PNG or JPEG file",
            Self::Truncated => "file ends in the middle of a block",
            Self::Malformed => "block structure is invalid",
        })
    }
}

impl std::error::Error for ImageError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stripped {
    pub bytes: Vec<u8>,
    pub removed: Vec<String>,
}

#[doc = "Removes metadata from a PNG or JPEG image.\n\n# Errors\n\nReturns `ImageError::UnknownFormat` for any other format, and `Truncated` or `Malformed` when the image structure is broken."]
pub fn strip(bytes: &[u8]) -> Result<Stripped, ImageError> {
    if bytes.starts_with(PNG_SIGNATURE) {
        strip_png(bytes)
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        strip_jpeg(bytes)
    } else {
        Err(ImageError::UnknownFormat)
    }
}

fn read_u32(bytes: &[u8], at: usize) -> Result<usize, ImageError> {
    let slice = bytes.get(at..at + 4).ok_or(ImageError::Truncated)?;
    let array: [u8; 4] = slice.try_into().map_err(|_| ImageError::Truncated)?;
    usize::try_from(u32::from_be_bytes(array)).map_err(|_| ImageError::Malformed)
}

fn read_u16(bytes: &[u8], at: usize) -> Result<usize, ImageError> {
    let slice = bytes.get(at..at + 2).ok_or(ImageError::Truncated)?;
    Ok(usize::from(u16::from_be_bytes([slice[0], slice[1]])))
}

fn strip_png(bytes: &[u8]) -> Result<Stripped, ImageError> {
    let mut output = PNG_SIGNATURE.to_vec();
    let mut removed = Vec::new();
    let mut index = PNG_SIGNATURE.len();
    loop {
        let length = read_u32(bytes, index)?;
        let end = index
            .checked_add(12)
            .and_then(|base| base.checked_add(length))
            .ok_or(ImageError::Malformed)?;
        let chunk = bytes.get(index..end).ok_or(ImageError::Truncated)?;
        let kind = &chunk[4..8];
        if PNG_METADATA.iter().any(|name| name.as_slice() == kind) {
            removed.push(String::from_utf8_lossy(kind).into_owned());
        } else {
            output.extend_from_slice(chunk);
        }
        index = end;
        if kind == b"IEND" {
            return Ok(Stripped {
                bytes: output,
                removed,
            });
        }
    }
}

fn jpeg_marker_name(marker: u8) -> String {
    match marker {
        0xE1 => String::from("APP1 EXIF or XMP"),
        0xED => String::from("APP13 IPTC"),
        0xFE => String::from("COM"),
        other => format!("APP{}", other - 0xE0),
    }
}

fn is_jpeg_metadata(marker: u8, payload: &[u8]) -> bool {
    match marker {
        0xE0 => !(payload.starts_with(b"JFIF\0") || payload.starts_with(b"JFXX\0")),
        0xE2 => !payload.starts_with(b"ICC_PROFILE\0"),
        0xEE => !payload.starts_with(b"Adobe"),
        0xE1..=0xEF | 0xFE => true,
        _ => false,
    }
}

fn entropy_end(bytes: &[u8], start: usize) -> Result<usize, ImageError> {
    let mut index = start;
    loop {
        let offset = bytes
            .get(index..)
            .and_then(|rest| rest.iter().position(|&byte| byte == 0xFF))
            .ok_or(ImageError::Truncated)?;
        index += offset;
        match bytes.get(index + 1) {
            None => return Err(ImageError::Truncated),
            Some(0x00 | 0xD0..=0xD7 | 0xFF) => index += 1,
            Some(_) => return Ok(index),
        }
    }
}

fn strip_jpeg(bytes: &[u8]) -> Result<Stripped, ImageError> {
    let mut output = vec![0xFF, 0xD8];
    let mut removed = Vec::new();
    let mut index = 2;
    loop {
        if bytes.get(index) != Some(&0xFF) {
            return Err(if index >= bytes.len() {
                ImageError::Truncated
            } else {
                ImageError::Malformed
            });
        }
        while bytes.get(index + 1) == Some(&0xFF) {
            index += 1;
        }
        let marker = *bytes.get(index + 1).ok_or(ImageError::Truncated)?;
        match marker {
            0xD9 => {
                output.extend_from_slice(&[0xFF, 0xD9]);
                return Ok(Stripped {
                    bytes: output,
                    removed,
                });
            }
            0xDA => {
                let length = read_u16(bytes, index + 2)?;
                let header_end = index + 2 + length;
                let end = entropy_end(bytes, header_end)?;
                output.extend_from_slice(bytes.get(index..end).ok_or(ImageError::Truncated)?);
                index = end;
            }
            0x01 | 0xD0..=0xD7 => {
                output.extend_from_slice(&[0xFF, marker]);
                index += 2;
            }
            _ => {
                let length = read_u16(bytes, index + 2)?;
                if length < 2 {
                    return Err(ImageError::Malformed);
                }
                let end = index + 2 + length;
                let segment = bytes.get(index..end).ok_or(ImageError::Truncated)?;
                if is_jpeg_metadata(marker, &segment[4..]) {
                    removed.push(jpeg_marker_name(marker));
                } else {
                    output.extend_from_slice(segment);
                }
                index = end;
            }
        }
    }
}
