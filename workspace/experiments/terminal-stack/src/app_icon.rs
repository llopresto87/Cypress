//! The application icon: the "A" tree mark of the top bar (the reference's
//! path `M1 25 L14 0 L27 25`, `M6 18 H22`, `M14 0 V28` in a 28-unit box) on a
//! dark rounded square. One geometry feeds the window icon (X11, Windows) and
//! the SVG shipped for the Linux desktop entry, where Wayland takes the taskbar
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
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packaging/linux/cypress-workspace.svg");
        std::fs::write(path, svg()).unwrap();
    }

    #[test]
    fn the_shipped_svg_is_this_geometry() {
        let shipped = include_str!("../../../packaging/linux/cypress-workspace.svg");
        assert_eq!(shipped, svg());
    }
}
