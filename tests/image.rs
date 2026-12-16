use deslop::image::{strip, ImageError};

fn png_chunk(kind: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut chunk = u32::try_from(data.len())
        .unwrap_or(0)
        .to_be_bytes()
        .to_vec();
    chunk.extend_from_slice(&kind);
    chunk.extend_from_slice(data);
    chunk.extend_from_slice(&[0, 0, 0, 0]);
    chunk
}

fn png(chunks: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    for chunk in chunks {
        bytes.extend_from_slice(chunk);
    }
    bytes
}

#[test]
fn png_text_and_exif_chunks_are_dropped() {
    let header = png_chunk(*b"IHDR", &[0; 13]);
    let data = png_chunk(*b"IDAT", &[1, 2, 3]);
    let end = png_chunk(*b"IEND", &[]);
    let dirty = png(&[
        header.clone(),
        png_chunk(*b"tEXt", b"Author\0me"),
        png_chunk(*b"eXIf", &[9; 8]),
        data.clone(),
        end.clone(),
    ]);
    let result = strip(&dirty).unwrap_or_else(|error| unreachable!("{error}"));
    assert_eq!(result.bytes, png(&[header, data, end]));
    assert_eq!(result.removed, vec!["tEXt", "eXIf"]);
}

#[test]
fn truncated_png_is_an_error() {
    let dirty = png(&[png_chunk(*b"IHDR", &[0; 13])]);
    assert_eq!(strip(&dirty[..dirty.len() - 3]), Err(ImageError::Truncated));
}

fn segment(marker: u8, data: &[u8]) -> Vec<u8> {
    let length = u16::try_from(data.len() + 2).unwrap_or(0).to_be_bytes();
    let mut bytes = vec![0xFF, marker, length[0], length[1]];
    bytes.extend_from_slice(data);
    bytes
}

#[test]
fn jpeg_exif_and_comment_are_dropped_and_scan_is_kept() {
    let jfif = segment(0xE0, b"JFIF\0");
    let icc = segment(0xE2, b"ICC_PROFILE\0x");
    let scan = [0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22, 0xFF, 0xD9];
    let mut dirty = vec![0xFF, 0xD8];
    dirty.extend(&jfif);
    dirty.extend(segment(0xE1, b"Exif\0\0gps"));
    dirty.extend(segment(0xFE, b"made by a tool"));
    dirty.extend(&icc);
    dirty.extend(scan);
    let result = strip(&dirty).unwrap_or_else(|error| unreachable!("{error}"));
    let mut expected = vec![0xFF, 0xD8];
    expected.extend(jfif);
    expected.extend(icc);
    expected.extend(scan);
    assert_eq!(result.bytes, expected);
    assert_eq!(result.removed.len(), 2);
}

#[test]
fn unknown_bytes_are_rejected() {
    assert_eq!(strip(b"GIF89a"), Err(ImageError::UnknownFormat));
}

#[test]
fn jpeg_with_bad_length_is_malformed() {
    assert_eq!(
        strip(&[0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x01]),
        Err(ImageError::Malformed)
    );
}

#[test]
fn jpeg_trailer_after_end_is_dropped() {
    let mut dirty = vec![0xFF, 0xD8];
    dirty.extend(segment(0xE0, b"JFIF\0"));
    dirty.extend([0xFF, 0xDA, 0x00, 0x02, 0x11, 0xFF, 0x00, 0x22, 0xFF, 0xD9]);
    dirty.extend(b"hidden trailer");
    let result = strip(&dirty).unwrap_or_else(|error| unreachable!("{error}"));
    assert!(result.bytes.ends_with(&[0x22, 0xFF, 0xD9]));
}

#[test]
fn jpeg_mpf_in_app2_and_foreign_app0_are_dropped() {
    let mut dirty = vec![0xFF, 0xD8];
    dirty.extend(segment(0xE0, b"OTHER"));
    dirty.extend(segment(0xE2, b"MPF\0data"));
    dirty.extend([0xFF, 0xD9]);
    let result = strip(&dirty).unwrap_or_else(|error| unreachable!("{error}"));
    assert_eq!(result.bytes, vec![0xFF, 0xD8, 0xFF, 0xD9]);
    assert_eq!(result.removed.len(), 2);
}
