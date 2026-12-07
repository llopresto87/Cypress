//! Bounded, read-only decoding for local Reader images.

use crate::plant::{FileVersion, Plant};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

const ENCODED_LIMIT: u64 = 4 * 1024 * 1024;
const DECODED_LIMIT: usize = 16 * 1024 * 1024;
const SIDE_LIMIT: u32 = 4096;
const PIXEL_LIMIT: u32 = 4 * 1024 * 1024;

pub(crate) struct Pixels {
    pub(crate) data: Vec<u8>,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) channels: u8,
}

#[derive(Clone, Debug)]
pub(crate) struct Target {
    pub(crate) path: PathBuf,
    pub(crate) source: PathBuf,
    pub(crate) source_version: FileVersion,
}

pub(crate) struct Loaded {
    pub(crate) path: PathBuf,
    pub(crate) version: FileVersion,
    pub(crate) pixels: Pixels,
}

#[derive(Debug)]
pub(crate) enum LoadError {
    SourceInvalid,
    ImageUnavailable(String),
}

pub(crate) fn load(
    plant: &Plant,
    path: &Path,
    source: &Path,
    source_version: FileVersion,
    cancel: &AtomicBool,
) -> Result<Loaded, LoadError> {
    let source_is_current = || {
        plant
            .validate_document_version(source, source_version)
            .map_err(|_| LoadError::SourceInvalid)
    };
    let active = || check_active(cancel).map_err(|error| LoadError::ImageUnavailable(error.into()));
    active()?;
    source_is_current()?;
    let image = (|| {
        let (encoded, version) = plant
            .read_png(path, ENCODED_LIMIT)
            .map_err(|error| error.to_string())?;
        check_active(cancel)?;
        let pixels = decode_cancellable(&encoded, cancel)?;
        check_active(cancel)?;
        plant
            .validate_png_version(path, version)
            .map_err(|error| error.to_string())?;
        Ok(Loaded {
            path: path.to_owned(),
            version,
            pixels,
        })
    })();
    active()?;
    // The source may have disappeared while the asset was being read or
    // decoded. Report that first even if the asset failed independently.
    source_is_current()?;
    active()?;
    image.map_err(LoadError::ImageUnavailable)
}

fn check_active(cancel: &AtomicBool) -> Result<(), &'static str> {
    if cancel.load(Ordering::Acquire) {
        Err("Image load cancelled")
    } else {
        Ok(())
    }
}

const RAW_SCANLINE_LIMIT: usize = 36 * 1024 * 1024;
const MALFORMED: &str = "Malformed or incomplete PNG";

fn raw_scanline_bytes(header: &png::Info<'_>) -> usize {
    if !header.interlaced {
        return header.raw_row_length() * header.height as usize;
    }
    // PNG Adam7 pass origins and strides. Each nonempty pass has its own
    // filter byte and independently padded scanline for each of its rows.
    const PASSES: [(u32, u32, u32, u32); 7] = [
        (0, 0, 8, 8),
        (4, 0, 8, 8),
        (0, 4, 4, 8),
        (2, 0, 4, 4),
        (0, 2, 2, 4),
        (1, 0, 2, 2),
        (0, 1, 1, 2),
    ];
    PASSES
        .into_iter()
        .map(|(x, y, columns, rows)| {
            let w = header.width.saturating_sub(x).div_ceil(columns);
            let h = header.height.saturating_sub(y).div_ceil(rows);
            if w == 0 {
                0
            } else {
                header.raw_row_length_from_width(w) * h as usize
            }
        })
        .sum()
}

fn compressed_scanlines(encoded: &[u8], cancel: &AtomicBool) -> Result<Vec<u8>, &'static str> {
    let mut remaining = encoded
        .strip_prefix(b"\x89PNG\r\n\x1a\n")
        .ok_or(MALFORMED)?;
    let mut idat = Vec::new();
    let mut seen_data = false;
    let mut data_ended = false;
    let mut first = true;
    loop {
        check_active(cancel)?;
        let header = remaining.get(..8).ok_or(MALFORMED)?;
        let size = u32::from_be_bytes(header[..4].try_into().expect("chunk header")) as usize;
        let chunk = remaining
            .get(..size.checked_add(12).ok_or(MALFORMED)?)
            .ok_or(MALFORMED)?;
        remaining = &remaining[chunk.len()..];
        let kind = &chunk[4..8];
        if first != (kind == b"IHDR") {
            return Err(MALFORMED);
        }
        first = false;
        match kind {
            b"acTL" | b"fcTL" | b"fdAT" => return Err("Animated PNG is unsupported"),
            b"IDAT" if !data_ended => {
                seen_data = true;
                idat.extend_from_slice(&chunk[8..8 + size]);
            }
            b"IDAT" => return Err(MALFORMED),
            b"IEND" if size == 0 && remaining.is_empty() && seen_data => return Ok(idat),
            b"IEND" => return Err(MALFORMED),
            _ => data_ended |= seen_data,
        }
    }
}

fn verify_scanlines(
    compressed: &[u8],
    expected: usize,
    cancel: &AtomicBool,
) -> Result<(), &'static str> {
    use flate2::{Decompress, FlushDecompress, Status};
    if expected > RAW_SCANLINE_LIMIT {
        return Err("PNG scanlines exceed the decompression limit");
    }
    let mut decoder = Decompress::new(true);
    let mut buffer = [0; 32 * 1024];
    loop {
        check_active(cancel)?;
        let input = decoder.total_in() as usize;
        let written = decoder.total_out() as usize;
        let capacity = buffer.len().min(expected - written + 1);
        let status = decoder
            .decompress(
                &compressed[input..],
                &mut buffer[..capacity],
                FlushDecompress::None,
            )
            .map_err(|_| MALFORMED)?;
        if decoder.total_out() > expected as u64 {
            return Err("PNG scanlines exceed the declared image dimensions");
        }
        if status == Status::StreamEnd {
            if decoder.total_in() != compressed.len() as u64
                || decoder.total_out() != expected as u64
            {
                return Err(MALFORMED);
            }
            return Ok(());
        }
        if decoder.total_in() == input as u64 && decoder.total_out() == written as u64 {
            return Err(MALFORMED);
        }
    }
}

#[cfg(test)]
fn decode(encoded: &[u8]) -> Result<Pixels, String> {
    decode_cancellable(encoded, &AtomicBool::new(false))
}

fn decode_cancellable(encoded: &[u8], cancel: &AtomicBool) -> Result<Pixels, String> {
    fn decode_error(error: png::DecodingError) -> String {
        match error {
            png::DecodingError::LimitsExceeded => "PNG decoder resource limit exceeded".into(),
            _ => "Malformed or incomplete PNG".into(),
        }
    }

    check_active(cancel)?;
    if encoded.len() as u64 > ENCODED_LIMIT {
        return Err("Encoded image exceeds 4 MiB".into());
    }
    if !encoded.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR") {
        return Err(MALFORMED.into());
    }
    let mut decoder = png::Decoder::new(encoded);
    decoder.set_limits(png::Limits {
        bytes: DECODED_LIMIT,
    });
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let header = decoder.read_header_info().map_err(decode_error)?;
    let (width, height) = header.size();
    if width == 0
        || height == 0
        || width > SIDE_LIMIT
        || height > SIDE_LIMIT
        || width * height > PIXEL_LIMIT
    {
        return Err("Image exceeds the dimension or pixel limit".into());
    }
    // The pinned PNG decoder can inflate IDAT data after the last expected
    // row while finishing a frame. Validate the whole zlib member with
    // bounded output before the image decoder sees IDAT.
    let scanlines = raw_scanline_bytes(header);
    verify_scanlines(&compressed_scanlines(encoded, cancel)?, scanlines, cancel)?;
    check_active(cancel)?;
    let mut reader = decoder.read_info().map_err(decode_error)?;
    if reader.info().animation_control.is_some() {
        return Err("Animated PNG is unsupported".into());
    }
    let (color, depth) = reader.output_color_type();
    let channels = color.samples();
    let size = reader.output_buffer_size();
    if depth != png::BitDepth::Eight
        || !(1..=4).contains(&channels)
        || size != width as usize * height as usize * channels
        || size > DECODED_LIMIT
    {
        return Err("PNG output exceeds the decoded image limit".into());
    }
    let mut data = vec![0; size];
    check_active(cancel)?;
    let output = reader.next_frame(&mut data).map_err(decode_error)?;
    check_active(cancel)?;
    if output.width != width || output.height != height || output.buffer_size() != size {
        return Err("PNG output dimensions changed during decoding".into());
    }
    reader.finish().map_err(decode_error)?;
    Ok(Pixels {
        data,
        width,
        height,
        channels: channels as u8,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::DirBuilderExt;
    use std::{fs, path::PathBuf};

    fn encode(width: u32, height: u32, animated: bool, data: Option<&[u8]>) -> Vec<u8> {
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, width, height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            if animated {
                encoder.set_animated(1, 0).unwrap();
            }
            let mut writer = encoder.write_header().unwrap();
            if let Some(data) = data {
                writer.write_image_data(data).unwrap();
            }
        }
        bytes
    }

    #[test]
    fn png_decode_preserves_alpha_and_rejects_malformed_oversized_and_animated() {
        let data = [32, 90, 211, 128, 1, 2, 3, 255];
        let encoded = encode(2, 1, false, Some(&data));
        let image = decode(&encoded).ok().unwrap();
        assert_eq!((image.width, image.height, image.channels), (2, 1, 4));
        assert_eq!(image.data, data);
        assert!(decode(&encoded[..encoded.len() - 12])
            .err()
            .unwrap()
            .contains("Malformed"));
        assert!(decode(b"<svg/>").err().unwrap().contains("Malformed"));
        for (width, height) in [(4097, 1), (4096, 4096)] {
            let header = encode(width, height, false, None);
            assert!(decode(&header)
                .err()
                .unwrap()
                .contains("dimension or pixel"));
        }
        assert!(decode(&encode(2, 1, true, Some(&data)))
            .err()
            .unwrap()
            .contains("Animated"));
    }

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(unix)]
    #[test]
    fn image_load_rechecks_source_and_asset_versions_and_obeys_plant_scope() {
        let root = std::env::temp_dir().join(format!("cypress-image-tests-{}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let tree = Fixture(root);
        let plant_root = tree.0.join("plant");
        fs::create_dir_all(plant_root.join(".cypress")).unwrap();
        fs::create_dir_all(plant_root.join("docs/graph")).unwrap();
        fs::create_dir_all(plant_root.join("nested/.cypress")).unwrap();
        fs::write(
            plant_root.join(".cypress/seed.json"),
            r#"{"seed":"cypress"}"#,
        )
        .unwrap();
        fs::write(
            plant_root.join("nested/.cypress/seed.json"),
            r#"{"seed":"cypress"}"#,
        )
        .unwrap();
        let image = Path::new("docs/graph/image.png");
        let source = Path::new("docs/graph/index.md");
        let png = encode(1, 1, false, Some(&[1, 2, 3, 255]));
        fs::write(plant_root.join(source), "![sample](image.png)").unwrap();
        fs::write(plant_root.join(image), &png).unwrap();
        let plant = Plant::open(&plant_root).unwrap();
        let source_version = plant.read(source).unwrap().version;
        let cancel = AtomicBool::new(false);
        assert!(load(&plant, image, source, source_version, &cancel).is_ok());

        let outside = tree.0.join("outside.png");
        fs::write(&outside, &png).unwrap();
        std::os::unix::fs::symlink(&outside, plant_root.join("symlink.png")).unwrap();
        fs::hard_link(&outside, plant_root.join("hardlink.png")).unwrap();
        fs::write(plant_root.join("nested/image.png"), &png).unwrap();
        for path in [
            "symlink.png",
            "hardlink.png",
            "nested/image.png",
            "../outside.png",
        ] {
            assert!(load(&plant, Path::new(path), source, source_version, &cancel).is_err());
        }

        let (_, version) = plant.read_png(image, ENCODED_LIMIT).unwrap();
        fs::write(plant_root.join("replacement.png"), &png).unwrap();
        fs::rename(plant_root.join("replacement.png"), plant_root.join(image)).unwrap();
        assert!(plant.validate_png_version(image, version).is_err());
        fs::write(plant_root.join(source), "Changed link").unwrap();
        assert!(matches!(
            load(&plant, image, source, source_version, &cancel),
            Err(LoadError::SourceInvalid)
        ));
        let version = plant.read(source).unwrap().version;
        assert!(matches!(
            load(&plant, Path::new("missing.png"), source, version, &cancel),
            Err(LoadError::ImageUnavailable(_))
        ));
        fs::remove_file(plant_root.join(source)).unwrap();
        assert!(matches!(
            load(&plant, image, source, version, &cancel),
            Err(LoadError::SourceInvalid)
        ));
        cancel.store(true, Ordering::Release);
        assert!(matches!(
            load(&plant, image, source, version, &cancel),
            Err(LoadError::ImageUnavailable(error)) if error.contains("cancelled")
        ));
    }
}

#[cfg(test)]
mod inflate_tests {
    use super::*;
    use std::io::Write;

    fn with_raw_scanlines(info: png::Info<'static>, data: &[u8], trailing: &[u8]) -> Vec<u8> {
        let mut compressor =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        compressor.write_all(data).unwrap();
        let mut compressed = compressor.finish().unwrap();
        compressed.extend_from_slice(trailing);
        let mut bytes = Vec::new();
        {
            let encoder = png::Encoder::with_info(&mut bytes, info).unwrap();
            let mut writer = encoder.write_header().unwrap();
            writer.write_chunk(png::chunk::IDAT, &compressed).unwrap();
        }
        bytes
    }

    #[test]
    fn excessive_deflate_is_rejected_before_png_decoding() {
        let info = png::Info::with_size(1, 1);
        let compressed_bomb = with_raw_scanlines(info, &vec![0; 2 * 1024 * 1024], &[]);
        assert!(compressed_bomb.len() < 32 * 1024);
        assert!(decode(&compressed_bomb)
            .err()
            .unwrap()
            .contains("exceed the declared"));
        let info = png::Info::with_size(1, 1);
        let trailing = with_raw_scanlines(info, &[0, 0], &[1, 2, 3]);
        assert!(decode(&trailing).is_err());
    }

    #[test]
    fn adam7_scanlines_match_an_actual_interlaced_png() {
        let mut info = png::Info::with_size(3, 3);
        info.interlaced = true;
        // A 3x3 grayscale image visits 1, 1, 2, 2, 3 pixels in the nonempty
        // Adam7 passes, using six independent scanlines and filter bytes.
        let encoded = with_raw_scanlines(info, &[0; 15], &[]);
        let image = decode(&encoded).ok().unwrap();
        assert_eq!((image.width, image.height), (3, 3));
        assert_eq!(image.data, [0; 9]);
    }
}
