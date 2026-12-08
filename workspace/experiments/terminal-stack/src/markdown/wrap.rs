//! Soft line breaks for the reader's prose.
//!
//! The reader's text display does not wrap (a code block must keep every line
//! whole and be reached by a horizontal scroll bar), so the prose is broken
//! here, at the viewport width, by turning a space into a newline. A break
//! changes no byte count, so every offset the renderer reported (links, anchors,
//! the focus, source positions, find matches) stays exact; the text before the
//! break is the rendered text with one space spelled differently.

/// Styles of lines that keep their shape: fenced code (`P`), table rows (`H`,
/// `I`, `K`, `Q`, `R`).
const SHAPED: &[u8] = b"PHIKQR";

/// Whether a line is prose that may be broken: not a code or table line, and not
/// a line of the raw source or of display math (all `C`).
fn breaks(styles: &[u8]) -> bool {
    !styles.iter().any(|style| SHAPED.contains(style))
        && styles.iter().any(|style| !matches!(style, b'C' | b'\n'))
}

/// `text` with the spaces that would carry a prose line past `width` pixels
/// turned into newlines. `advance` gives the width of one character in its
/// style letter. A word wider than the width is left whole.
pub(crate) fn wrap_prose(
    text: &str,
    styles: &str,
    width: f32,
    advance: &mut dyn FnMut(char, u8) -> f32,
) -> String {
    if styles.len() != text.len() || !width.is_finite() || width <= 0.0 {
        return text.to_owned();
    }
    let mut out = text.as_bytes().to_vec();
    let mut start = 0;
    while start < text.len() {
        let end = text[start..].find('\n').map_or(text.len(), |at| start + at);
        if breaks(&styles.as_bytes()[start..end]) {
            wrap_line(text, styles.as_bytes(), start, end, width, advance, &mut out);
        }
        start = end + 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_owned())
}

fn wrap_line(
    text: &str,
    styles: &[u8],
    start: usize,
    end: usize,
    width: f32,
    advance: &mut dyn FnMut(char, u8) -> f32,
    out: &mut [u8],
) {
    // `x`: where the line's finished words end. `gap`: the spaces before the
    // word being read (`space` is the last of them); `word`: its width.
    let (mut x, mut gap, mut word) = (0.0_f32, 0.0_f32, 0.0_f32);
    let mut space = None;
    let mut has_word = false;
    let settle = |x: &mut f32, gap: f32, word: f32, space: Option<usize>, has_word: bool, out: &mut [u8]| {
        if has_word && *x + gap + word > width {
            if let Some(space) = space {
                out[space] = b'\n';
            }
            *x = word;
        } else {
            *x += gap + word;
        }
    };
    for (offset, ch) in text[start..end].char_indices() {
        let at = start + offset;
        let wide = advance(ch, styles[at]);
        if ch == ' ' {
            if word > 0.0 {
                settle(&mut x, gap, word, space, has_word, out);
                has_word = true;
                (word, gap) = (0.0, 0.0);
            }
            gap += wide;
            space = Some(at);
        } else {
            word += wide;
        }
    }
    if word > 0.0 {
        settle(&mut x, gap, word, space, has_word, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrapped(text: &str, styles: &str, width: f32) -> String {
        wrap_prose(text, styles, width, &mut |_, _| 10.0)
    }

    #[test]
    fn prose_breaks_at_spaces_and_keeps_every_byte_offset() {
        let text = "alpha beta gamma delta";
        let out = wrapped(text, &"A".repeat(text.len()), 100.0);
        assert_eq!(out, "alpha beta\ngamma\ndelta");
        assert_eq!(out.len(), text.len());
    }

    #[test]
    fn code_table_and_raw_source_lines_are_never_broken() {
        let long = "one two three four five six";
        for style in ["P", "H", "Q", "C"] {
            let styles = style.repeat(long.len());
            assert_eq!(wrapped(long, &styles, 50.0), long, "style {style}");
        }
    }

    #[test]
    fn a_leading_indent_never_makes_an_empty_line_and_long_words_stay_whole() {
        let text = "      averyveryverylongword next";
        let out = wrapped(text, &"A".repeat(text.len()), 100.0);
        assert_eq!(out, "      averyveryverylongword\nnext");
    }

    #[test]
    fn only_the_lines_of_prose_around_code_are_broken() {
        let text = "aaa bbb ccc\nxx  yy  zz\nddd eee fff";
        let styles = "AAAAAAAAAAA\nPPPPPPPPPP\nAAAAAAAAAAA";
        assert_eq!(wrapped(text, styles, 70.0), "aaa bbb\nccc\nxx  yy  zz\nddd eee\nfff");
    }
}
