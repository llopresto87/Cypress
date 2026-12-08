//! Native Reader presentation for authored Markdown table rows.

use crate::{
    icons::Icon,
    markdown_tables,
    plant::{FileVersion, Plant},
    theme,
};
use fltk::{
    app,
    button::Button,
    enums::{Event, Key},
    group::Flex,
    prelude::*,
};
use std::{
    fmt::Write as _,
    io,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

pub(crate) fn load(
    plant: &Plant,
    path: &Path,
    version: FileVersion,
    cancel: &AtomicBool,
) -> io::Result<View> {
    plant.validate_single_link_document_version(path, version)?;
    let mut source = String::new();
    let incomplete = loop {
        if cancel.load(Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "Tables cancelled",
            ));
        }
        let offset = source.len() as u64;
        let preview = plant.read_segment(path, offset, Some(false), Some(version))?;
        let prefix = &preview.text[..preview.valid_prefix_bytes];
        let remaining = markdown_tables::MAX_SOURCE_BYTES - source.len();
        let end = prefix.floor_char_boundary(prefix.len().min(remaining));
        let valid = &prefix[..end];
        let nul = valid.find('\0').unwrap_or(valid.len());
        source.push_str(&valid[..nul]);
        if preview.lossy || end < prefix.len() || nul < end {
            break true;
        }
        if preview.end == preview.total {
            break false;
        }
        if preview.end <= offset || source.len() == markdown_tables::MAX_SOURCE_BYTES {
            break true;
        }
    };
    if incomplete {
        source.truncate(source.rfind(['\r', '\n']).map_or(0, |end| end + 1));
    }
    let mut tables = markdown_tables::extract(&source, cancel)?;
    tables.incomplete |= incomplete;
    plant.validate_single_link_document_version(path, version)?;
    Ok(View::new(source, tables))
}

#[derive(Clone, Copy)]
pub(crate) enum Move {
    PreviousTable,
    NextTable,
    PreviousRow,
    NextRow,
}

pub(crate) struct Controls {
    pub(crate) panel: Flex,
    buttons: [Button; 4],
}

impl Controls {
    pub(crate) fn new(
        send: impl Fn(Move) + Clone + 'static,
        close: impl Fn() + Clone + 'static,
        watch_focus: impl Fn() + Clone + 'static,
    ) -> Self {
        let palette = theme::selected();
        let mut panel = Flex::default().row();
        panel.set_pad(4);
        let mut buttons = [
            Button::default().with_label("Prev table"),
            Button::default().with_label("Next table"),
            Button::default().with_label("Prev row"),
            Button::default().with_label("Next row"),
        ];
        let _ = palette;
        for ((button, movement), (face, tip)) in buttons.iter_mut().zip([
            Move::PreviousTable,
            Move::NextTable,
            Move::PreviousRow,
            Move::NextRow,
        ]).zip([
            (theme::outlined::Face::Label, "Previous table"),
            (theme::outlined::Face::Label, "Next table"),
            (theme::outlined::Face::Icon(Icon::ChevronLeft), "Previous row"),
            (theme::outlined::Face::Icon(Icon::ChevronRight), "Next row"),
        ]) {
            theme::outlined::style(button, face);
            button.set_tooltip(tip);
            let dispatch = send.clone();
            button.set_callback(move |_| dispatch(movement));
            let watch = watch_focus.clone();
            let close = close.clone();
            button.handle(move |_, event| {
                if matches!(event, Event::Focus | Event::Unfocus | Event::Hide) {
                    watch();
                }
                if event == Event::KeyDown && app::event_key() == Key::Escape {
                    close();
                    return true;
                }
                false
            });
        }
        // Tables are named; rows page with icon buttons beside them.
        for button in &buttons[2..] {
            panel.fixed(button, 40);
        }
        panel.end();
        panel.hide();
        Self { panel, buttons }
    }

    pub(crate) fn show(&mut self, view: &View) -> bool {
        let mut focus_disabled = false;
        for (button, available) in self.buttons.iter_mut().zip(view.navigation()) {
            if available {
                button.activate();
            } else {
                focus_disabled |= button.has_focus();
                button.deactivate();
            }
        }
        self.panel.show();
        focus_disabled
    }
}

pub(crate) struct View {
    source: String,
    tables: markdown_tables::Tables,
    table: usize,
    row: usize,
}

impl View {
    pub(crate) fn fixture(source: String) -> io::Result<Self> {
        let tables = markdown_tables::extract(&source, &AtomicBool::new(false))?;
        Ok(Self::new(source, tables))
    }

    pub(crate) fn new(source: String, tables: markdown_tables::Tables) -> Self {
        let row = usize::from(
            tables
                .tables
                .first()
                .is_some_and(|table| !table.rows.is_empty()),
        );
        Self {
            source,
            tables,
            table: 0,
            row,
        }
    }

    fn current(&self) -> Option<(&markdown_tables::Table, &markdown_tables::Row)> {
        let table = self.tables.tables.get(self.table)?;
        let row = if self.row == 0 {
            &table.header
        } else {
            table.rows.get(self.row - 1)?
        };
        Some((table, row))
    }

    pub(crate) fn navigation(&self) -> [bool; 4] {
        let Some((table, _)) = self.current() else {
            return [false; 4];
        };
        [
            self.table > 0,
            self.table + 1 < self.tables.tables.len(),
            self.row > 0,
            self.row < table.rows.len(),
        ]
    }

    pub(crate) fn step(&mut self, movement: Move) {
        let available = self.navigation();
        match movement {
            Move::PreviousTable if available[0] => {
                self.table -= 1;
                self.row = usize::from(!self.tables.tables[self.table].rows.is_empty());
            }
            Move::NextTable if available[1] => {
                self.table += 1;
                self.row = usize::from(!self.tables.tables[self.table].rows.is_empty());
            }
            Move::PreviousRow if available[2] => self.row -= 1,
            Move::NextRow if available[3] => self.row += 1,
            _ => {}
        }
    }

    pub(crate) fn offset(&self) -> Option<usize> {
        Some(self.current()?.1.source.start)
    }

    pub(crate) fn presentation(&self) -> (String, String) {
        let limit = if self.tables.incomplete {
            " · Incomplete"
        } else {
            ""
        };
        let Some((table, row)) = self.current() else {
            return (format!("No authored tables{limit}"), String::new());
        };
        let location = if self.row == 0 {
            "Header".into()
        } else {
            format!("Row {}/{}", self.row, table.rows.len())
        };
        let status = format!(
            "Table {}/{} · {location}{limit}",
            self.table + 1,
            self.tables.tables.len()
        );
        let mut body = String::new();
        for column in 0..table.alignments.len() {
            if column != 0 {
                body.push('\n');
            }
            let cell = |record: &markdown_tables::Row| {
                record
                    .cells
                    .get(column)
                    .and_then(|range| self.source.get(range.clone()))
                    .unwrap_or_default()
                    .trim()
            };
            let header = if self.row == 0 {
                ""
            } else {
                cell(&table.header)
            };
            if header.is_empty() {
                let _ = writeln!(body, "Column {}", column + 1);
            } else {
                push_caption(&mut body, header);
                body.push('\n');
            }
            push_caption(&mut body, cell(row));
            body.push('\n');
        }
        (status, body)
    }
}

fn push_caption(out: &mut String, text: &str) {
    let end = text.floor_char_boundary(text.len().min(512));
    out.extend(
        text[..end]
            .chars()
            .map(|ch| if ch.is_control() { ' ' } else { ch }),
    );
    if end < text.len() {
        out.push('…');
    }
}

pub(crate) fn layout_fixture() {
    let fixture =
        "| Increment | Recorded status |\n| --- | --- |\n| Α | Proposed |\n| Β | Held |\n";
    let mut view = View::fixture(fixture.into()).unwrap();
    let mut controls = Controls::new(|_| {}, || {}, || {});
    controls.panel.resize(0, 0, 390, 32);
    assert!(!controls.show(&view));
    controls.panel.layout();
    assert!(controls.buttons[..2].iter().all(|button| button.w() > 84));
    assert!(controls.buttons[2..].iter().all(|button| button.w() == 40));
    assert_eq!(view.navigation(), [false, false, true, true]);
    assert_eq!(
        view.presentation().1,
        "Increment\nΑ\n\nRecorded status\nProposed\n"
    );
    app::set_focus(&controls.buttons[3]);
    assert!(controls.buttons[3].has_focus());
    view.step(Move::NextRow);
    assert!(controls.show(&view));
    assert!(!controls.buttons[3].active());
    assert!(!controls.show(&view));
    assert!(fixture[view.offset().unwrap()..].starts_with("| Β |"));
    view.step(Move::PreviousRow);
    view.step(Move::PreviousRow);
    assert_eq!(view.offset(), Some(0));
    assert!(!view.navigation()[2]);
}
