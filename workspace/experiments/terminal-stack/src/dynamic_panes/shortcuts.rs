//! The keyboard shortcuts: one registry of every chord the workspace answers,
//! the user's overrides on top of it, and the one function that turns a key
//! event into a command.
//!
//! Each row of the registry has a stable id ("console.close"), a label, a group,
//! a default chord and what it does: a pane [`Command`] (customizable), the
//! workspace digits (Ctrl+Shift+1 to 9, listed but fixed), or a built-in key that
//! another part of the window handles (listed, fixed, and held against
//! conflicts). The defaults are exactly the chords `Command::from_shortcut`
//! matched before this module existed.
//!
//! Precedence while a terminal has the keyboard: a key that is exactly a
//! registered chord runs its command where it applies and never reaches the
//! terminal, where it does not either ([`registered`]); any other key goes to
//! the terminal untouched. [`rules::validate`] refuses every chord a
//! terminal program could need, so a custom shortcut cannot take one. While the
//! Settings recorder listens ([`recording`]) no key runs a command and no key
//! reaches a terminal.
//!
//! The live table is per UI thread. Only overrides are stored (see
//! `registration::shortcut_prefs`), as id and chord text, "None" for a command
//! the user unbound.
mod binding;
mod rules;

pub(super) use binding::{Binding, Mods};
pub(super) use rules::{customizable, validate, Reason};

use super::pane_controls::{Command, WorkspaceCommand};
use crate::pane_layout::{Axis, Direction, Order};
use fltk::enums::{Key, Shortcut};
use std::cell::{Cell, RefCell};

/// The headings of the Shortcuts page, in page order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    Consoles,
    Navigation,
    Arranging,
    Workspaces,
    Panels,
    Terminal,
}

impl Group {
    pub(super) const ALL: [Group; 6] = [
        Group::Consoles,
        Group::Navigation,
        Group::Arranging,
        Group::Workspaces,
        Group::Panels,
        Group::Terminal,
    ];

    pub(super) fn title(self) -> &'static str {
        match self {
            Group::Consoles => "Consoles",
            Group::Navigation => "Navigation",
            Group::Arranging => "Arranging",
            Group::Workspaces => "Workspaces",
            Group::Panels => "Panels",
            Group::Terminal => "Terminal",
        }
    }
}

/// When a command's chord applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum When {
    Always,
    /// Pane arrangement is available in this window.
    Arrangement,
    /// Pane arrangement is on.
    Arranging,
}

/// What a registry row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    /// A pane command; the row can be rebound or cleared.
    Command(Command, When),
    /// Ctrl+Shift+1 to 9: show workspace N. Listed, fixed.
    Digits,
    /// A key handled elsewhere in the window. Listed, fixed, held.
    Builtin,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Spec {
    pub(super) id: &'static str,
    pub(super) label: &'static str,
    pub(super) group: Group,
    /// The chord the row answers to until the user changes it, if any.
    pub(super) default: Option<Binding>,
    pub(super) target: Target,
}

const MAC: bool = cfg!(target_os = "macos");
const LINUX: bool = cfg!(target_os = "linux");

const fn cs(c: char) -> Binding {
    Binding::ctrl_shift(Key::from_char(c))
}

const fn command(id: &'static str, label: &'static str, group: Group, default: Binding, command: Command) -> Spec {
    unbound(id, label, group, Some(default), command)
}

/// A command row whose default chord can be none.
const fn unbound(id: &'static str, label: &'static str, group: Group, default: Option<Binding>, command: Command) -> Spec {
    Spec { id, label, group, default, target: Target::Command(command, When::Always) }
}

const fn builtin(id: &'static str, label: &'static str, group: Group, default: Binding) -> Spec {
    Spec { id, label, group, default: Some(default), target: Target::Builtin }
}

/// The registry. Ids are stable: they are what the preferences file stores.
pub(super) const SPECS: &[Spec] = &[
    command("console.new", "New console in the selected project", Group::Consoles, cs('n'), Command::New),
    command("console.new-terminal", "New terminal", Group::Consoles, cs('t'), Command::NewTerminal),
    command("console.rename", "Rename console", Group::Consoles, cs('r'), Command::Rename),
    command("console.menu", "Console menu", Group::Consoles, cs('m'), Command::PaneMenu),
    command("console.split-horizontal", "Split horizontally", Group::Consoles, cs('h'), Command::Split(Axis::Horizontal)),
    // On Linux Ctrl+Shift+V pastes (`main.rs`: `linux_paste_chord`); Split right
    // stays in the Split and move menu there.
    unbound("console.split-vertical", "Split vertically", Group::Consoles, if LINUX { None } else { Some(cs('v')) }, Command::Split(Axis::Vertical)),
    command("console.zoom", "Zoom console", Group::Consoles, cs('z'), Command::Zoom),
    command("console.minimize", "Minimize console", Group::Consoles, cs('d'), Command::Minimize),
    command("console.close", "Close console", Group::Consoles, cs('w'), Command::Close),
    command("navigate.left", "Select the console to the left", Group::Navigation, Binding::ctrl_shift(Key::Left), Command::SelectDirection(Direction::Left)),
    command("navigate.right", "Select the console to the right", Group::Navigation, Binding::ctrl_shift(Key::Right), Command::SelectDirection(Direction::Right)),
    command("navigate.up", "Select the console above", Group::Navigation, Binding::ctrl_shift(Key::Up), Command::SelectDirection(Direction::Up)),
    command("navigate.down", "Select the console below", Group::Navigation, Binding::ctrl_shift(Key::Down), Command::SelectDirection(Direction::Down)),
    command("navigate.previous", "Previous console", Group::Navigation, Binding::ctrl_shift(Key::PageUp), Command::SelectOrder(Order::Earlier)),
    command("navigate.next", "Next console", Group::Navigation, Binding::ctrl_shift(Key::PageDown), Command::SelectOrder(Order::Later)),
    command("navigate.attention", "Next console needing attention", Group::Navigation, Binding::ctrl_shift(Key::F5), Command::SelectAttention),
    Spec { id: "arrange.toggle", label: "Arrange panes", group: Group::Arranging, default: Some(Binding::ctrl_shift(Key::F6)), target: Target::Command(Command::ToggleArrange, When::Arrangement) },
    Spec { id: "arrange.move-earlier", label: "Move console earlier (while arranging)", group: Group::Arranging, default: Some(cs('[')), target: Target::Command(Command::Move(Order::Earlier), When::Arranging) },
    Spec { id: "arrange.move-later", label: "Move console later (while arranging)", group: Group::Arranging, default: Some(cs(']')), target: Target::Command(Command::Move(Order::Later), When::Arranging) },
    command("workspace.next", "Next workspace", Group::Workspaces, cs('.'), Command::Workspace(WorkspaceCommand::Next)),
    command("workspace.previous", "Previous workspace", Group::Workspaces, cs(','), Command::Workspace(WorkspaceCommand::Previous)),
    command("workspace.close", "Close the shown workspace", Group::Workspaces, cs('q'), Command::Workspace(WorkspaceCommand::Close)),
    Spec { id: "workspace.show", label: "Show workspace 1 to 9", group: Group::Workspaces, default: Some(cs('1')), target: Target::Digits },
    command("panel.projects", "Projects", Group::Panels, cs('p'), Command::Projects),
    command("panel.bookmarks", "Bookmarks", Group::Panels, cs('b'), Command::Bookmarks),
    command("panel.settings", "Settings", Group::Panels, cs('s'), Command::Settings),
    command("panel.sidebar", "Move the keyboard to the sidebar", Group::Panels, cs('e'), Command::Sidebar),
    command("panel.inspector", "Show or hide the Document inspector", Group::Panels, Binding::ctrl_shift(Key::F12), Command::Inspector),
    builtin("panel.search", "Search project", Group::Panels, if MAC { Binding::of(Key::from_char('k'), Mods::CMD.with(Mods::SHIFT)) } else { cs('k') }),
    builtin("panel.navigation", "Show or hide the plant navigation", Group::Panels, Binding::ctrl_shift(Key::F9)),
    builtin("panel.references", "Terminal references", Group::Panels, Binding::ctrl_shift(Key::F8)),
    builtin("panel.appearance", "Settings (appearance)", Group::Panels, Binding::ctrl_shift(Key::F10)),
    builtin("terminal.find", "Find in terminal", Group::Terminal, Binding::ctrl_shift(Key::F11)),
    builtin("terminal.review", "Review terminal output", Group::Terminal, Binding::ctrl_shift(Key::F7)),
    builtin("clipboard.copy", "Copy", Group::Terminal, if MAC { Binding::of(Key::from_char('c'), Mods::CMD) } else { cs('c') }),
    builtin("clipboard.paste", "Paste", Group::Terminal, if MAC { Binding::of(Key::from_char('v'), Mods::CMD) } else { Binding::of(Key::Insert, Mods::SHIFT) }),
    builtin("terminal.history-up", "Scroll terminal history up", Group::Terminal, Binding::of(Key::PageUp, Mods::SHIFT)),
    builtin("terminal.history-down", "Scroll terminal history down", Group::Terminal, Binding::of(Key::PageDown, Mods::SHIFT)),
];

/// Rows newer than some saved maps, whose default a user may have given to
/// another command meanwhile (see [`Table::install`]).
const LATER_ROWS: [&str; 1] = ["panel.inspector"];

pub(super) fn spec(id: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|spec| spec.id == id)
}

/// Where a key arrives, for the chords that depend on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Context {
    pub(super) arrangement_enabled: bool,
    pub(super) arranging: bool,
}

/// A change to the table, from the Settings page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edit {
    Set(&'static str, Binding),
    /// Back to the default chord.
    Reset(&'static str),
    /// No chord: the key goes to the terminal.
    Clear(&'static str),
    ResetAll,
}

/// A refused edit: why, and the chord it was about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Refusal {
    pub(super) reason: Reason,
    pub(super) binding: Binding,
}

impl Refusal {
    pub(super) fn message(self) -> String {
        self.reason.message(self.binding, MAC)
    }
}

/// The registry's defaults with the user's overrides. `None` in an override is
/// a command the user unbound.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Table {
    overrides: Vec<(&'static str, Option<Binding>)>,
}

impl Table {
    /// The chord a row answers to now, if any.
    pub(super) fn binding(&self, spec: &Spec) -> Option<Binding> {
        match self.overrides.iter().find(|(id, _)| *id == spec.id) {
            Some((_, binding)) => *binding,
            None => spec.default,
        }
    }

    pub(super) fn is_overridden(&self, id: &str) -> bool {
        self.overrides.iter().any(|(edited, _)| *edited == id)
    }

    /// Whether `spec` answers to `binding` now, the digits row to its whole
    /// Ctrl+Shift+1 to 9 family.
    fn holds(&self, spec: &Spec, binding: Binding) -> bool {
        match spec.target {
            Target::Digits => {
                binding.mods == Mods::CTRL_SHIFT && binding.char().is_some_and(|c| ('1'..='9').contains(&c))
            }
            _ => self.binding(spec) == Some(binding),
        }
    }

    /// The row other than `except` that holds `binding` (its digits family
    /// included).
    pub(super) fn owner(&self, binding: Binding, except: &str) -> Option<&'static Spec> {
        SPECS.iter().filter(|spec| spec.id != except).find(|spec| self.holds(spec, binding))
    }

    /// Whether a key event is exactly a chord of this table, whatever its row
    /// does and whether or not it applies now (SPEC-0002 §6.4): such a key never
    /// reaches a terminal, run or not.
    pub(super) fn registered(&self, key: Key, state: Shortcut) -> bool {
        Binding::from_event(key, state)
            .is_some_and(|binding| SPECS.iter().any(|spec| self.holds(spec, binding)))
    }

    /// The built-in row a key event is exactly, if any. A paste chord no row
    /// holds (Linux's Ctrl+Shift+V) is the Paste row's too, as on a running pane.
    fn builtin_row(&self, key: Key, state: Shortcut) -> Option<&'static Spec> {
        match self.owner(Binding::from_event(key, state)?, "") {
            None if crate::clipboard_paste_shortcut(key, state) => spec("clipboard.paste"),
            row => row.filter(|spec| spec.target == Target::Builtin),
        }
    }

    /// The command a key event runs, if it is exactly a registered chord.
    pub(super) fn resolve(&self, key: Key, state: Shortcut, context: Context) -> Option<Command> {
        let binding = Binding::from_event(key, state)?;
        if binding.mods == Mods::CTRL_SHIFT {
            if let Some(digit @ '1'..='9') = binding.char() {
                return Some(Command::Workspace(WorkspaceCommand::Show(digit as u8 - b'1')));
            }
        }
        SPECS.iter().find_map(|spec| match spec.target {
            Target::Command(command, when) if self.binding(spec) == Some(binding) => {
                let applies = match when {
                    When::Always => true,
                    When::Arrangement => context.arrangement_enabled,
                    When::Arranging => context.arrangement_enabled && context.arranging,
                };
                applies.then_some(command)
            }
            _ => None,
        })
    }

    fn set(&mut self, id: &'static str, value: Option<Binding>) {
        self.overrides.retain(|(edited, _)| *edited != id);
        let default = spec(id).and_then(|spec| spec.default);
        if value != default {
            self.overrides.push((id, value));
            // Registry order, so two tables with the same overrides are equal.
            let rank = |id: &str| SPECS.iter().position(|spec| spec.id == id);
            self.overrides.sort_by_key(|(id, _)| rank(id));
        }
    }

    /// Apply one edit, or say why not; a refused edit changes nothing.
    pub(super) fn apply(&mut self, edit: Edit) -> Result<(), Refusal> {
        let id = match edit {
            Edit::ResetAll => {
                self.overrides.clear();
                return Ok(());
            }
            Edit::Set(id, _) | Edit::Reset(id) | Edit::Clear(id) => id,
        };
        let Some(row) = spec(id) else {
            return Err(Refusal { reason: Reason::Fixed, binding: cs('?') });
        };
        if !customizable(row) {
            return Err(Refusal { reason: Reason::Fixed, binding: row.default.unwrap_or(cs('?')) });
        }
        match edit {
            Edit::Set(_, binding) => {
                validate(binding, id, self).map_err(|reason| Refusal { reason, binding })?;
                self.set(row.id, Some(binding));
            }
            Edit::Reset(_) => {
                // A default can be taken by another command's override meanwhile.
                if let Some(default) = row.default {
                    validate(default, id, self).map_err(|reason| Refusal { reason, binding: default })?;
                }
                self.set(row.id, row.default);
            }
            Edit::Clear(_) => self.set(row.id, None),
            Edit::ResetAll => {}
        }
        Ok(())
    }

    /// The table a saved list of overrides gives, and a line for each entry
    /// that was ignored: an unknown or fixed id, unreadable text, a chord the
    /// rules refuse, or one that now conflicts (a row of `LATER_ROWS` with no
    /// entry gives its default up instead). An ignored entry keeps its
    /// default; nothing here fails.
    pub(super) fn install(saved: &[(String, String)]) -> (Table, Vec<String>) {
        let mut table = Table::default();
        let mut ignored = Vec::new();
        let mut candidates = Vec::new();
        for (id, text) in saved {
            let Some(row) = spec(id).filter(|row| customizable(row)) else {
                ignored.push(format!("unknown shortcut \"{id}\""));
                continue;
            };
            if table.is_overridden(row.id) {
                ignored.push(format!("a second entry for \"{id}\""));
                continue;
            }
            if text == "None" {
                table.set(row.id, None);
                continue;
            }
            let Some(binding) = Binding::parse(text) else {
                ignored.push(format!("\"{id}\": unreadable chord \"{text}\""));
                continue;
            };
            // Release every replaced default before checking conflicts. A saved
            // map can contain swaps or refer to a key cleared later in the file.
            if Some(binding) != row.default {
                table.set(row.id, None);
                candidates.push((row, binding));
            }
        }
        // A row added after the file was written gives way to the user's own
        // choice of its default (SPEC-0002 §6.4 `new_row_default`).
        for id in LATER_ROWS {
            let row = spec(id).expect("a registered row");
            if !saved.iter().any(|(saved, _)| saved == id)
                && candidates.iter().any(|(_, binding)| Some(*binding) == row.default)
            {
                table.set(row.id, None);
            }
        }
        // The first claimant keeps a disputed chord. Restoring a rejected
        // row's default can invalidate an earlier claim, even along a chain.
        // Each repeat removes at least one candidate.
        loop {
            let before = candidates.len();
            candidates.retain(|&(row, binding)| {
                if let Err(reason) = validate(binding, row.id, &table) {
                    ignored.push(format!("\"{}\": {}", row.id, reason.message(binding, MAC)));
                    table.set(row.id, row.default);
                    return false;
                }
                if table.binding(row) != Some(binding) {
                    table.set(row.id, Some(binding));
                }
                true
            });
            if candidates.len() == before {
                break;
            }
        }
        (table, ignored)
    }

    /// The overrides as stored: id and chord text ("None" when unbound), in
    /// registry order.
    pub(super) fn stored(&self) -> Vec<(String, String)> {
        SPECS
            .iter()
            .filter_map(|spec| {
                let (_, binding) = self.overrides.iter().find(|(id, _)| *id == spec.id)?;
                Some((
                    spec.id.to_owned(),
                    binding.map_or_else(|| "None".to_owned(), Binding::text),
                ))
            })
            .collect()
    }
}

thread_local! {
    static LIVE: RefCell<Table> = RefCell::new(Table::default());
    static RECORDING: Cell<bool> = const { Cell::new(false) };
    static INTERNED: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

/// A copy of the live table.
pub(super) fn live() -> Table {
    LIVE.with(|table| table.borrow().clone())
}

/// The command a key runs in the live table; none while the recorder listens.
pub(super) fn resolve(key: Key, state: Shortcut, context: Context) -> Option<Command> {
    if recording() {
        return None;
    }
    LIVE.with(|table| table.borrow().resolve(key, state, context))
}

/// Whether a key is exactly a chord of the live table (see [`Table::registered`]).
pub(super) fn registered(key: Key, state: Shortcut) -> bool {
    LIVE.with(|table| table.borrow().registered(key, state))
}

/// The built-in row of the live table a key is exactly (see [`Table::builtin_row`]).
pub(super) fn builtin_row(key: Key, state: Shortcut) -> Option<&'static Spec> {
    LIVE.with(|table| table.borrow().builtin_row(key, state))
}

pub(super) fn apply(edit: Edit) -> Result<(), Refusal> {
    LIVE.with(|table| table.borrow_mut().apply(edit))
}

/// Replace the live table with the saved overrides; returns what was ignored.
pub(super) fn install(saved: &[(String, String)]) -> Vec<String> {
    let (table, ignored) = Table::install(saved);
    LIVE.with(|live| *live.borrow_mut() = table);
    ignored
}

pub(super) fn stored() -> Vec<(String, String)> {
    LIVE.with(|table| table.borrow().stored())
}

/// The Settings recorder is listening: every key is its, none runs a command
/// and none reaches a terminal.
pub(super) fn recording() -> bool {
    RECORDING.with(Cell::get)
}

pub(super) fn set_recording(on: bool) {
    RECORDING.with(|flag| flag.set(on));
}

/// The live chord of `command`, as a tooltip spells it ("Ctrl+Shift+W"), or
/// `None` when it has none.
pub(super) fn display(command: Command) -> Option<String> {
    LIVE.with(|table| {
        let table = table.borrow();
        SPECS
            .iter()
            .find(|spec| matches!(spec.target, Target::Command(c, _) if c == command))
            .and_then(|spec| table.binding(spec))
            .map(|binding| binding.display(MAC))
    })
}

/// `text` with the live chord of `command` in brackets, or `text` alone.
pub(super) fn with_chord(text: &str, command: Command) -> String {
    match display(command) {
        Some(chord) => format!("{text} ({chord})"),
        None => text.to_owned(),
    }
}

/// FLTK keeps the tooltip pointer after the hover callback returns.
pub(super) fn tooltip(text: &str, command: Command) -> &'static std::ffi::CStr {
    intern_c(with_chord(text, command))
}

/// A `'static` copy of `text`, kept once per distinct text, for the APIs that
/// take only static strings (menu hints, canvas tooltips). The set is bounded
/// by the chords a user ever assigns.
pub(super) fn intern(text: String) -> &'static str {
    INTERNED.with(|all| {
        let mut all = all.borrow_mut();
        if let Some(found) = all.iter().find(|known| **known == text) {
            return *found;
        }
        let leaked: &'static str = Box::leak(text.into_boxed_str());
        all.push(leaked);
        leaked
    })
}

/// [`intern`] for a C string (a canvas tooltip).
pub(super) fn intern_c(text: String) -> &'static std::ffi::CStr {
    let mut bytes = text.replace('\0', "").into_bytes();
    bytes.push(0);
    let stored = intern(String::from_utf8(bytes).unwrap_or_default());
    std::ffi::CStr::from_bytes_with_nul(stored.as_bytes()).unwrap_or(c"")
}

#[cfg(test)]
mod tests;
