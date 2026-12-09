//! The application icon: the "A" tree mark of the top bar (the reference's
//! path `M1 25 L14 0 L27 25`, `M6 18 H22`, `M14 0 V28` in a 28-unit box) on a
//! dark rounded square. One geometry feeds the window icon (X11, Windows) and
//! the project logo `docs/assets/logo/cypress.svg`, which is also the Linux desktop icon, where Wayland takes the taskbar
//! icon from the desktop file named by the window's application id.

/// The application id: the desktop entry is `<APP_ID>.desktop`, the icon `<APP_ID>`.
pub(crate) const APP_ID: &str = "cypress-workspace";

const MARK: (u8, u8, u8) = (151, 211, 172);
const TILE: (u8, u8, u8) = (15, 26, 23);
const SEGMENTS: [((f32, f32), (f32, f32)); 4] = [
    ((1.0, 25.0), (14.0, 0.0)),
    ((14.0, 0.0), (27.0, 25.0)),
    ((6.0, 18.0), (22.0, 18.0)),
    ((14.0, 0.0), (14.0, 28.0)),
];
/// The mark sits in this box inside the tile, in tile units (the tile is 40).
const TILE_UNITS: f32 = 40.0;
const OFFSET: (f32, f32) = (6.0, 6.0);
const STROKE: f32 = 2.4;

fn distance(p: (f32, f32), (a, b): ((f32, f32), (f32, f32))) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
}

/// RGBA pixels, `size` x `size`, rounded tile with the mark, 4x4 supersampled.
pub(crate) fn rgba(size: usize) -> Vec<u8> {
    let scale = TILE_UNITS / size as f32;
    let mut out = Vec::with_capacity(size * size * 4);
    for row in 0..size {
        for column in 0..size {
            let (mut tile, mut mark) = (0.0f32, 0.0f32);
            for sy in 0..4 {
                for sx in 0..4 {
                    let p = (
                        (column as f32 + (sx as f32 + 0.5) / 4.0) * scale,
                        (row as f32 + (sy as f32 + 0.5) / 4.0) * scale,
                    );
                    // Rounded square, corner radius 9.
                    let q = ((p.0 - 20.0).abs() - 11.0, (p.1 - 20.0).abs() - 11.0);
                    if q.0.max(0.0).hypot(q.1.max(0.0)) + q.0.max(q.1).min(0.0) <= 9.0 {
                        tile += 1.0;
                        let m = (p.0 - OFFSET.0, p.1 - OFFSET.1);
                        if SEGMENTS.iter().any(|s| distance(m, *s) <= STROKE / 2.0) {
                            mark += 1.0;
                        }
                    }
                }
            }
            let (tile, mark) = (tile / 16.0, mark / 16.0);
            let mix = |a: u8, b: u8| (f32::from(a) * (1.0 - mark) + f32::from(b) * mark).round() as u8;
            out.extend([
                mix(TILE.0, MARK.0),
                mix(TILE.1, MARK.1),
                mix(TILE.2, MARK.2),
                (tile * 255.0).round() as u8,
            ]);
        }
    }
    out
}

fn crc32(bytes: impl Iterator<Item = u8>, mut crc: u32) -> u32 {
    for byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    crc
}

/// A PNG of the icon, `size` x `size` (stored, uncompressed deflate blocks: no
/// dependency, and the macOS Dock takes it as image data).
pub(crate) fn png(size: usize) -> Vec<u8> {
    let pixels = rgba(size);
    let mut raw = Vec::with_capacity(size * (size * 4 + 1));
    for row in pixels.chunks(size * 4) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65_535).collect();
    for (index, block) in blocks.iter().enumerate() {
        z.push(u8::from(index + 1 == blocks.len()));
        z.extend((block.len() as u16).to_le_bytes());
        z.extend((!(block.len() as u16)).to_le_bytes());
        z.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for byte in &raw {
        a = (a + u32::from(*byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    z.extend(((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        out.extend((data.len() as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let crc = !crc32(data.iter().copied(), crc32(kind.iter().copied(), 0xFFFF_FFFF));
        out.extend(crc.to_be_bytes());
    };
    let mut header = Vec::new();
    header.extend((size as u32).to_be_bytes());
    header.extend((size as u32).to_be_bytes());
    header.extend([8, 6, 0, 0, 0]);
    chunk(b"IHDR", &header);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}

/// The macOS Dock and application-switcher icon (no bundle icon exists for a
/// bare binary, and FLTK's Cocoa window takes no icon).
#[cfg(target_os = "macos")]
pub(crate) fn set_dock_icon() {
    use objc2::{rc::Retained, ClassType};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::{MainThreadMarker, NSData};
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let data = NSData::with_bytes(&png(256));
    let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else {
        return;
    };
    let image: Retained<NSImage> = image;
    unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image)) };
}

/// The same drawing as an SVG (the Linux desktop icon).
#[cfg(test)]
pub(crate) fn svg() -> String {
    let lines: String = SEGMENTS
        .iter()
        .map(|((x1, y1), (x2, y2))| {
            format!(
                "    <line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\"/>\n"
            )
        })
        .collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 40 40\" width=\"256\" height=\"256\">\n  <rect width=\"40\" height=\"40\" rx=\"9\" fill=\"#{:02x}{:02x}{:02x}\"/>\n  <g transform=\"translate({} {})\" stroke=\"#{:02x}{:02x}{:02x}\" stroke-width=\"{}\" stroke-linecap=\"round\" fill=\"none\">\n{}  </g>\n</svg>\n",
        TILE.0, TILE.1, TILE.2, OFFSET.0, OFFSET.1, MARK.0, MARK.1, MARK.2, STROKE, lines
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_has_a_transparent_corner_and_a_lit_apex() {
        let size = 64;
        let px = rgba(size);
        let at = |x: usize, y: usize| &px[(y * size + x) * 4..][..4];
        assert_eq!(at(0, 0)[3], 0, "the tile's corner is transparent");
        assert_eq!(at(size / 2, size / 2 - 2)[3], 255);
        // The apex of the A, at (14, 0) in mark units: tile unit 20, 6.
        let apex = at(20 * size / 40, 6 * size / 40 + 2);
        assert!(apex[1] > 150, "the mark is light on the dark tile: {apex:?}");
        let blank = at(size / 2 + 12, size / 2 + 12);
        assert!(blank[1] < 60, "{blank:?}");
    }

    /// Regenerates the shipped file: `cargo test write_the_svg -- --ignored`.
    #[test]
    #[ignore]
    fn write_the_svg() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../docs/assets/logo/cypress.svg");
        std::fs::write(path, svg()).unwrap();
    }

    #[test]
    fn the_png_decodes_to_the_same_pixels() {
        let size = 48;
        let mut decoder = png::Decoder::new(std::io::Cursor::new(png(size)));
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().expect("a valid png");
        let mut buffer = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buffer).expect("its pixels");
        assert_eq!((info.width, info.height), (size as u32, size as u32));
        assert_eq!(&buffer[..info.buffer_size()], rgba(size).as_slice());
    }

    #[test]
    fn the_shipped_svg_is_this_geometry() {
        let shipped = include_str!("../../../../docs/assets/logo/cypress.svg");
        assert_eq!(shipped, svg());
    }
}
