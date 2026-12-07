//! Chrome (interface) fonts: the system sans, chosen by name from a fallback list.
//!
//! FLTK can only use fonts the operating system already has, so nothing is
//! bundled. The reference mockups specify Inter; where it is not installed the
//! next family in [`SANS_FAMILIES`] that exists is used, and Helvetica (the
//! built-in) if none does. The terminal's monospace font is chosen elsewhere.
//!
//! Resolution happens once, on first use, from the list FLTK builds when asked to
//! enumerate system fonts. Nothing in the app calls it yet; the chrome phases do.
#![allow(dead_code)]

use fltk::{app, enums::Font};
use std::sync::OnceLock;

/// Preferred interface families, best first. Each is a family name as FLTK lists it.
pub(crate) const SANS_FAMILIES: &[&str] = &[
    "Inter",
    "Segoe UI",
    "SF Pro Text",
    "Cantarell",
    "Noto Sans",
    "Ubuntu",
    "Roboto",
    "DejaVu Sans",
    "Liberation Sans",
    "Arial",
];

/// Indexes into FLTK's font table for one family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub(crate) plain: usize,
    pub(crate) bold: Option<usize>,
}

/// FLTK lists system fonts in one of two conventions, depending on its text
/// backend:
///
/// * Pango (Linux and the BSDs): `Family`, `Family Bold`, `Family Italic`, ...;
/// * the native backends (Windows, macOS, legacy Xft): one attribute character
///   then the family, a space for regular, `B` bold, `I` italic, `P` bold italic.
///
/// Both are matched, by exact family name, so `Inter` never matches
/// `Inter Display` or `Interstate`.
fn split_attribute(name: &str) -> Option<(char, &str)> {
    let mut chars = name.chars();
    let attribute = chars.next()?;
    matches!(attribute, ' ' | 'B' | 'I' | 'P').then(|| (attribute, chars.as_str()))
}

fn is_regular(name: &str, family: &str) -> bool {
    name == family || split_attribute(name) == Some((' ', family))
}

fn is_bold(name: &str, family: &str) -> bool {
    name.strip_prefix(family) == Some(" Bold") || split_attribute(name) == Some(('B', family))
}

/// The first candidate family that has a regular face in `names`, with its bold
/// face if it has one. Pure, so it can be tested without a display.
pub(crate) fn pick_family(names: &[String], candidates: &[&str]) -> Option<Choice> {
    candidates.iter().find_map(|family| {
        let plain = names.iter().position(|name| is_regular(name, family))?;
        let bold = names.iter().position(|name| is_bold(name, family));
        Some(Choice { plain, bold })
    })
}

fn font_at(index: usize) -> Font {
    // fltk-rs offers no checked constructor for an enumerated system font; its
    // own `Font::by_index` transmutes the same way, and the caller bounds the
    // index by the count FLTK returned.
    unsafe { std::mem::transmute::<i32, Font>(index as i32) }
}

static CHOSEN: OnceLock<(Font, Font)> = OnceLock::new();

fn chosen() -> (Font, Font) {
    *CHOSEN.get_or_init(|| {
        // Enumerates the system fonts into FLTK's table; the built-in faces keep
        // their indexes, so existing `Font::Helvetica` users are unaffected.
        let names = app::get_font_names();
        match pick_family(&names, SANS_FAMILIES) {
            Some(choice) if choice.plain < names.len() => {
                let plain = font_at(choice.plain);
                let bold = choice
                    .bold
                    .filter(|index| *index < names.len())
                    .map_or(plain, font_at);
                (plain, bold)
            }
            _ => (Font::Helvetica, Font::HelveticaBold),
        }
    })
}

/// The interface sans, regular weight.
pub(crate) fn chrome_font() -> Font {
    chosen().0
}

static ITALIC: OnceLock<Font> = OnceLock::new();

/// The interface sans, italic: the chrome family's own italic face when it has
/// one, else FLTK's Helvetica italic slot (which the stock-font routing points
/// at the same family when it can).
pub(crate) fn chrome_italic_font() -> Font {
    *ITALIC.get_or_init(|| {
        let names = app::get_font_names();
        let plain = chosen().0;
        let Some(name) = names.get(plain.bits() as usize) else {
            return Font::HelveticaItalic;
        };
        let family = split_attribute(name).map_or(name.as_str(), |(_, family)| family);
        names
            .iter()
            .position(|candidate| {
                candidate.strip_prefix(family) == Some(" Italic")
                    || split_attribute(candidate) == Some(('I', family))
            })
            .filter(|_| plain != Font::Helvetica)
            .map_or(Font::HelveticaItalic, font_at)
    })
}

/// The interface sans, bold (the regular face when the family has no bold).
pub(crate) fn chrome_bold_font() -> Font {
    chosen().1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn the_attribute_character_is_stripped_before_matching() {
        assert_eq!(split_attribute(" Inter"), Some((' ', "Inter")));
        assert_eq!(split_attribute("BInter"), Some(('B', "Inter")));
        assert_eq!(split_attribute("IInter"), Some(('I', "Inter")));
        assert_eq!(split_attribute("PInter"), Some(('P', "Inter")));
        // A name that does not start with an attribute character is not a listed
        // face, and an empty name has none.
        assert_eq!(split_attribute("Noto Sans"), None);
        assert_eq!(split_attribute("Arial"), None);
        assert_eq!(split_attribute(""), None);
    }

    #[test]
    fn the_first_installed_candidate_wins_with_its_bold_face_in_the_native_convention() {
        let list = names(&[
            " Helvetica",
            "BHelvetica",
            " DejaVu Sans",
            "BDejaVu Sans",
            " Noto Sans",
            "BNoto Sans",
            "INoto Sans",
        ]);
        // Inter, Segoe UI, SF Pro Text and Cantarell are absent; Noto Sans is next.
        assert_eq!(
            pick_family(&list, SANS_FAMILIES),
            Some(Choice {
                plain: 4,
                bold: Some(5)
            })
        );
        let with_inter = names(&[" Helvetica", " Noto Sans", " Inter", "BInter"]);
        assert_eq!(
            pick_family(&with_inter, SANS_FAMILIES),
            Some(Choice {
                plain: 2,
                bold: Some(3)
            })
        );
    }

    #[test]
    fn the_pango_convention_resolves_the_same_way() {
        // Shaped like the list a Linux host prints (see the ignored display test).
        let list = names(&[
            "Sans",
            "Sans Bold",
            "Monospace",
            "Cantarell Light",
            "Cantarell",
            "Cantarell Bold",
            "Cantarell Italic",
            "DejaVu Sans Book",
            "DejaVu Sans Bold",
            "Noto Sans Adlam",
            "Noto Sans",
            "Noto Sans Bold",
        ]);
        // Cantarell precedes Noto Sans in the preference order.
        assert_eq!(
            pick_family(&list, SANS_FAMILIES),
            Some(Choice {
                plain: 4,
                bold: Some(5)
            })
        );
        assert_eq!(
            pick_family(&list, &["Noto Sans"]),
            Some(Choice {
                plain: 10,
                bold: Some(11)
            })
        );
        // Inter listed in the same convention beats everything.
        let mut with_inter = list.clone();
        with_inter.extend(names(&["Inter", "Inter Bold", "Inter Display"]));
        assert_eq!(
            pick_family(&with_inter, SANS_FAMILIES),
            Some(Choice {
                plain: 12,
                bold: Some(13)
            })
        );
    }

    #[test]
    fn a_family_without_a_bold_face_still_resolves() {
        for list in [
            names(&[" Cantarell", "ICantarell"]),
            names(&["Cantarell", "Cantarell Italic"]),
        ] {
            assert_eq!(
                pick_family(&list, SANS_FAMILIES),
                Some(Choice {
                    plain: 0,
                    bold: None
                })
            );
        }
    }

    #[test]
    fn a_bold_only_listing_or_a_lookalike_is_not_a_match() {
        // Only a bold face, and different families whose names merely start the same.
        for list in [
            names(&["BInter", " Inter Display", " Interstate"]),
            names(&["Inter Bold", "Inter Display", "Interstate", "Inter Tight"]),
        ] {
            assert_eq!(pick_family(&list, &["Inter"]), None, "{list:?}");
        }
        assert_eq!(pick_family(&[], SANS_FAMILIES), None);
    }

    const PROBE: &str = "CYPRESS_FONT_PROBE_CHILD";
    const PROBE_TEST: &str =
        "theme::fonts::tests::real_font_enumeration_resolves_a_sans_and_does_not_disturb_the_built_ins";

    /// Needs a display: asks FLTK to enumerate this host's fonts.
    ///
    /// FLTK is not safe to initialise and enumerate from several test threads at
    /// once (another display test in this crate creates windows), so the real work
    /// runs in a child copy of this test executable, alone in its process.
    #[test]
    #[ignore = "needs a display to enumerate system fonts"]
    fn real_font_enumeration_resolves_a_sans_and_does_not_disturb_the_built_ins() {
        if std::env::var_os(PROBE).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    PROBE_TEST,
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(PROBE, "1")
                .output()
                .expect("run the probe child");
            let log = String::from_utf8_lossy(&output.stderr);
            eprintln!("{log}");
            assert!(output.status.success(), "probe child failed:\n{log}");
            assert!(
                log.contains("probe-ok"),
                "probe child did not finish:\n{log}"
            );
            return;
        }
        let _app = app::App::default();
        let built_in = || {
            (0..16)
                .map(|i| app::get_font(font_at(i)))
                .collect::<Vec<_>>()
        };
        let before = built_in();
        let start = std::time::Instant::now();
        let (plain, bold) = (chrome_font(), chrome_bold_font());
        let elapsed = start.elapsed();
        eprintln!(
            "chrome font {:?} / bold {:?}, resolved in {elapsed:?}",
            app::get_font(plain),
            app::get_font(bold)
        );
        assert!(elapsed < std::time::Duration::from_secs(3), "{elapsed:?}");
        assert_eq!(built_in(), before, "enumeration renamed a built-in face");
        assert!(!app::get_font(plain).is_empty() && !app::get_font(bold).is_empty());
        // A candidate that this host really has must be the one chosen.
        let listed = app::get_font_names();
        if let Some(choice) = pick_family(&listed, SANS_FAMILIES) {
            assert_eq!(app::get_font(plain), listed[choice.plain]);
        }
        eprintln!("probe-ok");
    }
}
