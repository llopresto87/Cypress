use std::{ffi::OsString, os::unix::ffi::OsStrExt};

const MAX_COUNT: usize = 32;
const MAX_ARGUMENT_BYTES: usize = 4096;
const MAX_INPUT_BYTES: usize = 8192;
pub(super) const WIDGET_LIMIT: i32 = MAX_INPUT_BYTES as i32 + 1;
pub(super) const PASTE_REJECTED: &str =
    "Paste and drop are unavailable for arguments. Type or edit the JSON before launching.";
pub(super) const DRAG_REJECTED: &str = "A drag crossed Arguments. Edit the JSON before launching.";

pub(super) fn parse(text: &str) -> Result<Vec<OsString>, &'static str> {
    if text.len() > MAX_INPUT_BYTES {
        return Err("Arguments JSON is too long.");
    }
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    let strings: Vec<String> =
        serde_json::from_str(text).map_err(|_| "Enter a JSON array containing only strings.")?;
    collect(strings.into_iter().map(OsString::from))
}

pub(super) fn collect(
    arguments: impl IntoIterator<Item = OsString>,
) -> Result<Vec<OsString>, &'static str> {
    let mut result = Vec::new();
    let mut bytes_remaining = MAX_ARGUMENT_BYTES;
    for argument in arguments {
        let bytes = argument.as_os_str().as_bytes();
        if result.len() == MAX_COUNT || bytes.len() > bytes_remaining {
            return Err("Use at most 32 arguments and 4,096 argument bytes total.");
        }
        if bytes.contains(&0) {
            return Err("Arguments cannot contain NUL.");
        }
        bytes_remaining -= bytes.len();
        result.push(argument);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_literal_arguments_and_keeps_empty_values() {
        let argv =
            parse(r#"["--flag", "two words", "caffè", "", "a\nb", "$(echo untouched)"]"#).unwrap();
        assert_eq!(
            argv,
            [
                "--flag",
                "two words",
                "caffè",
                "",
                "a\nb",
                "$(echo untouched)"
            ]
            .map(OsString::from)
        );
        assert!(parse("").unwrap().is_empty());
        assert!(parse("  ").unwrap().is_empty());
        assert!(parse("[]").unwrap().is_empty());
    }

    #[test]
    fn rejects_malformed_oversized_and_nul_values_without_echoing_input() {
        let over_limit = "x".repeat(MAX_ARGUMENT_BYTES + 1);
        let oversized = format!(r#"["{over_limit}"]"#);
        let too_many = serde_json::to_string(&vec![""; MAX_COUNT + 1]).unwrap();
        for input in [
            r#"["private text", false]"#,
            r#"["private text", "\u0000"]"#,
            &oversized,
            &too_many,
            &" ".repeat(MAX_INPUT_BYTES + 1),
        ] {
            let error = parse(input).unwrap_err();
            assert!(!error.contains("private text") && !error.contains(&over_limit));
        }
        let limit = serde_json::to_string(&vec!["é".repeat(MAX_ARGUMENT_BYTES / 2)]).unwrap();
        assert!(parse(&limit).is_ok());
    }
}
