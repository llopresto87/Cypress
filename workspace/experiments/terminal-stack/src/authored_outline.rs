//! Navigation metadata for the Markdown source snapshot.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
    Heading,
    Table,
}

#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) kind: Kind,
    pub(crate) label: String,
    pub(crate) filter_text: Option<String>,
    pub(crate) level: u8,
    pub(crate) byte: usize,
}

#[derive(Default, Debug)]
pub(crate) struct Outline {
    pub(crate) entries: Vec<Entry>,
    pub(crate) incomplete: bool,
    /// Entries were dropped at the entry cap, so the list of headings itself
    /// is short. A clipped filter string (a very long table row) sets only
    /// `incomplete`: every heading is still listed.
    pub(crate) entries_clipped: bool,
}
