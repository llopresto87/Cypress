//! The Settings panel's About page: the application name, its version, the
//! platform it runs on, the author and the repository link (a row that opens it
//! in the default browser), a Copy button for a one-line version string to paste
//! into a bug report, and a pointer to the bundled NOTICES.md.
//!
//! Same model as the other pages: rows, geometry, hit testing and stops are
//! plain functions; the version and platform strings are pure functions of
//! their inputs so a release script can build the same line.
use super::*;

/// The workspace version: `version` in Cargo.toml is its only home.
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

pub(super) const NAME: &str = "CYPRESS Workspace";
const AUTHOR: &str = "Luigi Lopresto";
pub(super) const REPOSITORY: &str = "https://github.com/llopresto87/Cypress";

const NAME_H: i32 = 56;
const LINE_H: i32 = 36;
const NOTE_H: i32 = 52;

/// One row of the About page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Line {
    Name,
    Version,
    Platform,
    Author,
    Repository,
    Copy,
    Notices,
}

pub(super) fn height(line: Line) -> i32 {
    match line {
        Line::Name => NAME_H,
        Line::Copy => RESET_H,
        Line::Notices => NOTE_H,
        _ => LINE_H,
    }
}

/// The operating system as people write it: macos is macOS, and so on; any
/// other name is kept as it is.
pub(crate) fn os_name(os: &str) -> &str {
    match os {
        "macos" => "macOS",
        "linux" => "Linux",
        "windows" => "Windows",
        other => other,
    }
}

/// "macOS aarch64": the operating system and the CPU architecture.
pub(crate) fn platform_string(os: &str, arch: &str) -> String {
    format!("{} {arch}", os_name(os))
}

/// "CYPRESS Workspace 0.1.0 (macOS aarch64)": the line for a bug report.
pub(crate) fn report_line(version: &str, os: &str, arch: &str) -> String {
    format!("{NAME} {version} ({})", platform_string(os, arch))
}

fn platform_now() -> String {
    platform_string(std::env::consts::OS, std::env::consts::ARCH)
}

fn report_now() -> String {
    report_line(VERSION, std::env::consts::OS, std::env::consts::ARCH)
}

pub(super) fn rows() -> Vec<Row> {
    let mut top = 0;
    [
        Line::Name,
        Line::Version,
        Line::Platform,
        Line::Author,
        Line::Repository,
        Line::Copy,
        Line::Notices,
    ]
    .into_iter()
    .map(Item::About)
    .chain([Item::Gap, Item::Gap, Item::Gap])
    .map(|item| {
        let row = Row { item, top, h: item.height() };
        top += row.h;
        row
    })
    .collect()
}

pub(super) fn copy_rect(row: R) -> R {
    R { x: row.x + 8, y: row.y + (row.h - 32) / 2, w: 200, h: 32 }
}

fn repository_rect(row: R) -> R {
    R { x: row.x, y: row.y + 3, w: row.w, h: row.h - 6 }
}

/// The label column and the value column of an information row.
fn columns(row: R) -> (R, R) {
    let label = R { x: row.x + 8, y: row.y, w: 120, h: row.h };
    let value = R { x: label.x + label.w + 8, w: row.w - label.w - 24, ..label };
    (label, value)
}

pub(super) fn hit(item: Item, rect: R, x: i32, y: i32) -> Option<Hit> {
    match item {
        Item::About(Line::Repository) => repository_rect(rect).contains(x, y).then_some(Hit::AboutRepository),
        Item::About(Line::Copy) => copy_rect(rect).contains(x, y).then_some(Hit::AboutCopy),
        _ => None,
    }
}

pub(super) fn push_stops(item: Item, out: &mut Vec<Stop>) {
    match item {
        Item::About(Line::Repository) => out.push(Stop::AboutRepository),
        Item::About(Line::Copy) => out.push(Stop::AboutCopy),
        _ => {}
    }
}

pub(super) fn stop_rect(item: Item, rect: R, stop: Stop) -> Option<R> {
    match (item, stop) {
        (Item::About(Line::Repository), Stop::AboutRepository) => Some(repository_rect(rect)),
        (Item::About(Line::Copy), Stop::AboutCopy) => Some(copy_rect(rect)),
        _ => None,
    }
}

pub(super) fn stop_hit(stop: Stop) -> Option<Hit> {
    match stop {
        Stop::AboutRepository => Some(Hit::AboutRepository),
        Stop::AboutCopy => Some(Hit::AboutCopy),
        _ => None,
    }
}

pub(super) fn tooltip(hit: Hit) -> Option<&'static std::ffi::CStr> {
    match hit {
        Hit::AboutRepository => Some(c"Open the repository in the default browser"),
        Hit::AboutCopy => Some(c"Copy the version and platform line for a bug report"),
        _ => None,
    }
}

/// Open the repository in the default browser; the failure, if any, is not
/// shown (the address is on the page to copy by hand).
pub(super) fn open_repository() {
    let _ = fltk::utils::open_uri(REPOSITORY);
}

pub(super) fn copy_report() {
    crate::terminal_paste::copy(&report_now());
}

pub(super) fn paint_row(line: Line, rect: R, ox: i32, oy: i32, state: &State) {
    let t = tokens();
    let info = |label: &str, value: &str| {
        let (label_rect, value_rect) = columns(rect);
        text(label, label_rect, ox, oy, 13, false, t.muted, Align::Left | Align::Inside);
        text(value, value_rect, ox, oy, 13, false, t.text, Align::Left | Align::Inside | Align::Clip);
    };
    match line {
        Line::Name => text(NAME, R { x: rect.x + 8, ..rect }, ox, oy, 20, true, t.text_strong, Align::Left | Align::Inside),
        Line::Version => info("Version", VERSION),
        Line::Platform => info("Platform", &platform_now()),
        Line::Author => info("Author", AUTHOR),
        Line::Repository => {
            let hot = state.hover == Some(Hit::AboutRepository);
            if hot {
                fill_round(repository_rect(rect), ox, oy, 7, t.highlight_fill, None);
            }
            let (label_rect, value_rect) = columns(rect);
            text("Repository", label_rect, ox, oy, 13, false, t.muted, Align::Left | Align::Inside);
            text(REPOSITORY, value_rect, ox, oy, 13, false, t.link, Align::Left | Align::Inside | Align::Clip);
            if state.focus == Some(Stop::AboutRepository) {
                paint_focus_ring(repository_rect(rect), ox, oy);
            }
        }
        Line::Copy => {
            let button = copy_rect(rect);
            let hot = state.hover == Some(Hit::AboutCopy);
            fill_round(button, ox, oy, 6, if hot { t.hover_fill } else { t.input }, Some(t.border));
            text("Copy version info", button, ox, oy, 13, true, if hot { t.text_strong } else { t.text }, Align::Center | Align::Inside);
            if state.focus == Some(Stop::AboutCopy) {
                paint_focus_ring(button, ox, oy);
            }
        }
        Line::Notices => text(
            "Licences and third-party notices: NOTICES.md, bundled next to the program in bin/<os>-<cpu>/.",
            R { x: rect.x + 8, w: rect.w - 16, ..rect },
            ox,
            oy,
            12,
            false,
            t.faint,
            Align::Left | Align::Inside | Align::Wrap,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_platform_and_report_lines_are_pretty() {
        assert_eq!(platform_string("macos", "aarch64"), "macOS aarch64");
        assert_eq!(platform_string("linux", "x86_64"), "Linux x86_64");
        assert_eq!(platform_string("windows", "x86_64"), "Windows x86_64");
        assert_eq!(platform_string("freebsd", "x86_64"), "freebsd x86_64");
        assert_eq!(report_line("0.1.0", "macos", "aarch64"), "CYPRESS Workspace 0.1.0 (macOS aarch64)");
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn the_rows_are_contiguous_and_the_controls_do_not_overlap() {
        let rows = rows();
        for pair in rows.windows(2) {
            assert_eq!(pair[0].top + pair[0].h, pair[1].top);
        }
        let row = |line| rows.iter().find(|r| r.item == Item::About(line)).copied().unwrap();
        let area = R { x: PAD, y: 0, w: PANEL_W - 2 * PAD, h: 0 };
        for line in [Line::Repository, Line::Copy] {
            let r = row_rect(row(line), PANEL_W, 0);
            let rect = if line == Line::Copy { copy_rect(r) } else { repository_rect(r) };
            assert!(rect.x >= area.x && rect.x + rect.w <= area.x + area.w);
            assert!(rect.y >= r.y && rect.y + rect.h <= r.y + r.h);
        }
        let (label, value) = columns(R { x: PAD, y: 0, w: PANEL_W - 2 * PAD, h: LINE_H });
        assert!(label.x + label.w <= value.x && value.w > 300);
    }
}
