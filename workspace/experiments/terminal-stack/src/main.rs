//! Optional native CYPRESS Workspace and its explicit terminal fixtures.
// Windows release builds use the GUI subsystem so no console window opens
// behind the app. Unit-test executables (`cfg(test)`) and debug builds stay
// console programs so their output is captured and `cargo run` prints.
#![cfg_attr(all(windows, not(test), not(debug_assertions)), windows_subsystem = "windows")]
mod authored_outline;
mod bench;
mod capture;
#[cfg(feature = "plant-link-check")]
#[path = "../../../src/document_links.rs"]
mod document_links;
#[cfg(feature = "plant-link-check")]
#[path = "../../../src/document_search.rs"]
mod document_search;
mod fsid;
mod dynamic_panes;
mod grid_damage;
mod hit_test;
mod app_icon;
mod icons;
#[cfg(feature = "plant-link-check")]
#[path = "../../../src/identifier.rs"]
mod identifier;
#[cfg(feature = "plant-link-check")]
mod link_demo;
mod login_path;
#[cfg(feature = "plant-link-check")]
mod markdown;
#[cfg(feature = "plant-link-check")]
#[path = "../../../src/markdown_tables.rs"]
mod markdown_tables;
mod pane_layout;
mod process_cwd;
mod process_probe;
mod program_copy;
#[cfg(test)]
mod program_copy_tests;
#[cfg(test)]
mod osc52_tests;
#[cfg(feature = "plant-link-check")]
mod project_paths;
#[cfg(all(test, feature = "plant-link-check"))]
mod terminal_path_links_tests;
#[cfg(test)]
mod main_paste_tests;
#[cfg(feature = "plant-link-check")]
#[path = "../../../src/plant.rs"]
mod plant;
#[cfg(feature = "plant-link-check")]
mod reader_image;
#[cfg(feature = "plant-link-check")]
mod reader_image_view;
#[cfg(feature = "plant-link-check")]
mod reader_tables;
#[cfg(feature = "plant-link-check")]
mod recorded_evidence;
mod redraw_gate;
mod render;
mod render_fast;
mod source_pages;
mod terminal_admission;
#[cfg(test)]
#[cfg(unix)]
mod terminal_apps_tests;
mod terminal_drop;
mod terminal_focus;
mod terminal_geometry;
mod terminal_input;
#[cfg(all(test, target_os = "macos"))]
mod terminal_job_cleanup_tests;
mod terminal_links;
mod terminal_mouse;
mod terminal_palette;
mod terminal_paste;
mod terminal_pointer;
mod terminal_selection;
#[cfg(unix)]
mod termination;
mod theme;
#[cfg(windows)]
mod winsys;
use alacritty_terminal::{
    event::{Event as TerminalEvent, EventListener, WindowSize},
    grid::Scroll,
    term::{cell::Flags, test::TermSize, ClipboardType, Config, Term},
    vte::ansi::{OutputLimitExceeded, Processor},
};
use fltk::{
    app,
    button::Button,
    draw,
    enums::{Align, Event, Font, Key, Shortcut},
    frame::Frame,
    group::{Flex, Tile},
    prelude::*,
    text::{StyleTableEntryExt, TextAttr, TextBuffer, TextDisplay, WrapMode},
    window::Window,
};
#[cfg(unix)]
use std::fs::File;
#[cfg(unix)]
use std::os::{fd::BorrowedFd, unix::net::UnixStream};
use portable_pty::{native_pty_system, Child, CommandBuilder, ExitStatus, MasterPty};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    io::{self, Read, Write},
    rc::Rc,
    sync::{
        atomic::{AtomicBool, AtomicU8, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};
use terminal_geometry::{ResizeState, TerminalSize, TextSize, CELL_HEIGHT, CELL_WIDTH};

const MAX_OSC_PAYLOAD_BYTES: usize = 64 * 1024;
const MAX_CELL_ZERO_WIDTH_CHARS: usize = 64;
static OUTPUT_LIMITS: OnceLock<OutputLimits> = OnceLock::new();

struct OutputLimits {
    osc_payload_bytes: usize,
    cell_zero_width_chars: usize,
}

impl OutputLimits {
    const DEFAULT: Self = Self {
        osc_payload_bytes: MAX_OSC_PAYLOAD_BYTES,
        cell_zero_width_chars: MAX_CELL_ZERO_WIDTH_CHARS,
    };

    fn from_env() -> io::Result<Self> {
        fn read(name: &str, max: usize) -> io::Result<usize> {
            match std::env::var(name) {
                Ok(value) => value
                    .parse::<usize>()
                    .ok()
                    .filter(|value| (1..=max).contains(value))
                    .ok_or_else(|| {
                        io::Error::other(format!("{name} must be an integer from 1 to {max}"))
                    }),
                Err(std::env::VarError::NotPresent) => Ok(max),
                Err(error) => Err(io::Error::other(format!("{name}: {error}"))),
            }
        }

        Ok(Self {
            osc_payload_bytes: read("CYPRESS_TERMINAL_OSC_BYTES", MAX_OSC_PAYLOAD_BYTES)?,
            cell_zero_width_chars: read(
                "CYPRESS_TERMINAL_CELL_ZERO_WIDTH_CHARS",
                MAX_CELL_ZERO_WIDTH_CHARS,
            )?,
        })
    }

    fn selected() -> &'static Self {
        OUTPUT_LIMITS.get().unwrap_or(&Self::DEFAULT)
    }
}

fn allow_terminal_character(term: &Term<EventSink>, character: char) -> bool {
    use unicode_width::UnicodeWidthChar;

    if character.width() != Some(0) {
        return true;
    }

    // Mirror Alacritty 0.25.1's zero-width target selection. Test this when
    // changing the terminal engine or its Unicode width dependency.
    let grid = term.grid();
    let mut column = grid.cursor.point.column;
    if !grid.cursor.input_needs_wrap {
        column.0 = column.0.saturating_sub(1);
    }
    let row = &grid[grid.cursor.point.line];
    if row[column].flags.contains(Flags::WIDE_CHAR_SPACER) {
        column.0 = column.0.saturating_sub(1);
    }
    row[column].zerowidth().map_or(0, <[char]>::len)
        < OutputLimits::selected().cell_zero_width_chars
}

fn session_processor() -> Processor {
    let mut parser = Processor::new();
    parser.set_osc_payload_limit(OutputLimits::selected().osc_payload_bytes);
    parser.disable_osc8();
    parser
}

const MAX_INPUT_BYTES: usize = terminal_paste::CHUNK_BYTES;
const MAX_INPUT_CHUNKS: usize = 64;
// Releases stay FIFO and have a separate allowance during input backpressure.
const MAX_INPUT_WITH_RELEASES: usize = MAX_INPUT_CHUNKS * 2;
const MAX_FOCUS_REPORTS: usize = 32;
const FOCUS_REPORT_QUEUE_FULL: &str = "Terminal focus report queue is full";
const MAX_REPLY_EVENTS: usize = 64;
const PROTOCOL_REPLY_FAILURE: &str =
    "Terminal protocol replies could not be queued. Input closed; retry the console.";
const KEYBOARD_BACKPRESSURE_NOTICE: &str =
    "Terminal input was not sent. Press Ctrl+C to resume keyboard input.";
const OUTPUT_CHUNKS_PER_RECEIVE: usize = 16;
const CLIPBOARD_EMPTY_NOTICE: &str = "The clipboard has no text to paste";
const SELECTION_EMPTY_NOTICE: &str = "No selected text to paste";
const PASTE_RETRY_NOTICE: &str =
    "Paste was not queued. Retry the paste or press Ctrl+C before submitting the line.";

// A fixed system scratch root, never the caller's TMPDIR (which may point into
// a registered plant). /tmp is a symlink to /private/tmp on macOS.
#[cfg(target_os = "macos")]
const SHELL_SCRATCH_BASE: &str = "/private/tmp";
#[cfg(all(unix, not(target_os = "macos")))]
const SHELL_SCRATCH_BASE: &str = "/tmp";

/// The system scratch directory for disposable consoles and fixtures. Windows
/// has no fixed path: its per-user temporary directory is used.
fn shell_scratch_base() -> std::path::PathBuf {
    #[cfg(unix)]
    return std::path::PathBuf::from(SHELL_SCRATCH_BASE);
    #[cfg(windows)]
    return std::env::temp_dir();
}

struct ClipboardPaste<T> {
    // FLTK may dispatch several native events before the outer loop resumes.
    // Keep clipboard operations and later terminal input in event order.
    pending: RefCell<VecDeque<(ClipboardInput<T>, u64)>>,
    draining: Cell<bool>,
    reading: Cell<Option<T>>,
    /// The Workspace selection (SPEC-0002 §6.5 `workspace_selection`): the
    /// console and text of the user's newest pointer selection, what a middle
    /// click pastes. Only a selection's end fills it, never a program.
    selection: RefCell<Option<(T, String)>>,
}

#[derive(Default)]
struct PointerQueue {
    generation: Cell<u64>,
    accepted_buttons: Cell<u8>,
}

impl PointerQueue {
    fn reset(&self) {
        self.generation.set(self.generation.get().wrapping_add(1));
        self.accepted_buttons.set(0);
    }

    fn accepts_release(&self, button: Option<terminal_mouse::Button>) -> bool {
        button.is_some_and(|button| self.accepted_buttons.get() & (1 << button as u8) != 0)
    }

    fn record_acceptance(&self, event: Event, button: Option<terminal_mouse::Button>) {
        let Some(button) = button else { return };
        let buttons = self.accepted_buttons.get();
        let pressed = 1 << button as u8;
        // A queued press is a candidate. The terminal router picks the actual
        // gesture owner after earlier viewport operations have replayed.
        match event {
            Event::Push => self.accepted_buttons.set(buttons | pressed),
            Event::Released => self.accepted_buttons.set(buttons & !pressed),
            _ => {}
        }
    }
}

enum ClipboardInput<T> {
    Paste(T, u64),
    /// A middle-click paste: the same read and rules as `Paste`, of PRIMARY.
    PastePrimary(T, u64),
    /// Text delivered by a file drop: a paste whose text is already in hand.
    Dropped(T, u64, String),
    Copy(T, Result<Option<String>, terminal_selection::CopyError>),
    CopySelection(T),
    Viewport {
        run: Box<dyn FnOnce()>,
        release: bool,
    },
    Scroll(T, Scroll),
    Key(T, Vec<u8>),
    PasteRecovery(T, u64),
    GuardedSubmission(T, u64, Vec<u8>),
    Release(T, Vec<u8>),
    FocusReport(T, Box<dyn FnOnce()>),
}

impl<T> Default for ClipboardPaste<T> {
    fn default() -> Self {
        Self {
            pending: RefCell::new(VecDeque::new()),
            draining: Cell::new(false),
            reading: Cell::new(None),
            selection: RefCell::new(None),
        }
    }
}

impl<T: Copy + Eq> ClipboardPaste<T> {
    #[cfg(test)]
    fn request(&self, target: T) -> bool {
        self.push(ClipboardInput::Paste(target, 0))
    }

    fn request_paste(&self, target: T, session: &mut Session) -> bool {
        self.request_read(ClipboardInput::Paste(target, session.paste_rejection_epoch), session)
    }

    fn request_primary_paste(&self, target: T, session: &mut Session) -> bool {
        self.request_read(
            ClipboardInput::PastePrimary(target, session.paste_rejection_epoch),
            session,
        )
    }

    fn request_read(&self, input: ClipboardInput<T>, session: &mut Session) -> bool {
        if self.push_stamped(input, session.keyboard_rejection_epoch) {
            return true;
        }
        session.block_paste_submission();
        false
    }

    fn request_drop(&self, target: T, session: &mut Session, text: String) -> bool {
        if self.push_stamped(
            ClipboardInput::Dropped(target, session.paste_rejection_epoch, text),
            session.keyboard_rejection_epoch,
        ) {
            return true;
        }
        session.block_paste_submission();
        false
    }

    fn request_copy(&self, target: T, session: &mut Session) {
        let mut pending = self.pending.borrow_mut();
        if pending.len() >= MAX_INPUT_CHUNKS {
            session.input_notice = Some("Terminal input queue is full".into());
            return;
        }
        let input = if self.draining.get() || !pending.is_empty() {
            ClipboardInput::CopySelection(target)
        } else {
            ClipboardInput::Copy(target, terminal_selection::copy_text(&session.term))
        };
        pending.push_back((input, 0));
    }

    /// A local selection in `console` ended with `selection`: its text is now
    /// the Workspace selection, and on X11 PRIMARY as well. A release that
    /// selects nothing keeps both; a selection that cannot be copied empties
    /// the slot and leaves PRIMARY alone (SPEC-0002 §7.4
    /// WORKSPACE_SELECTION_REFUSED).
    fn select(
        &self,
        console: T,
        selection: Result<Option<String>, terminal_selection::CopyError>,
    ) {
        match selection {
            Ok(None) => {}
            Ok(Some(text)) => {
                terminal_paste::share_primary(&text);
                self.selection.replace(Some((console, text)));
            }
            Err(_) => {
                self.selection.replace(None);
            }
        }
    }

    /// The pane of `console` is gone: forget text selected in it.
    fn forget_selection(&self, console: T) {
        let mut selection = self.selection.borrow_mut();
        if selection.as_ref().is_some_and(|(id, _)| *id == console) {
            *selection = None;
        }
    }

    /// What a middle click pastes (SPEC-0002 §6.5 `middle_click_read`).
    fn primary_text(&self) -> Result<Option<String>, terminal_paste::PasteError> {
        let selection = self.selection.borrow();
        terminal_paste::primary_text(selection.as_ref().map(|(_, text)| text.as_str()))
    }

    fn cancel(&self, target: T) {
        self.cancel_matching_pastes(|id| id == target);
    }

    fn cancel_pastes(&self) {
        self.cancel_matching_pastes(|_| true);
    }

    fn cancel_matching_pastes(&self, matches: impl Fn(T) -> bool) {
        let mut canceled = Vec::new();
        if let Some(target) = self.reading.get().filter(|target| matches(*target)) {
            self.reading.set(None);
            canceled.push(target);
        }
        // Keep preceding and independent keys. A submit key after a canceled
        // paste would act on the old command line instead of the pasted text.
        self.pending.borrow_mut().retain(|(input, _)| match input {
            ClipboardInput::Paste(id, _) | ClipboardInput::PastePrimary(id, _)
                if matches(*id) =>
            {
                if !canceled.contains(id) {
                    canceled.push(*id);
                }
                false
            }
            ClipboardInput::PasteRecovery(id, _) => {
                canceled.retain(|target| target != id);
                true
            }
            ClipboardInput::Key(id, bytes) if bytes == b"\x03" => {
                canceled.retain(|target| target != id);
                true
            }
            ClipboardInput::Key(id, bytes) if canceled.contains(id) => !submission_key(bytes),
            ClipboardInput::GuardedSubmission(id, _, _) => !canceled.contains(id),
            _ => true,
        });
    }

    fn hold_multiline_paste(&self, target: T) {
        // The current paste has already reached the front of the FIFO.
        // Leave independent destinations and terminal mouse releases alone.
        self.cancel(target);
        self.cancel_later_terminal_keys(target);
    }

    fn discard_paste_submissions(&self, target: T) {
        let mut dependent = true;
        self.pending.borrow_mut().retain(|(input, _)| match input {
            ClipboardInput::Paste(id, _)
            | ClipboardInput::PastePrimary(id, _)
            | ClipboardInput::PasteRecovery(id, _)
                if *id == target =>
            {
                dependent = false;
                true
            }
            ClipboardInput::Key(id, bytes) if *id == target && bytes == b"\x03" => {
                dependent = false;
                true
            }
            ClipboardInput::Key(id, bytes) if *id == target && dependent => !submission_key(bytes),
            ClipboardInput::GuardedSubmission(id, _, _) if *id == target => !dependent,
            _ => true,
        });
    }

    fn cancel_later_terminal_keys(&self, target: T) {
        self.pending.borrow_mut().retain(|(input, _)| {
            !matches!(input, ClipboardInput::Key(id, _) | ClipboardInput::PasteRecovery(id, _) | ClipboardInput::GuardedSubmission(id, _, _) | ClipboardInput::Scroll(id, _) if *id == target)
        });
    }

    fn discard_session(&self, target: T) {
        self.cancel(target);
        self.pending.borrow_mut().retain(|(input, _)| {
            let session = match input {
                ClipboardInput::Paste(id, _)
                | ClipboardInput::PastePrimary(id, _)
                | ClipboardInput::Dropped(id, _, _)
                | ClipboardInput::Copy(id, _)
                | ClipboardInput::CopySelection(id)
                | ClipboardInput::Scroll(id, _)
                | ClipboardInput::Key(id, _)
                | ClipboardInput::PasteRecovery(id, _)
                | ClipboardInput::GuardedSubmission(id, _, _)
                | ClipboardInput::Release(id, _)
                | ClipboardInput::FocusReport(id, _) => Some(*id),
                ClipboardInput::Viewport { .. } => None,
            };
            session != Some(target)
        });
    }

    fn has_pending(&self) -> bool {
        self.draining.get() || !self.pending.borrow().is_empty()
    }

    fn viewport_action(&self, action: impl FnOnce() + 'static, release: bool) -> bool {
        if self.has_pending() {
            return self.push(ClipboardInput::Viewport {
                run: Box::new(action),
                release,
            });
        }
        action();
        true
    }

    fn queue_pointer_action(
        &self,
        state: &Rc<PointerQueue>,
        input: terminal_pointer::Input,
        run: impl FnOnce() + 'static,
    ) -> bool {
        let event = input.event;
        if event == Event::Released && !state.accepts_release(input.button) {
            return true;
        }
        let expected = state.generation.get();
        let replay_state = state.clone();
        let queued = self.viewport_action(
            move || {
                if replay_state.generation.get() == expected {
                    run();
                }
            },
            event == Event::Released,
        );
        if queued && state.generation.get() == expected {
            state.record_acceptance(event, input.button);
        }
        queued
    }

    fn queue_pointer(
        &self,
        frame: &Frame,
        input: terminal_pointer::Input,
        pointer_queue: &Rc<PointerQueue>,
        route: &Rc<impl Fn(&mut Frame, terminal_pointer::Input) + 'static>,
    ) -> bool {
        let route = Rc::downgrade(route);
        let event = input.event;
        let geometry = (frame.x(), frame.y(), frame.w(), frame.h());
        let mut frame = frame.clone();
        self.queue_pointer_action(pointer_queue, input, move || {
            if frame.was_deleted() {
                return;
            }
            if let Some(route) = route.upgrade() {
                let current = (frame.x(), frame.y(), frame.w(), frame.h());
                // Captured coordinates no longer identify the same text after layout changes.
                // Always allow release/leave to finish an existing gesture.
                if current == geometry || event == Event::Leave {
                    route(&mut frame, input);
                } else if event == Event::Released {
                    route(&mut frame, input.outside_viewport());
                } else {
                    route(&mut frame, input.with_event(Event::Leave));
                }
            }
        })
    }

    fn scroll(&self, target: T, session: &mut Session, delta: i32) -> bool {
        self.scroll_viewport(target, session, Scroll::Delta(delta))
    }

    fn scroll_viewport(&self, target: T, session: &mut Session, scroll: Scroll) -> bool {
        if !self.has_pending() {
            return session.scrollback(scroll);
        }
        if self.push(ClipboardInput::Scroll(target, scroll)) {
            return false;
        }
        session.input_notice = Some("Terminal input queue is full".into());
        true
    }

    fn write_key(&self, target: T, session: &mut Session, bytes: Vec<u8>) -> bool {
        let pending = self.has_pending();
        let epoch = session.paste_rejection_epoch;
        let blocked = session.paste_submission_blocked();
        if !pending {
            if blocked && bytes == b"\x03" {
                return session.recover_paste(epoch);
            }
            if blocked && submission_key(&bytes) {
                session.input_notice = Some(PASTE_RETRY_NOTICE.into());
                return true;
            }
            return session.write_terminal_key(&bytes);
        }
        if bytes.len() > MAX_INPUT_BYTES {
            session.block_outer_keyboard();
            return true;
        }
        // A recovery may already be ahead of this Enter in the FIFO.
        // Check the recovery epoch when Enter reaches the writer.
        let input = if blocked && bytes == b"\x03" {
            ClipboardInput::PasteRecovery(target, epoch)
        } else if blocked && submission_key(&bytes) {
            ClipboardInput::GuardedSubmission(target, epoch, bytes)
        } else {
            ClipboardInput::Key(target, bytes)
        };
        if self.push_stamped(input, session.keyboard_rejection_epoch) {
            return false;
        }
        session.block_outer_keyboard();
        true
    }

    fn finish_pointer(
        &self,
        target: T,
        session: &mut Session,
        pointer: &mut terminal_pointer::Pointer,
    ) -> bool {
        let Some(bytes) = pointer.release_on_focus_loss(&session.term) else {
            return false;
        };
        self.write_release(target, session, bytes)
    }

    fn write_release(&self, target: T, session: &mut Session, bytes: Vec<u8>) -> bool {
        if !self.draining.get() && self.pending.borrow().is_empty() {
            return session.write_mouse_release(&bytes);
        }
        if self.push(ClipboardInput::Release(target, bytes)) {
            return false;
        }
        session.input_notice = Some("Terminal mouse release queue is full".into());
        true
    }

    fn queue_focus_report(&self, target: T, run: impl FnOnce() + 'static) -> bool {
        let mut pending = self.pending.borrow_mut();
        if pending
            .iter()
            .filter(|(input, _)| matches!(input, ClipboardInput::FocusReport(..)))
            .count()
            >= MAX_FOCUS_REPORTS
        {
            return false;
        }
        // Never run synchronously. A native focus change can be observed
        // while a pane callback still holds its Session borrow.
        pending.push_back((ClipboardInput::FocusReport(target, Box::new(run)), 0));
        true
    }

    fn push(&self, input: ClipboardInput<T>) -> bool {
        self.push_stamped(input, 0)
    }

    fn push_stamped(&self, input: ClipboardInput<T>, keyboard_epoch: u64) -> bool {
        let mut pending = self.pending.borrow_mut();
        let limit = match input {
            ClipboardInput::Release(..) | ClipboardInput::Viewport { release: true, .. } => {
                MAX_INPUT_WITH_RELEASES
            }
            _ => MAX_INPUT_CHUNKS,
        };
        if pending.len() >= limit
            && pending
                .iter()
                .filter(|(input, _)| !matches!(input, ClipboardInput::FocusReport(..)))
                .count()
                >= limit
        {
            return false;
        }
        pending.push_back((input, keyboard_epoch));
        true
    }

    // Preserve the grid used by input callbacks until every queued action has
    // replayed. A native clipboard provider can reenter and queue more input.
    fn drain(&self, mut handle: impl FnMut(ClipboardInput<T>)) -> bool {
        self.drain_stamped(|input, _| handle(input))
    }

    fn drain_stamped(&self, mut handle: impl FnMut(ClipboardInput<T>, u64)) -> bool {
        self.draining.set(true);
        let count = self.pending.borrow().len();
        for _ in 0..count {
            let input = self.pending.borrow_mut().pop_front();
            let Some((input, keyboard_epoch)) = input else {
                break;
            };
            handle(input, keyboard_epoch);
        }
        self.draining.set(false);
        let complete = self.pending.borrow().is_empty();
        if !complete {
            app::awake();
        }
        complete
    }

    fn read_owned_clipboard<R>(
        &self,
        target: T,
        owns_paste: impl Fn() -> bool,
        read: impl FnOnce() -> R,
    ) -> Option<R> {
        if !owns_paste() {
            return None;
        }
        let snapshot = self.read_clipboard(target, read);
        if !owns_paste() {
            return None;
        }
        snapshot
    }

    fn read_clipboard<R>(&self, target: T, read: impl FnOnce() -> R) -> Option<R> {
        self.reading.set(Some(target));
        let snapshot = read();
        self.reading.take().map(|_| snapshot)
    }
}

fn native_window_is_key(window: &Window) -> bool {
    if !window.visible() {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        let handle = window.raw_handle().cast::<objc2_app_kit::NSWindow>();
        // A shown FLTK window's native handle is its NSWindow. Sample it on
        // the UI thread, without retaining a raw reference across provider calls.
        unsafe { handle.as_ref() }.is_some_and(|window| window.isKeyWindow())
    }
    #[cfg(not(target_os = "macos"))]
    true
}

fn submission_key(bytes: &[u8]) -> bool {
    bytes.iter().any(|&byte| matches!(byte, b'\r' | b'\n')) || bytes == b"\x1bOM"
}

fn is_write_limit(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::InvalidInput
    )
}

fn clipboard_paste_shortcut(key: Key, state: Shortcut) -> bool {
    paste_shortcut_for(cfg!(target_os = "macos"), key, state)
}

/// Command+V on macOS; Shift+Insert elsewhere, and on Linux Ctrl+Shift+V as
/// well, as in most Linux terminals (SPEC-0002 CTRL_SHIFT_V_PASTES_ON_LINUX).
/// Windows keeps Ctrl+Shift+V for Split vertical. Plain Ctrl+V still reaches
/// the terminal program as a control character.
fn paste_shortcut_for(macos: bool, key: Key, state: Shortcut) -> bool {
    let modifiers = Shortcut::Meta | Shortcut::Ctrl | Shortcut::Alt | Shortcut::Shift;
    let held = state & modifiers;
    if macos {
        (key == Key::from_char('v') || key == Key::from_char('V')) && held == Shortcut::Meta
    } else {
        (key == Key::Insert && held == Shortcut::Shift)
            || (cfg!(target_os = "linux") && linux_paste_chord(key, held))
    }
}

/// Ctrl+Shift+V, the paste chord Linux shares with the shortcut table: a
/// shortcut the user binds to it takes it, because the pane routes a registered
/// chord before it checks for paste (§7.3 SAVED_OVERRIDE_HOLDS_CTRL_SHIFT_V), so
/// the shortcut rules do not refuse it as a clipboard chord.
fn linux_paste_chord(key: Key, state: Shortcut) -> bool {
    let modifiers = Shortcut::Meta | Shortcut::Ctrl | Shortcut::Alt | Shortcut::Shift;
    (key == Key::from_char('v') || key == Key::from_char('V'))
        && state & modifiers == Shortcut::Ctrl | Shortcut::Shift
}

fn clipboard_copy_shortcut(key: Key, state: Shortcut) -> bool {
    let modifiers = Shortcut::Meta | Shortcut::Ctrl | Shortcut::Alt | Shortcut::Shift;
    let copy = if cfg!(target_os = "macos") {
        Shortcut::Meta
    } else {
        Shortcut::Ctrl | Shortcut::Shift
    };
    (key == Key::from_char('c') || key == Key::from_char('C')) && state & modifiers == copy
}

#[cfg(test)]
mod clipboard_paste_tests {
    use super::*;

    #[test]
    fn copy_shortcut_preserves_terminal_interrupt() {
        let key = Key::from_char('c');
        assert!(!clipboard_copy_shortcut(key, Shortcut::Ctrl));
        if cfg!(target_os = "macos") {
            assert!(clipboard_copy_shortcut(key, Shortcut::Meta));
            assert!(!clipboard_copy_shortcut(
                key,
                Shortcut::Meta | Shortcut::Shift
            ));
        } else {
            assert!(clipboard_copy_shortcut(
                key,
                Shortcut::Ctrl | Shortcut::Shift
            ));
            assert!(!clipboard_copy_shortcut(key, Shortcut::Meta));
        }
    }

    #[test]
    fn paste_shortcut_preserves_terminal_control_v() {
        let key = Key::from_char('v');
        assert_eq!(
            clipboard_paste_shortcut(key, Shortcut::Meta),
            cfg!(target_os = "macos")
        );
        assert!(!clipboard_paste_shortcut(key, Shortcut::Ctrl));
        assert!(!clipboard_paste_shortcut(
            key,
            Shortcut::Meta | Shortcut::Shift
        ));
        assert!(!clipboard_paste_shortcut(
            Key::from_char('b'),
            Shortcut::Meta
        ));
    }

    #[test]
    fn focus_changes_discard_stale_pastes_but_keep_accepted_bytes() {
        let paste = ClipboardPaste::default();
        assert!(paste.request(1));
        assert!(paste.push(ClipboardInput::Key(1, b"k".to_vec())));
        assert!(paste.push(ClipboardInput::Key(1, b"\r".to_vec())));
        paste.cancel(2);
        assert!(matches!(
            paste.pending.borrow().front(),
            Some((ClipboardInput::Paste(1, _), _))
        ));
        paste.cancel(1);
        assert!(paste.request(2));
        paste.cancel_pastes();
        let mut seen = Vec::new();
        paste.drain(|input| seen.push(input));
        assert!(matches!(seen.as_slice(), [ClipboardInput::Key(1, bytes)] if bytes == b"k"));
    }

    #[test]
    fn multiline_prompt_discards_later_pane_bytes_and_preserves_independent_fifo() {
        let paste = ClipboardPaste::default();
        for input in [
            ClipboardInput::Key(1, b"before".to_vec()),
            ClipboardInput::Paste(1, 0),
            ClipboardInput::Key(2, b"other-1".to_vec()),
            ClipboardInput::Key(1, b"after".to_vec()),
            ClipboardInput::GuardedSubmission(1, 0, b"\r".to_vec()),
            ClipboardInput::Paste(1, 0),
            ClipboardInput::Key(1, b"\r".to_vec()),
            ClipboardInput::Key(2, b"other-2".to_vec()),
        ] {
            assert!(paste.push(input));
        }
        let mut applied = Vec::new();
        assert!(paste.drain(|input| match input {
            ClipboardInput::Paste(1, 0) => paste.hold_multiline_paste(1),
            ClipboardInput::Key(id, bytes) => applied.push((id, bytes)),
            _ => panic!("dependent submission must be removed"),
        }));
        assert_eq!(
            applied,
            [
                (1, b"before".to_vec()),
                (2, b"other-1".to_vec()),
                (2, b"other-2".to_vec())
            ]
        );
    }

    #[test]
    fn focus_reports_share_order_but_do_not_take_mouse_release_capacity() {
        let paste = ClipboardPaste::default();
        for _ in 0..MAX_INPUT_CHUNKS {
            assert!(paste.push(ClipboardInput::Key(1, b"x".to_vec())));
        }
        for _ in 0..MAX_FOCUS_REPORTS {
            assert!(paste.queue_focus_report(1, || {}));
        }
        assert!(!paste.queue_focus_report(1, || {}));
        for _ in MAX_INPUT_CHUNKS..MAX_INPUT_WITH_RELEASES {
            assert!(paste.push(ClipboardInput::Release(2, b"release".to_vec())));
        }
        let mut count = 0;
        assert!(paste.drain(|input| {
            match count {
                0..MAX_INPUT_CHUNKS => assert!(matches!(input, ClipboardInput::Key(1, _))),
                index if index < MAX_INPUT_CHUNKS + MAX_FOCUS_REPORTS => {
                    assert!(matches!(input, ClipboardInput::FocusReport(1, _)));
                }
                _ => assert!(matches!(input, ClipboardInput::Release(2, _))),
            }
            count += 1;
        }));
        assert_eq!(count, MAX_INPUT_WITH_RELEASES + MAX_FOCUS_REPORTS);
    }

    #[test]
    fn clipboard_provider_requires_window_ownership_before_and_after_read() {
        let paste = ClipboardPaste::default();
        let active = Cell::new(false);
        assert_eq!(
            paste.read_owned_clipboard(
                1,
                || active.get(),
                || -> &str { panic!("inactive window must not read the clipboard") }
            ),
            None,
        );
        active.set(true);
        assert_eq!(
            paste.read_owned_clipboard(
                1,
                || active.get(),
                || {
                    active.set(false);
                    "discard clipboard text after deactivation"
                }
            ),
            None,
        );
        active.set(true);
        assert_eq!(
            paste.read_owned_clipboard(1, || active.get(), || "retained"),
            Some("retained"),
        );
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn queue_full_paste_blocks_only_its_pane_until_a_new_retry_succeeds() {
        fn console() -> Session {
            let mut command = portable_pty::CommandBuilder::new("/bin/sh");
            command.args([
                "-c",
                r#"IFS= read -r line; printf 'OBSERVED=[%s]\r\n' "$line""#,
            ]);
            Session::open_command(command).unwrap()
        }
        fn wait_for(session: &mut Session, text: &str) {
            let limit = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while !session.rows().join("").contains(text) {
                assert!(
                    std::time::Instant::now() < limit,
                    "expected disposable PTY line was not submitted"
                );
                session.receive();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }

        let mut first = console();
        let mut second = console();
        first.write(b"existing-").unwrap();
        second.write(b"other").unwrap();
        let paste = ClipboardPaste::default();
        assert!(paste.request_paste(1, &mut first));
        for _ in 1..MAX_INPUT_CHUNKS {
            assert!(paste.push(ClipboardInput::Scroll(2, Scroll::Delta(1))));
        }
        assert!(!paste.request_paste(1, &mut first));
        assert!(paste.drain(|input| match input {
            ClipboardInput::Paste(1, epoch) => {
                assert!(first.paste_clipboard(Ok(Some("older-".into())), epoch));
            }
            ClipboardInput::Scroll(2, Scroll::Delta(1)) => {}
            _ => panic!("unexpected input"),
        }));

        assert!(paste.write_key(1, &mut first, b"\r".to_vec()));
        assert!(first.paste_submission_blocked());
        assert_eq!(first.input_notice.as_deref(), Some(PASTE_RETRY_NOTICE));
        paste.write_key(2, &mut second, b"\r".to_vec());
        wait_for(&mut second, "OBSERVED=[other]");

        assert!(paste.request_paste(1, &mut first));
        assert!(!paste.write_key(1, &mut first, b"\r".to_vec()));
        assert!(paste.drain(|input| match input {
            ClipboardInput::Paste(1, epoch) => {
                assert!(first.paste_clipboard(Ok(Some("retry".into())), epoch));
            }
            ClipboardInput::GuardedSubmission(1, epoch, bytes) => {
                first.write_guarded_submission(epoch, &bytes);
            }
            _ => panic!("unexpected input"),
        }));
        assert!(!first.paste_submission_blocked());
        wait_for(&mut first, "OBSERVED=[existing-older-retry]");
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn ctrl_c_recovers_submission_in_fifo_after_a_rejected_paste() {
        let mut command = portable_pty::CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            r#"stty raw -echo && printf 'READY\r\n' &&
                received=$(dd bs=1 count=7 2>/dev/null | od -An -v -tx1 | tr -d '[:space:]') &&
                printf '
INPUT=%s
' "$received""#,
        ]);
        let mut session = Session::open_command(command).unwrap();
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let wait_for = |session: &mut Session, text: &str| {
            while !session.rows().join("").contains(text) {
                assert!(
                    std::time::Instant::now() < limit,
                    "disposable PTY did not acknowledge input"
                );
                session.receive();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        wait_for(&mut session, "READY");

        let paste = ClipboardPaste::default();
        for _ in 0..MAX_INPUT_CHUNKS {
            assert!(paste.push(ClipboardInput::Scroll(2, Scroll::Delta(1))));
        }
        assert!(!paste.request_paste(1, &mut session));
        paste.drain(|input| assert!(matches!(input, ClipboardInput::Scroll(2, Scroll::Delta(1)))));
        assert!(paste.write_key(1, &mut session, b"\r".to_vec()));

        assert!(paste.request_paste(1, &mut session));
        assert!(!paste.write_key(1, &mut session, b"\x03".to_vec()));
        assert!(!paste.write_key(1, &mut session, b"fresh".to_vec()));
        assert!(!paste.write_key(1, &mut session, b"\r".to_vec()));
        paste.drain(|input| match input {
            ClipboardInput::Paste(1, _) => paste.discard_paste_submissions(1),
            ClipboardInput::PasteRecovery(1, epoch) => {
                assert!(session.recover_paste(epoch));
            }
            ClipboardInput::Key(1, bytes) => {
                session.write(&bytes).unwrap();
            }
            ClipboardInput::GuardedSubmission(1, epoch, bytes) => {
                session.write_guarded_submission(epoch, &bytes);
            }
            _ => panic!("unexpected input"),
        });
        assert!(!session.paste_submission_blocked());
        wait_for(&mut session, "INPUT=0366726573680d");
    }

    #[test]
    fn rejected_paste_drops_its_submissions_without_consuming_the_next_paste() {
        let paste = ClipboardPaste::default();
        assert!(paste.request(1));
        assert!(paste.push(ClipboardInput::Key(1, b"\x1bOM".to_vec())));
        assert!(paste.push(ClipboardInput::Key(2, b"\r".to_vec())));
        assert!(paste.push(ClipboardInput::Key(1, b"\n".to_vec())));
        assert!(paste.request(1));
        assert!(paste.push(ClipboardInput::Key(1, b"\r".to_vec())));

        let mut submitted = Vec::new();
        let mut paste_count = 0;
        paste.drain(|input| match input {
            ClipboardInput::Paste(1, _) => {
                if paste_count == 0 {
                    paste.discard_paste_submissions(1);
                }
                paste_count += 1;
            }
            ClipboardInput::Key(target, bytes) if submission_key(&bytes) => submitted.push(target),
            _ => panic!("unexpected input"),
        });
        assert_eq!(paste_count, 2);
        assert_eq!(submitted, [2, 1]);
    }

    #[test]
    fn a_later_copy_does_not_change_an_earlier_paste() {
        let paste = ClipboardPaste::default();
        let clipboard = RefCell::new(String::from("before"));
        assert!(paste.request(1));
        assert!(paste.push(ClipboardInput::Copy(1, Ok(Some("after".into())))));
        assert!(paste.push(ClipboardInput::Key(1, b"\r".to_vec())));
        assert!(paste.request(1));

        let mut sent = Vec::new();
        paste.drain(|input| match input {
            ClipboardInput::Paste(1, _) => {
                let text = paste
                    .read_clipboard(1, || clipboard.borrow().clone())
                    .unwrap();
                sent.extend_from_slice(text.as_bytes());
            }
            ClipboardInput::Copy(1, Ok(Some(text))) => *clipboard.borrow_mut() = text,
            ClipboardInput::Key(1, bytes) => sent.extend(bytes),
            _ => panic!("unexpected input"),
        });
        assert_eq!(sent, b"before\rafter");
    }

    #[test]
    fn deferral_preserves_queue_limit() {
        let paste = ClipboardPaste::default();
        for _ in 0..MAX_INPUT_CHUNKS {
            assert!(paste.request(1));
        }
        assert!(!paste.request(1));
    }

    #[test]
    fn deferred_releases_keep_fifo_and_original_panes_at_capacity() {
        let paste = ClipboardPaste::default();
        for _ in 0..MAX_INPUT_CHUNKS {
            assert!(paste.request(1));
        }

        for pane in 0..MAX_INPUT_CHUNKS {
            assert!(paste.push(ClipboardInput::Release(pane, vec![pane as u8])));
        }
        assert!(!paste.request(1));
        assert!(!paste.push(ClipboardInput::Release(0, vec![0])));

        let mut count = 0;
        paste.drain(|input| {
            match input {
                ClipboardInput::Paste(1, _) => assert!(count < MAX_INPUT_CHUNKS),
                ClipboardInput::Release(pane, bytes) => {
                    assert_eq!(pane, count - MAX_INPUT_CHUNKS);
                    assert_eq!(bytes, [pane as u8]);
                }
                _ => panic!("unexpected input"),
            }
            count += 1;
        });
        assert_eq!(count, MAX_INPUT_WITH_RELEASES);
    }

    #[test]
    fn focus_loss_during_read_discards_the_paste() {
        let paste = ClipboardPaste::default();
        assert_eq!(
            paste.read_clipboard(1, || {
                paste.cancel(1);
                "stale text"
            }),
            None
        );
    }
}

#[derive(Default)]
struct SyncWakeup {
    deadline: Option<Instant>,
}

fn wake_sync_timeout() {
    app::awake();
}

impl SyncWakeup {
    fn schedule(&mut self, deadline: Option<Instant>) {
        if self.deadline == deadline && (deadline.is_none() || app::has_timeout2(wake_sync_timeout))
        {
            return;
        }
        if self.deadline.is_some() {
            app::remove_timeout2(wake_sync_timeout);
        }
        if let Some(deadline) = deadline {
            app::add_timeout2(
                deadline
                    .saturating_duration_since(Instant::now())
                    .as_secs_f64(),
                wake_sync_timeout,
            );
        }
        self.deadline = deadline;
    }
}

impl Drop for SyncWakeup {
    fn drop(&mut self) {
        self.schedule(None);
    }
}

fn terminal_key(key: Key) -> terminal_input::Key {
    use terminal_input::Key as T;
    match key {
        Key::Enter => T::Enter,
        Key::KPEnter => T::Keypad('\r'),
        Key::BackSpace => T::Backspace,
        Key::Tab => T::Tab,
        Key::Escape => T::Escape,
        Key::Up => T::Up,
        Key::Down => T::Down,
        Key::Right => T::Right,
        Key::Left => T::Left,
        Key::Home => T::Home,
        Key::End => T::End,
        Key::Insert => T::Insert,
        Key::Delete => T::Delete,
        Key::PageUp => T::PageUp,
        Key::PageDown => T::PageDown,
        _ if key >= Key::F1 && key <= Key::F12 => {
            T::Function((key.bits() - Key::F1.bits() + 1) as u8)
        }
        Key::KP => T::Keypad(' '),
        // FLTK uses the X11 numeric keypad keysyms for keys identified as
        // keypad input. Unidentified keypad events retain the composed text.
        _ if matches!(key.bits(), 0xff89 | 0xffaa..=0xffb9 | 0xffbd) => {
            T::Keypad((key.bits() - Key::KP.bits()) as u8 as char)
        }
        _ if key >= Key::KP && key <= Key::KPLast => T::Text,
        _ if (32..=126).contains(&key.bits()) => T::Character(key.bits() as u8 as char),
        // Modifier key-down events may carry stale text.
        Key::ShiftL
        | Key::ShiftR
        | Key::ControlL
        | Key::ControlR
        | Key::MetaL
        | Key::MetaR
        | Key::AltL
        | Key::AltR
        | Key::CapsLock => T::Unknown,
        Key::None | Key::IsoKey | Key::Yen | Key::JISUnderscore => T::Text,
        _ if cfg!(target_os = "macos") => T::Unknown,
        _ => T::Text,
    }
}

fn encode_terminal_key(
    key: Key,
    state: Shortcut,
    text: &str,
    mode: alacritty_terminal::term::TermMode,
) -> Option<Vec<u8>> {
    let modifiers = terminal_input::Modifiers {
        shift: state.contains(Shortcut::Shift),
        alt: state.contains(Shortcut::Alt),
        control: state.contains(Shortcut::Ctrl),
        meta: state.contains(Shortcut::Meta),
    };
    let key = terminal_key(key);
    // macOS flagsChanged can map virtual keycode zero to uppercase A; real
    // ASCII keydown is normalized to lowercase. Other empty control events
    // may legitimately encode NUL.
    if cfg!(target_os = "macos")
        && modifiers.control
        && text.is_empty()
        && matches!(key, terminal_input::Key::Character('A'))
    {
        return None;
    }
    terminal_input::encode(key, modifiers, text, mode)
}

#[cfg(test)]
mod key_mapping_tests {
    use super::*;
    use alacritty_terminal::term::TermMode;

    #[test]
    fn modifier_and_unknown_special_events_cannot_forward_stale_text() {
        assert_eq!(terminal_key(Key::ControlL), terminal_input::Key::Unknown);
        assert_eq!(terminal_key(Key::ShiftL), terminal_input::Key::Unknown);
        assert_eq!(terminal_key(Key::F1), terminal_input::Key::Function(1));
        assert_eq!(terminal_key(Key::Up), terminal_input::Key::Up);
        assert!(terminal_input::encode(
            terminal_key(Key::ControlL),
            Default::default(),
            "x",
            TermMode::empty()
        )
        .is_none());
        #[cfg(target_os = "macos")]
        assert!(
            encode_terminal_key(Key::from_char('A'), Shortcut::Ctrl, "", TermMode::empty())
                .is_none()
        );
        assert_eq!(
            encode_terminal_key(
                Key::from_char('c'),
                Shortcut::Ctrl,
                "\u{3}",
                TermMode::empty()
            ),
            Some(vec![3])
        );
        assert_eq!(
            encode_terminal_key(Key::from_char('a'), Shortcut::Ctrl, "", TermMode::empty()),
            Some(vec![1])
        );
        assert_eq!(
            encode_terminal_key(Key::from_char(' '), Shortcut::Ctrl, "", TermMode::empty()),
            Some(vec![0])
        );
        assert_eq!(
            encode_terminal_key(Key::from_char('2'), Shortcut::Ctrl, "", TermMode::empty()),
            Some(vec![0])
        );
        assert_eq!(
            encode_terminal_key(Key::IsoKey, Shortcut::None, "\\", TermMode::empty()),
            Some(vec![b'\\'])
        );
        assert_eq!(
            encode_terminal_key(
                Key::from_i32(Key::KP.bits() + 6),
                Shortcut::None,
                "6",
                TermMode::empty()
            ),
            Some(vec![b'6'])
        );
    }

    #[test]
    fn fltk_keypad_identity_survives_the_adapter() {
        assert_eq!(
            terminal_key(Key::KPEnter),
            terminal_input::Key::Keypad('\r')
        );
        let keypad_nine = Key::from_i32(Key::KP.bits() + i32::from(b'9'));
        assert_eq!(terminal_key(keypad_nine), terminal_input::Key::Keypad('9'));
        assert_eq!(
            encode_terminal_key(keypad_nine, Shortcut::None, "9", TermMode::APP_KEYPAD),
            Some(b"\x1bOy".to_vec())
        );
        assert_eq!(
            encode_terminal_key(
                Key::from_char('9'),
                Shortcut::None,
                "9",
                TermMode::APP_KEYPAD
            ),
            Some(b"9".to_vec())
        );
    }
}

#[derive(Default)]
struct Replies {
    events: VecDeque<TerminalEvent>,
    overflow: bool,
    bell: bool,
    /// The newest program copy (SPEC-0002 §6.6), in its own newest-wins slot
    /// outside `events`, so a flood never closes the pane's input (A7).
    clipboard_store: Option<program_copy::Store>,
    /// Whether a store dispatched now is `seen`. The session decides it
    /// (`Session::dispatch_seen`) before each parse of its output and clears it
    /// after, so a dispatch outside a receive is unseen (§6.6 `seen`).
    dispatch_seen: bool,
}
#[derive(Clone, Default)]
struct EventSink(Arc<Mutex<Replies>>);
impl EventListener for EventSink {
    fn send_event(&self, event: TerminalEvent) {
        if matches!(event, TerminalEvent::Bell) {
            // Bells are a coalesced pane signal, never terminal reply bytes.
            self.0.lock().unwrap().bell = true;
            return;
        }
        // Only a non-empty CLIPBOARD copy is kept; a Selection store, a clear
        // and every ClipboardLoad (a query) are dropped below whatever the
        // engine's OSC 52 setting (A9).
        if let TerminalEvent::ClipboardStore(ClipboardType::Clipboard, text) = &event {
            if !text.is_empty() {
                let mut replies = self.0.lock().unwrap();
                let seen = replies.dispatch_seen;
                replies.clipboard_store = Some(program_copy::Store { text: text.clone(), seen });
            }
            return;
        }
        if !matches!(
            event,
            TerminalEvent::PtyWrite(_)
                | TerminalEvent::TextAreaSizeRequest(_)
                | TerminalEvent::ColorRequest(..)
        ) {
            return;
        }
        let mut replies = self.0.lock().unwrap();
        if replies.events.len() >= MAX_REPLY_EVENTS
            || matches!(&event, TerminalEvent::PtyWrite(text) if text.len() > MAX_INPUT_BYTES)
        {
            replies.overflow = true;
        } else {
            replies.events.push_back(event);
        }
    }
}
impl EventSink {
    fn take_bell(&self) -> bool {
        std::mem::take(&mut self.0.lock().unwrap().bell)
    }

    fn set_dispatch_seen(&self, seen: bool) {
        self.0.lock().unwrap().dispatch_seen = seen;
    }

    fn resolve_color_query(
        &self,
        term: &Term<Self>,
        palette: &terminal_palette::TerminalPalette,
    ) {
        let mut replies = self.0.lock().unwrap();
        // Alacritty sends the callback synchronously from the current OSC.
        // Leave the resolved reply in place relative to other queued events.
        let Some(TerminalEvent::ColorRequest(index, format)) = replies.events.back() else {
            return;
        };
        let response = render::queried_color(*index, term.colors(), palette).map(|rgb| format(rgb));
        replies.events.pop_back();
        if let Some(response) = response {
            if response.len() <= MAX_INPUT_BYTES {
                replies.events.push_back(TerminalEvent::PtyWrite(response));
            } else {
                replies.overflow = true;
            }
        }
    }
}

/// Windows has no descriptor polling: PTY reads and writes block on their own
/// threads and end when the pseudoconsole closes, so a wake endpoint carries no
/// descriptor. It keeps the Unix shape of `InputStop` and `reader_shutdown`.
#[cfg(windows)]
struct UnixStream;

#[cfg(windows)]
impl UnixStream {
    fn pair() -> io::Result<(Self, Self)> {
        Ok((Self, Self))
    }
}

/// How a session asks its child to stop; each platform maps it natively.
#[derive(Clone, Copy)]
enum StopSignal {
    Hangup,
    Kill,
}

struct InputStop {
    endpoint: Mutex<Option<UnixStream>>,
}

impl InputStop {
    fn pair() -> io::Result<(Arc<Self>, UnixStream)> {
        let (endpoint, worker) = UnixStream::pair()?;
        Ok((
            Arc::new(Self {
                endpoint: Mutex::new(Some(endpoint)),
            }),
            worker,
        ))
    }

    fn cancel(&self) {
        // Closing the peer permanently wakes the writer poll.
        self.endpoint.lock().unwrap().take();
    }

    fn is_stopped(&self) -> bool {
        self.endpoint.lock().unwrap().is_none()
    }
}

type ChildExit = Result<ExitStatus, String>;

fn require_child_cleanup<T>(
    outcome: io::Result<T>,
    admission: Option<&terminal_admission::Lease>,
) -> io::Result<T> {
    if outcome.is_err() {
        if let Some(admission) = admission {
            admission.quarantine();
        }
    }
    outcome
}

fn stop_unobserved_startup_child(child: &mut dyn Child) -> io::Result<()> {
    // On Windows portable-pty reports the opposite of TerminateProcess's result.
    #[cfg(windows)]
    {
        let _ = child.kill();
        return child.wait().map(|_| ());
    }
    #[cfg(not(windows))]
    match child.kill() {
        Ok(()) => child.wait().map(|_| ()),
        Err(error) => match child.try_wait() {
            Ok(Some(_)) => Ok(()),
            _ => Err(error),
        },
    }
}

/// A thread has woken the UI thread and the loop has not yet started the pass
/// that answers it. Further wakes until then are dropped: each `app::awake` is
/// a write to FLTK's pipe and buys one pass of the loop, and a reader that
/// reads several chunks while the UI is busy used to queue one pass per
/// chunk. The flag is cleared when the wait returns (`wait_ui`), so output
/// that arrives during a pass wakes the next one.
static UI_SIGNALLED: AtomicBool = AtomicBool::new(false);

/// The UI thread is blocked while the window's last frame is with the
/// compositor (Wayland): the frame callback will wake it, and that pass takes
/// the output of every pane (`wait_ui`). A reader whose program keeps writing
/// leaves its output queued for that pass instead of waking the UI for each
/// chunk (see `FRAME_OUTPUT_HOLD`).
static UI_FRAME_WAIT: AtomicBool = AtomicBool::new(false);

fn wake_ui() {
    if !UI_SIGNALLED.swap(true, Ordering::AcqRel) {
        app::awake();
    }
}

fn wake_terminal_output(ready: &AtomicBool) {
    ready.store(true, Ordering::Release);
    wake_ui();
}

/// Only coalesce a streaming reader into the last half of an ordinary
/// frame. Longer power-saving delays are for painting alone.
fn imminent_redraw(deadline: Option<Instant>, now: Instant) -> bool {
    deadline.is_some_and(|due| due.saturating_duration_since(now) <= redraw_gate::DEFAULT_INTERVAL / 2)
}

#[test]
fn burst_wakes_coalesce_only_with_an_imminent_deadline() {
    let now = Instant::now();
    assert!(!imminent_redraw(None, now));
    assert!(imminent_redraw(Some(now), now));
    assert!(imminent_redraw(Some(now + Duration::from_millis(8)), now));
    assert!(!imminent_redraw(Some(now + Duration::from_millis(9)), now));
}

/// The wait of one pass of the UI loop. `frame_wait`: the window's last frame
/// will still be with the compositor when the wait blocks, so its frame
/// callback is sure to end the wait. Returns whether a window is still shown
/// (as `App::wait`) and whether the wait was a frame wait, in which case the
/// pass takes the output of every pane that has some.
///
/// A wake sent during the previous pass may have been taken by a nested event
/// loop (a popup menu run from the pass); the pass then only polls, so the
/// output that sent it is not left waiting for the next event.
/// A held redraw bounds this wait only. A timeout is a normal pass, not
/// window closure. No pending work means an indefinite, event-driven wait.
pub(crate) fn wait_ui(
    app: &app::App,
    frame_wait: bool,
    redraw_due: Option<Instant>,
) -> (bool, bool) {
    // A scheduled trailing paint can service a burst just like a compositor
    // frame. Keep the same immediate wake for quiet and backpressured panes.
    let frame_wait = frame_wait || imminent_redraw(redraw_due, Instant::now());
    UI_FRAME_WAIT.store(frame_wait, Ordering::SeqCst);
    let shown = if UI_SIGNALLED.load(Ordering::Acquire) {
        let _ = app::wait_for(0.0);
        app::first_window().is_some()
    } else if let Some(deadline) = redraw_due {
        let _ = app::wait_for(deadline.saturating_duration_since(Instant::now()).as_secs_f64());
        app::first_window().is_some()
    } else {
        app.wait()
    };
    let frame_pass = UI_FRAME_WAIT.swap(false, Ordering::SeqCst);
    UI_SIGNALLED.store(false, Ordering::Release);
    (shown, frame_pass)
}

/// Whether `window`'s frame will be with the compositor once the coming wait
/// has flushed it: a frame already pending, or (Wayland) damage that the
/// flush will commit and ask a frame callback for.
pub(crate) fn frame_pending_after_flush(window: &impl WindowExt) -> bool {
    #[cfg(target_os = "linux")]
    {
        extern "C" {
            fn Fl_using_wayland() -> std::os::raw::c_int;
        }
        redraw_gate::frame_pending(window)
            || (window.shown() && window.damage() && unsafe { Fl_using_wayland() } != 0)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = window;
        false
    }
}

struct ChildObserver {
    #[cfg(unix)]
    pid: Arc<Mutex<Option<rustix::process::Pid>>>,
    #[cfg(windows)]
    pid: Arc<Mutex<Option<u32>>>,
    #[cfg(windows)]
    killer: Mutex<Box<dyn portable_pty::ChildKiller + Send + Sync>>,
    /// Kill-on-close job holding the shell and what it starts; dropping the
    /// observer closes it. None only if the job could not be set up.
    #[cfg(windows)]
    job: Option<winsys::Job>,
    exit: Receiver<ChildExit>,
}

#[cfg(unix)]
fn check_child_reaping_policy(handler: libc::sighandler_t, flags: libc::c_int) -> io::Result<()> {
    if handler != libc::SIG_DFL || flags & libc::SA_NOCLDWAIT != 0 {
        return Err(io::Error::other(
            "Terminal sessions require the default SIGCHLD child reaping policy",
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn check_child_reaping() -> io::Result<()> {
    let mut action = std::mem::MaybeUninit::<libc::sigaction>::uninit();
    // A null input queries the disposition without changing it.
    if unsafe { libc::sigaction(libc::SIGCHLD, std::ptr::null(), action.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // A successful sigaction call initializes the output structure.
    let action = unsafe { action.assume_init() };
    check_child_reaping_policy(action.sa_sigaction, action.sa_flags)
}

#[cfg(unix)]
fn signal_owned_child(
    pid: rustix::process::Pid,
    signal: rustix::process::Signal,
) -> io::Result<()> {
    use rustix::process::{waitid, WaitId, WaitIdOptions};
    check_child_reaping()?;
    // Under the observer lock, waitid verifies this is still our waitable
    // child. NOWAIT and the supported SIGCHLD policy retain its PID until reap.
    let wait = loop {
        match waitid(
            WaitId::Pid(pid),
            WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG,
        ) {
            Err(rustix::io::Errno::INTR) => continue,
            result => break result?,
        }
    };
    if wait.is_none() {
        match rustix::process::kill_process(pid, signal) {
            Ok(()) | Err(rustix::io::Errno::SRCH) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

#[cfg(unix)]
impl ChildObserver {
    fn start(
        input_stop: Arc<InputStop>,
        output_ready: Arc<AtomicBool>,
        admission: Option<terminal_admission::Lease>,
        spawn_child: impl FnOnce() -> Result<Box<dyn Child + Send + Sync>, Box<dyn std::error::Error>>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        use rustix::process::{waitid, Pid, WaitId, WaitIdOptions};
        check_child_reaping()?;

        let pid = Arc::new(Mutex::new(None));
        let observer_pid = pid.clone();
        let (sender, exit) = mpsc::sync_channel(1);
        let (ready, child) = mpsc::sync_channel::<(Box<dyn Child + Send + Sync>, Pid)>(1);
        let observer_admission = admission.clone();
        thread::Builder::new().spawn(move || {
            let Ok((mut child, child_pid)) = child.recv() else {
                return;
            };
            // Wait for this child without reaping it. Serialize reaping with
            // shutdown signals so they cannot target a reused PID.
            let observed = loop {
                match waitid(
                    WaitId::Pid(child_pid),
                    WaitIdOptions::EXITED | WaitIdOptions::NOWAIT,
                ) {
                    Err(rustix::io::Errno::INTR) => continue,
                    result => break result,
                }
            };
            input_stop.cancel();
            let mut active = observer_pid.lock().unwrap();
            let status = match observed {
                Ok(_) => require_child_cleanup(child.wait(), observer_admission.as_ref())
                    .map_err(|error| error.to_string()),
                Err(error) => {
                    // A failed observation leaves child ownership here. Stop
                    // the child before releasing its PID and report the failure.
                    let cleanup = child.try_wait().and_then(|status| match status {
                        Some(_) => Ok(()),
                        None => signal_owned_child(child_pid, rustix::process::Signal::KILL)
                            .and_then(|()| child.wait().map(|_| ())),
                    });
                    Err(
                        match require_child_cleanup(cleanup, observer_admission.as_ref()) {
                            Ok(()) => error.to_string(),
                            Err(cleanup) => format!("{error}; cleanup failed: {cleanup}"),
                        },
                    )
                }
            };
            *active = None;
            drop(active);
            drop(child);
            drop(input_stop);
            drop(observer_admission);
            let _ = sender.send(status);
            wake_terminal_output(&output_ready);
        })?;

        let mut child = spawn_child()?;
        let Some(child_pid) = child
            .process_id()
            .and_then(|pid| i32::try_from(pid).ok())
            .and_then(Pid::from_raw)
        else {
            require_child_cleanup(
                stop_unobserved_startup_child(&mut *child),
                admission.as_ref(),
            )?;
            return Err(io::Error::other("Unix PTY returned a child without a PID").into());
        };
        *pid.lock().unwrap() = Some(child_pid);
        if let Err(mpsc::SendError((mut child, _))) = ready.send((child, child_pid)) {
            require_child_cleanup(
                stop_unobserved_startup_child(&mut *child),
                admission.as_ref(),
            )?;
            return Err(io::Error::other("Child observer stopped during startup").into());
        }
        Ok(Self { pid, exit })
    }

    fn signal(&self, signal: StopSignal) -> io::Result<()> {
        let signal = match signal {
            StopSignal::Hangup => rustix::process::Signal::HUP,
            StopSignal::Kill => rustix::process::Signal::KILL,
        };
        // The observer takes this lock only once it owns exit handling. In
        // that case it can finish without a signal from this caller.
        let active = match self.pid.try_lock() {
            Ok(active) => active,
            Err(std::sync::TryLockError::WouldBlock) => return Ok(()),
            Err(std::sync::TryLockError::Poisoned(_)) => {
                return Err(io::Error::other("child observer PID lock is poisoned"));
            }
        };
        if let Some(pid) = *active {
            signal_owned_child(pid, signal)?;
        }
        Ok(())
    }
}

#[cfg(windows)]
impl ChildObserver {
    fn start(
        input_stop: Arc<InputStop>,
        output_ready: Arc<AtomicBool>,
        admission: Option<terminal_admission::Lease>,
        spawn_child: impl FnOnce() -> Result<Box<dyn Child + Send + Sync>, Box<dyn std::error::Error>>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // Windows children are owned through a process handle, so a PID cannot
        // be reused while it is held and no unreaped-wait dance is needed.
        let mut child = spawn_child()?;
        let process_id = child.process_id();
        let killer = Mutex::new(child.clone_killer());
        // The shell is already running, so a grandchild started in the first
        // instants before this assignment is not covered.
        let job = match (winsys::Job::kill_on_close(), child.as_raw_handle()) {
            (Ok(job), Some(handle)) => match job.assign(handle) {
                Ok(()) => Some(job),
                Err(error) => {
                    eprintln!("Terminal experiment: job assignment failed: {error}");
                    None
                }
            },
            (Err(error), _) => {
                eprintln!("Terminal experiment: job creation failed: {error}");
                None
            }
            (Ok(_), None) => None,
        };
        let pid = Arc::new(Mutex::new(process_id));
        let observer_pid = pid.clone();
        let (sender, exit) = mpsc::sync_channel(1);
        let observer_admission = admission.clone();
        let spawned = thread::Builder::new().spawn(move || {
            let waited = child.wait();
            input_stop.cancel();
            let mut active = observer_pid.lock().unwrap();
            let status = require_child_cleanup(waited, observer_admission.as_ref())
                .map_err(|error| error.to_string());
            *active = None;
            drop(active);
            drop(child);
            drop(input_stop);
            drop(observer_admission);
            let _ = sender.send(status);
            wake_terminal_output(&output_ready);
        });
        if let Err(error) = spawned {
            // The child moved into the failed closure and is dropped there;
            // kill it through the killer so nothing is left running.
            let _ = killer.lock().unwrap().kill();
            require_child_cleanup(Err::<(), _>(io::Error::other(error.to_string())), admission.as_ref())?;
            unreachable!("require_child_cleanup returns Err for an Err input");
        }
        Ok(Self { pid, killer, job, exit })
    }

    fn signal(&self, signal: StopSignal) -> io::Result<()> {
        // ConPTY has no hangup: closing the pseudoconsole is the request to
        // stop, which the caller does by dropping the master. Kill is direct.
        match signal {
            StopSignal::Hangup => Ok(()),
            // portable-pty 0.9.0's Windows killer returns Err when
            // TerminateProcess succeeds and Ok when it fails, so its result
            // carries no information. The caller confirms the exit through the
            // observer instead (a failed kill shows up as a missed deadline).
            StopSignal::Kill => {
                let _ = self.killer.lock().unwrap().kill();
                if let Some(job) = &self.job {
                    job.terminate();
                }
                Ok(())
            }
        }
    }
}

impl ChildObserver {
    fn close(
        self,
        exit_status: Option<ChildExit>,
        deadline: Instant,
        master: Option<Box<dyn MasterPty + Send>>,
    ) -> ChildExit {
        if let Some(status) = exit_status {
            return status;
        }
        if let Err(error) = self.signal(StopSignal::Hangup) {
            eprintln!("Terminal experiment cleanup: hangup failed: {error}");
        }
        let hangup_wait = deadline
            .saturating_duration_since(Instant::now())
            .min(Duration::from_millis(200));
        match self.exit.recv_timeout(hangup_wait) {
            Ok(status) => status,
            Err(mpsc::RecvTimeoutError::Disconnected) => Err("child observer stopped".into()),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                drop(master);
                self.signal(StopSignal::Kill)
                    .map_err(|error| format!("termination failed: {error}"))?;
                self.exit
                    .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .map_err(|error| match error {
                        mpsc::RecvTimeoutError::Disconnected => "child observer stopped".to_owned(),
                        mpsc::RecvTimeoutError::Timeout => {
                            "child reaping was not confirmed before the deadline".to_owned()
                        }
                    })?
            }
        }
    }
}

struct Session {
    /// The friendly name of the launched program (`Claude Code`, `Shell`, ...),
    /// shown in the pane header. Derived from the command at launch.
    harness: String,
    /// How a file dropped on this pane is quoted (see `terminal_drop`).
    drop_shell: terminal_drop::Shell,
    terminal_config: Config,
    terminal_revision: u64,
    cursor_blink: render::CursorBlink,
    /// What the pane grid showed when last painted, for repainting by row.
    grid_memo: std::cell::RefCell<grid_damage::GridMemo>,
    focus_negotiation: Arc<terminal_focus::Negotiation>,
    term: Term<EventSink>,
    parser: Processor,
    master: Option<Box<dyn MasterPty + Send>>,
    admission: Option<terminal_admission::Lease>,
    writer: Option<SyncSender<Vec<u8>>>,
    reader_shutdown: Option<UnixStream>,
    input_stop: Arc<InputStop>,
    reader_finished: Option<Receiver<()>>,
    writer_finished: Option<Receiver<()>>,
    cleanup: Option<SessionCleanup>,
    cleanup_state: Arc<AtomicU8>,
    retirement_output_incomplete: bool,
    user_stop_requested: bool,
    stop_output_deadline: Option<Instant>,
    exit_output_deadline: Option<Instant>,
    writer_errors: Receiver<io::Error>,
    reader_errors: Receiver<io::Error>,
    output_backpressured: Arc<AtomicBool>,
    output_ready: Arc<AtomicBool>,
    /// The pane is not on screen: the reader holds further wake-ups (see
    /// `HIDDEN_OUTPUT_WAKE`).
    output_hidden: Arc<AtomicBool>,
    /// The pane came back on screen and has neither had a receive, made while
    /// shown, that found its output queue empty, nor received more than could
    /// have been queued while it was hidden: what it receives until then
    /// was written while the user could not see it (§6.6 `seen`, `reveal`).
    revealing: AtomicBool,
    /// Output chunks received since that reveal began.
    reveal_chunks: usize,
    /// Bytes held by synchronized output were fed by a receive that was not
    /// `seen`; cleared once the buffer is empty (§6.6 `synchronized_output`).
    synchronized_output_unseen: bool,
    /// The parser is inside an OSC string that a parse dispatching as not
    /// `seen` left open; cleared after the first parse that ends outside any
    /// OSC string (§6.6 `osc_unseen`).
    osc_string_unseen: bool,
    reader_eof: Arc<AtomicBool>,
    pending_input: VecDeque<Vec<u8>>,
    input_notice: Option<String>,
    // Give only the next output after a key a chance to paint early.
    // The PTY does not distinguish an echo from ordinary output.
    key_sent: Option<Instant>,
    keyboard_backpressured: bool,
    keyboard_rejection_epoch: u64,
    keyboard_recovery_epoch: u64,
    paste_rejection_epoch: u64,
    paste_recovery_epoch: u64,
    replies: EventSink,
    failure: Option<String>,
    output_limit_failed: bool,
    connection_closed: bool,
    exit_status: Option<ChildExit>,
    child: Option<ChildObserver>,
    output: Option<Receiver<Vec<u8>>>,
    geometry: ResizeState,
}
/// The reader and writer halves of a PTY master as this platform wants them.
/// Unix duplicates the master descriptor itself: portable-pty's own writer
/// sends newline/EOF when dropped, which could submit partly typed input.
#[cfg(unix)]
fn pty_endpoints(master: &(dyn MasterPty + Send)) -> io::Result<(File, File)> {
    let raw_fd = master
        .as_raw_fd()
        .ok_or_else(|| io::Error::other("PTY has no Unix file descriptor"))?;
    // SAFETY: the master remains alive for both immediate duplications.
    let master_fd = unsafe { BorrowedFd::borrow_raw(raw_fd) };
    let reader = File::from(rustix::io::fcntl_dupfd_cloexec(master_fd, 0)?);
    let pty_writer = File::from(rustix::io::fcntl_dupfd_cloexec(master_fd, 0)?);
    let flags = rustix::fs::fcntl_getfl(&reader)?;
    rustix::fs::fcntl_setfl(&reader, flags | rustix::fs::OFlags::NONBLOCK)?;
    Ok((reader, pty_writer))
}

/// Windows ConPTY endpoints are blocking pipes; their threads end when the
/// pseudoconsole closes.
#[cfg(windows)]
fn pty_endpoints(
    master: &(dyn MasterPty + Send),
) -> io::Result<(Box<dyn Read + Send>, Box<dyn Write + Send>)> {
    let reader = master.try_clone_reader().map_err(io::Error::other)?;
    let writer = master.take_writer().map_err(io::Error::other)?;
    Ok((reader, writer))
}

/// Whether the PTY has output (Some(true)), the reader is told to stop
/// (Some(false)) or `timeout` passed first (None; never without a timeout).
#[cfg(unix)]
fn reader_is_ready(
    reader: &File,
    stop: &UnixStream,
    timeout: Option<Duration>,
) -> io::Result<Option<bool>> {
    wait_ready_within(reader, stop, rustix::event::PollFlags::IN, timeout)
}

#[cfg(windows)]
fn reader_is_ready(
    _reader: &(dyn Read + Send),
    _stop: &UnixStream,
    _timeout: Option<Duration>,
) -> io::Result<Option<bool>> {
    // The read itself blocks; closing the master ends it. No wake-up is ever
    // held here (see `HIDDEN_OUTPUT_WAKE`), so no timeout is asked for.
    Ok(Some(true))
}

/// The longest a pane that is not on screen (minimized, behind a zoomed pane)
/// keeps further output from waking the UI. The first output after a quiet
/// moment wakes it at once, so a reply the program waits for, a bell and the
/// dock's activity mark are not delayed; a stream is parsed in batches of
/// what arrived in this time, instead of one pass of the loop per read, and
/// none of it is painted. A full queue always wakes the UI, and a pane that
/// comes back on screen receives at once before it is painted, one bounded
/// receive (`OUTPUT_CHUNKS_PER_RECEIVE`) a turn until its queue reads empty.
#[cfg(unix)]
const HIDDEN_OUTPUT_WAKE: Duration = Duration::from_millis(250);

/// Output that follows earlier output by less than this, read while the UI
/// waits for the window's frame callback (`UI_FRAME_WAIT`), is left queued
/// for the pass that callback wakes instead of waking the UI on its own: that
/// pass would paint it anyway, since output repaints wait for the frame
/// (`redraw_gate`), and a pane that streams then costs one pass per frame
/// instead of one per read. The first output after a quiet moment wakes the
/// UI at once, as before, so an echo, a prompt or a reply the program waits
/// for is not held. If the frame pass has not come this long after the
/// output, the reader wakes the UI itself.
#[cfg(unix)]
const FRAME_OUTPUT_HOLD: Duration = Duration::from_millis(50);

/// Whether output read at `now` is left for the UI's frame pass (see
/// `FRAME_OUTPUT_HOLD`): only output that follows the last read closely, and
/// only while `frame_wait` (asked only then) says the UI waits for its frame.
#[cfg(unix)]
fn leaves_output_for_frame(
    last_read: Option<Instant>,
    now: Instant,
    frame_wait: impl FnOnce() -> bool,
) -> bool {
    last_read.is_some_and(|last| now.saturating_duration_since(last) < FRAME_OUTPUT_HOLD)
        && frame_wait()
}

#[cfg(unix)]
fn is_pty_hangup(error: &io::Error) -> bool {
    error.raw_os_error() == Some(rustix::io::Errno::IO.raw_os_error())
}

#[cfg(windows)]
fn is_pty_hangup(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::BrokenPipe | io::ErrorKind::UnexpectedEof
    )
}

/// Windows: write one queued input chunk, stopping if input was cancelled.
#[cfg(windows)]
fn write_pty_input(
    pty: &mut Box<dyn Write + Send>,
    _wake: &UnixStream,
    input_stop: &InputStop,
    bytes: &[u8],
) -> io::Result<bool> {
    if input_stop.is_stopped() {
        return Ok(false);
    }
    pty.write_all(bytes)?;
    pty.flush()?;
    Ok(true)
}

#[cfg(unix)]
fn wait_ready(
    file: &File,
    shutdown: &UnixStream,
    interest: rustix::event::PollFlags,
) -> io::Result<bool> {
    wait_ready_within(file, shutdown, interest, None).map(|ready| ready.unwrap_or(false))
}

/// `wait_ready` that gives up after `timeout` (None: waits as long as it takes).
#[cfg(unix)]
fn wait_ready_within(
    file: &File,
    shutdown: &UnixStream,
    interest: rustix::event::PollFlags,
    timeout: Option<Duration>,
) -> io::Result<Option<bool>> {
    use rustix::event::{poll, PollFd, PollFlags};
    let deadline = timeout.map(|timeout| Instant::now() + timeout);
    loop {
        let mut fds = [
            PollFd::new(file, interest),
            PollFd::new(shutdown, PollFlags::IN),
        ];
        let remaining = deadline.map(|deadline| {
            let left = deadline.saturating_duration_since(Instant::now());
            rustix::event::Timespec {
                tv_sec: left.as_secs() as _,
                tv_nsec: left.subsec_nanos() as _,
            }
        });
        match poll(&mut fds, remaining.as_ref()) {
            Ok(_) if !fds[1].revents().is_empty() => return Ok(Some(false)),
            Ok(_) if !fds[0].revents().is_empty() => return Ok(Some(true)),
            Ok(0) if deadline.is_some_and(|deadline| Instant::now() >= deadline) => {
                return Ok(None)
            }
            Ok(_) => continue,
            Err(rustix::io::Errno::INTR) => continue,
            Err(error) => return Err(error.into()),
        }
    }
}
#[cfg(unix)]
fn write_pty_input(
    pty: &mut File,
    wake: &UnixStream,
    input_stop: &InputStop,
    mut bytes: &[u8],
) -> io::Result<bool> {
    while !bytes.is_empty() {
        if !wait_ready(pty, wake, rustix::event::PollFlags::OUT)? {
            return Ok(false);
        }
        let result = {
            // Serialize cancellation with the nonblocking write. Readiness
            // can race cancellation, so check again before entering write().
            let endpoint = input_stop.endpoint.lock().unwrap();
            if endpoint.is_none() {
                return Ok(false);
            }
            pty.write(bytes)
        };
        match result {
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "PTY write returned zero",
                ))
            }
            Ok(written) => bytes = &bytes[written..],
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(true)
}

fn expire_synchronized_output(
    parser: &mut Processor,
    term: &mut Term<EventSink>,
    now: Instant,
    after_color_query: &mut dyn FnMut(&Term<EventSink>),
) -> Result<bool, OutputLimitExceeded> {
    if parser
        .sync_timeout()
        .sync_timeout()
        .is_some_and(|deadline| deadline <= now)
    {
        parser.stop_sync_guarded_with_color_queries(
            term,
            allow_terminal_character,
            after_color_query,
        )?;
        Ok(true)
    } else {
        Ok(false)
    }
}

#[cfg(test)]
mod synchronized_output_tests {
    use super::*;

    fn first_character(term: &Term<EventSink>) -> char {
        term.renderable_content().display_iter.next().unwrap().c
    }

    #[test]
    fn unfinished_update_is_released_at_the_deadline() {
        let replies = EventSink::default();
        let mut term = Term::new(Config::default(), &TermSize::new(8, 2), replies.clone());
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?2026hT\x1b[6n");
        let deadline = parser.sync_timeout().sync_timeout().unwrap();

        assert!(!expire_synchronized_output(
            &mut parser,
            &mut term,
            deadline - Duration::from_nanos(1),
            &mut |_| {},
        )
        .unwrap());
        assert_eq!(first_character(&term), ' ');
        assert!(replies.0.lock().unwrap().events.is_empty());

        assert!(expire_synchronized_output(&mut parser, &mut term, deadline, &mut |_| {}).unwrap());
        assert_eq!(first_character(&term), 'T');
        assert!(matches!(
            replies.0.lock().unwrap().events.front(),
            Some(TerminalEvent::PtyWrite(reply)) if reply == "\x1b[1;2R",
        ));
        assert!(
            !expire_synchronized_output(&mut parser, &mut term, deadline, &mut |_| {}).unwrap()
        );
    }

    #[test]
    fn completed_update_disarms_the_deadline() {
        let mut term = Term::new(
            Config::default(),
            &TermSize::new(8, 2),
            EventSink::default(),
        );
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?2026hT");
        let deadline = parser.sync_timeout().sync_timeout().unwrap();
        parser.advance(&mut term, b"\x1b[?2026l");

        assert_eq!(first_character(&term), 'T');
        assert!(parser.sync_timeout().sync_timeout().is_none());
        assert!(
            !expire_synchronized_output(&mut parser, &mut term, deadline, &mut |_| {}).unwrap()
        );
    }
}

#[cfg(test)]
mod terminal_hyperlink_tests {
    use super::*;
    use alacritty_terminal::index::{Column, Line};
    use alacritty_terminal::term::cell::Flags;
    use alacritty_terminal::vte::ansi::Rgb;

    const OSC8_FIXTURE: &[u8] =
        b"\x1b[1m\x1b]8;id=fixture;https://example.invalid/path\x1b\\ ADR-034 \x1b]8;;\x1b\\\x1b[0m";

    #[test]
    fn native_osc8_preserves_label_style_and_later_commands_without_storing_target() {
        for synchronized in [false, true] {
            let config = Config {
                osc52: alacritty_terminal::term::Osc52::Disabled,
                ..Config::default()
            };
            let replies = EventSink::default();
            let mut term = Term::new(config, &TermSize::new(40, 4), replies.clone());
            let mut parser = session_processor();
            if synchronized {
                parser
                    .advance_guarded(&mut term, b"\x1b[?2026h", allow_terminal_character)
                    .unwrap();
            }
            parser
                .advance_guarded(&mut term, OSC8_FIXTURE, allow_terminal_character)
                .unwrap();
            parser
                .advance_guarded(
                    &mut term,
                    b"\x1b]4;1;#123456\x07\x1b]52;c;YQ==\x07Z",
                    allow_terminal_character,
                )
                .unwrap();
            if synchronized {
                assert_eq!(term.grid()[Line(0)][Column(1)].c, ' ');
                parser
                    .advance_guarded(&mut term, b"\x1b[?2026l", allow_terminal_character)
                    .unwrap();
            }
            let cell = &term.grid()[Line(0)][Column(1)];
            assert_eq!(cell.c, 'A');
            assert!(cell.flags.contains(Flags::BOLD));
            assert!(cell.hyperlink().is_none());
            assert_eq!(
                crate::hit_test::link_candidate_at(&term, 0, 3, 40)
                    .unwrap()
                    .text,
                "ADR-034"
            );
            let later = &term.grid()[Line(0)][Column(9)];
            assert_eq!(later.c, 'Z');
            assert!(!later.flags.contains(Flags::BOLD));
            assert!(later.hyperlink().is_none());
            assert_eq!(
                term.colors()[1],
                Some(Rgb {
                    r: 0x12,
                    g: 0x34,
                    b: 0x56
                })
            );
            assert!(replies.0.lock().unwrap().events.is_empty());
        }
    }

    #[test]
    fn unconfigured_processor_keeps_upstream_osc8_metadata() {
        let mut term = Term::new(
            Config::default(),
            &TermSize::new(40, 4),
            EventSink::default(),
        );
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, OSC8_FIXTURE);
        let link = term.grid()[Line(0)][Column(1)].hyperlink().unwrap();
        assert_eq!(link.id(), "fixture");
        assert_eq!(link.uri(), "https://example.invalid/path");
    }
}

#[cfg(test)]
mod terminal_color_query_tests;

#[cfg(test)]
mod terminal_limit_tests {
    use super::*;
    use alacritty_terminal::index::{Column, Line};

    fn test_term(columns: usize) -> Term<EventSink> {
        Term::new(
            Config::default(),
            &TermSize::new(columns, 2),
            EventSink::default(),
        )
    }

    fn send(
        parser: &mut Processor,
        term: &mut Term<EventSink>,
        bytes: &[u8],
    ) -> Result<(), OutputLimitExceeded> {
        parser.advance_guarded(term, bytes, allow_terminal_character)
    }

    #[test]
    fn osc_accepts_exact_limit_and_stops_before_dispatching_overflow() {
        use alacritty_terminal::vte::ansi::{NamedColor, Rgb};

        let mut term = test_term(8);
        let mut parser = Processor::new();
        parser.set_osc_payload_limit(9);

        send(&mut parser, &mut term, b"\x1b]12;#123456\x1b").unwrap();
        send(&mut parser, &mut term, b"\\P").unwrap();
        assert_eq!(
            term.colors()[NamedColor::Cursor],
            Some(Rgb {
                r: 0x12,
                g: 0x34,
                b: 0x56
            })
        );
        // Another OSC can use the full budget after normal termination.
        send(&mut parser, &mut term, b"\x1b]12;#112233\x07").unwrap();
        send(&mut parser, &mut term, b"\x1b]12;#ffffff").unwrap();
        assert_eq!(
            send(&mut parser, &mut term, b"0\x07\x1b[2J"),
            Err(OutputLimitExceeded::OscPayload)
        );
        assert_eq!(
            send(&mut parser, &mut term, b"\rX"),
            Err(OutputLimitExceeded::OscPayload)
        );
        assert_eq!(term.grid()[Line(0)][Column(0)].c, 'P');
        assert_eq!(
            term.colors()[NamedColor::Cursor],
            Some(Rgb {
                r: 0x11,
                g: 0x22,
                b: 0x33
            })
        );
    }

    #[test]
    fn combining_limit_follows_wide_cell_at_wrap_and_split_utf8() {
        let mut term = test_term(3);
        let mut parser = session_processor();
        send(&mut parser, &mut term, "P界".as_bytes()).unwrap();
        let mark = '\u{301}'.to_string();
        send(
            &mut parser,
            &mut term,
            mark.repeat(MAX_CELL_ZERO_WIDTH_CHARS).as_bytes(),
        )
        .unwrap();
        let bytes = mark.as_bytes();
        send(&mut parser, &mut term, &bytes[..1]).unwrap();
        assert_eq!(
            send(&mut parser, &mut term, &[bytes[1], b'X']),
            Err(OutputLimitExceeded::CharacterInput)
        );
        let row = &term.grid()[Line(0)];
        assert_eq!(row[Column(1)].c, '界');
        assert_eq!(
            row[Column(1)].zerowidth().unwrap().len(),
            MAX_CELL_ZERO_WIDTH_CHARS
        );
        assert!(row[Column(2)].zerowidth().is_none());
        assert_eq!(term.grid()[Line(1)][Column(0)].c, ' ');
    }

    #[test]
    fn repeat_stops_in_sync_replay_on_expiry_and_explicit_end() {
        for expire in [false, true] {
            let mut term = test_term(8);
            let mut parser = session_processor();
            send(
                &mut parser,
                &mut term,
                "\x1b[?2026hJ\u{301}\x1b[64b\x1b[2J".as_bytes(),
            )
            .unwrap();
            let deadline = parser.sync_timeout().sync_timeout().unwrap();
            assert_eq!(term.grid()[Line(0)][Column(0)].c, ' ');
            let failure = if expire {
                expire_synchronized_output(&mut parser, &mut term, deadline, &mut |_| {})
                    .map(|_| ())
            } else {
                send(&mut parser, &mut term, b"\x1b[?2026l")
            };
            assert_eq!(failure, Err(OutputLimitExceeded::CharacterInput));
            assert!(parser.sync_timeout().sync_timeout().is_none());
            let cell = &term.grid()[Line(0)][Column(0)];
            assert_eq!(cell.c, 'J');
            assert_eq!(cell.zerowidth().unwrap().len(), MAX_CELL_ZERO_WIDTH_CHARS);
        }
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn pty_failure_remains_visible_and_other_session_keeps_running() {
        fn run(script: &str) -> Session {
            let mut command = CommandBuilder::new("/bin/sh");
            command.args(["-c", script]);
            Session::open_command(command).unwrap()
        }
        let mut bad = run(
            r#"printf P; i=0; while [ "$i" -lt 65 ]; do printf '\314\201'; i=$((i + 1)); done; printf '\033[2JX'"#,
        );
        let mut good = run("printf Q");
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            bad.receive();
            good.receive();
            if bad.output_limit_failed && good.term.grid()[Line(0)][Column(0)].c == 'Q' {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "synthetic PTY output was not observed"
            );
            thread::sleep(Duration::from_millis(5));
        }
        let label = bad.status_label();
        assert!(label.contains("Terminal output stopped"));
        assert!(label.contains("zero-width"));
        assert_eq!(bad.term.grid()[Line(0)][Column(0)].c, 'P');
        bad.resize(TerminalSize::new(81, 24));
        assert!(!bad.receive());
        assert_eq!(bad.status_label(), label);
        assert!(bad.write(b"a").is_err());
    }

    #[test]
    #[cfg(unix)]
    fn only_streaming_output_waits_for_the_frame_pass() {
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        // The first output, and output after a quiet moment, wake the UI at
        // once whether or not it waits for a frame; the frame wait is not
        // even asked.
        assert!(!leaves_output_for_frame(None, t0, || panic!("asked")));
        assert!(!leaves_output_for_frame(Some(t0), at(50), || panic!("asked")));
        // Output that follows output is left for the frame pass, but only
        // while the UI waits for its frame.
        assert!(leaves_output_for_frame(Some(t0), at(16), || true));
        assert!(!leaves_output_for_frame(Some(t0), at(16), || false));
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn a_hidden_pane_holds_further_output_wakes_and_shows_everything_when_back() {
        let mut command = CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            "printf A; sleep 0.4; i=0; while [ \"$i\" -lt 4 ]; do printf B; sleep 0.02; i=$((i + 1)); done; sleep 5",
        ]);
        let mut session = Session::open_command(command).unwrap();
        session.receive();
        assert!(!session.show_output(false), "hiding is not a reveal");
        let row = |session: &Session| -> String {
            (0..6).map(|column| session.term.grid()[Line(0)][Column(column)].c).collect()
        };
        let wait_ready = |session: &Session| {
            let deadline = Instant::now() + Duration::from_secs(3);
            while !session.output_ready.load(Ordering::Acquire) {
                assert!(Instant::now() < deadline, "output never woke the UI");
                thread::sleep(Duration::from_millis(2));
            }
        };
        // The first output after a quiet moment wakes the UI at once, hidden
        // or not.
        wait_ready(&session);
        session.receive();
        assert!(row(&session).starts_with('A'));
        wait_ready(&session);
        session.receive();
        assert!(row(&session).starts_with("AB"));
        // The rest arrives within 80 ms and is held (250 ms from that wake).
        thread::sleep(Duration::from_millis(120));
        assert!(!session.output_ready.load(Ordering::Acquire), "a held wake woke the UI");
        // Back on screen: the caller takes the queue before painting.
        assert!(session.show_output(true));
        assert!(!session.show_output(true), "only the first call is a reveal");
        session.receive();
        assert_eq!(row(&session), "ABBBB ");
    }
}

#[cfg(test)]
mod writer_tests {
    use super::*;
    #[cfg(unix)]
    use std::os::fd::OwnedFd;

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn cursor_blink_stops_after_writer_loss_while_output_continues() {
        let size = TerminalSize::new(36, 12);
        let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
        command.arg("15");
        let mut session =
            Session::open_command_in(command, &std::env::temp_dir(), true, size).unwrap();
        let (send, output) = mpsc::sync_channel(2);
        session.output = Some(output);
        let now = Instant::now();
        send.send(b"\x1b[5 q".to_vec()).unwrap();
        session.receive_at(now);
        let viewport = (360, 180);
        session.update_cursor_blink_in_viewport(now, viewport, true);
        let next = session.cursor_blink.deadline().expect("requested blink");
        assert!(session.update_cursor_blink_in_viewport(next, viewport, true));
        assert!(!session.cursor_blink.visible());

        session.failure = Some("Synthetic writer failure".into());
        session.discard_input();
        send.send(b"OUTPUT_AFTER_WRITER_LOSS".to_vec()).unwrap();
        session.receive_at(next);
        assert!(session.rows().join("").contains("OUTPUT_AFTER_WRITER_LOSS"));
        assert!(!session.connection_closed);
        assert!(session.exit_status.is_none());
        assert!(session.update_cursor_blink_in_viewport(next, viewport, true));
        assert!(session.cursor_blink.visible());
        assert_eq!(session.cursor_blink.deadline(), None);
        assert_eq!(session.wake_deadline(true), None);
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn child_sees_initial_and_resized_geometry() {
        let initial = TerminalSize::new(102, 31);
        let mut command = CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            "printf 'INITIAL '; /bin/stty size; read input; printf 'CURRENT '; /bin/stty size",
        ]);
        let mut session =
            Session::open_command_in(command, &std::env::temp_dir(), true, initial).unwrap();
        let wait_for = |session: &mut Session, text: &str| {
            let deadline = Instant::now() + Duration::from_secs(3);
            while !session.rows().join("\n").contains(text) {
                assert!(Instant::now() < deadline, "did not receive {text}");
                session.receive();
                thread::sleep(Duration::from_millis(5));
            }
        };
        assert_eq!(
            session.master.as_ref().unwrap().get_size().unwrap(),
            initial.pty()
        );
        wait_for(&mut session, "INITIAL 31 102");
        let updated = TerminalSize::new(90, 29);
        assert!(session.resize(updated));
        assert_eq!(session.geometry.actual, updated);
        assert_eq!(
            session.master.as_ref().unwrap().get_size().unwrap(),
            updated.pty()
        );
        session.write(b"go\n").unwrap();
        wait_for(&mut session, "CURRENT 29 90");
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn stopping_one_terminal_keeps_its_screen_and_the_other_process() {
        let scratch = dynamic_panes::SyntheticProjects::create().unwrap();
        let run = |secondary| {
            let path = scratch.working_directory(secondary).unwrap();
            let mut command = CommandBuilder::new("/bin/sh");
            command.args(["-c", r#"printf 'READY\n'; IFS= read -r line; printf 'SEEN:%s\n' "$line"; IFS= read -r hold"#]);
            Session::open_command_in(command, path, true, TerminalSize::new(80, 24)).unwrap()
        };
        let wait_for = |session: &mut Session, text: &str| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                session.receive();
                if session.rows().iter().any(|row| row.trim_end() == text) {
                    return;
                }
                assert!(
                    Instant::now() < deadline,
                    "missing disposable terminal marker"
                );
                thread::sleep(Duration::from_millis(5));
            }
        };
        let mut first = run(false);
        let mut second = run(true);
        wait_for(&mut first, "READY");
        wait_for(&mut second, "READY");
        let retained = first.rows();
        let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        let cleanup = first
            .stop_preserving_output(deadline)
            .expect("owned cleanup");
        while first.stop_output_deadline.is_some() {
            first.receive();
            thread::sleep(Duration::from_millis(5));
        }
        cleanup.wait(deadline);
        assert!(first.user_stop_requested && !first.can_stop());
        assert!(first.stop_preserving_output(deadline).is_none());
        assert!(first.retirement() == TerminalRetirement::Confirmed);
        assert!(first.status_label().contains("Stopped"));
        assert_eq!(first.rows(), retained);
        assert!(first.write(b"unexpected").is_err());
        assert!(second.can_stop());
        second.write(b"neighbor\n").unwrap();
        wait_for(&mut second, "SEEN:neighbor");
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn stopping_remains_available_after_transport_failure() {
        let scratch = dynamic_panes::SyntheticProjects::create().unwrap();
        let directory = scratch.working_directory(false).unwrap();
        let mut command = CommandBuilder::new("/bin/sleep");
        command.arg("15");
        let mut session =
            Session::open_command_in(command, directory, true, TerminalSize::new(80, 24)).unwrap();
        session.discard_input();
        session.connection_closed = true;
        session.failure = Some("Synthetic transport failure".into());
        assert!(session.writer.is_none());
        assert!(session.can_stop(), "input transport does not own the child");
        let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        let cleanup = session
            .stop_preserving_output(deadline)
            .expect("live child still has one cleanup owner");
        while session.stop_output_deadline.is_some() {
            session.receive();
            thread::sleep(Duration::from_millis(5));
        }
        cleanup.wait(deadline);
        assert!(session.retirement() == TerminalRetirement::Confirmed);
        assert!(!session.can_stop());
        assert!(session
            .status_label()
            .contains("Synthetic transport failure"));
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn early_terminal_output_read_retires_find_coordinates() {
        let scratch = dynamic_panes::SyntheticProjects::create().unwrap();
        let mut command = CommandBuilder::new("/bin/sh");
        command.args(["-c", r#"printf 'PRIMARY\n'; IFS= read -r line; printf '\033[?1049hALTERNATE'; IFS= read -r hold"#]);
        let mut session = Session::open_command_in(
            command,
            scratch.working_directory(false).unwrap(),
            true,
            TerminalSize::new(80, 24),
        )
        .unwrap();
        let wait_for = |session: &mut Session, text: &str| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                session.receive();
                if session.rows().iter().any(|row| row.contains(text)) {
                    break;
                }
                assert!(
                    Instant::now() < deadline,
                    "missing disposable terminal marker"
                );
                thread::sleep(Duration::from_millis(5));
            }
        };
        wait_for(&mut session, "PRIMARY");
        let primary_revision = session.terminal_revision;
        session.write(b"go\n").unwrap();
        // A Reader action can perform this output read before the normal
        // per-frame receive pass where Terminal Find usually refreshes.
        wait_for(&mut session, "ALTERNATE");
        assert_ne!(session.terminal_revision, primary_revision);
        assert!(session
            .term
            .mode()
            .contains(alacritty_terminal::term::TermMode::ALT_SCREEN));
    }

    #[cfg(unix)]
    #[test]
    fn shutdown_requires_waitable_child_ownership() {
        assert!(check_child_reaping_policy(libc::SIG_DFL, 0).is_ok());
        assert!(check_child_reaping_policy(libc::SIG_IGN, 0).is_err());
        assert!(check_child_reaping_policy(libc::SIG_DFL, libc::SA_NOCLDWAIT).is_err());
        let error = signal_owned_child(rustix::process::getpid(), rustix::process::Signal::CONT)
            .expect_err("the current process is not an owned child");
        assert_eq!(error.raw_os_error(), Some(libc::ECHILD));
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn shared_shutdown_reaps_two_children_and_leaves_the_other_pty_live() {
        use rustix::process::{waitid, WaitId, WaitIdOptions};

        let open = || {
            let mut command = CommandBuilder::new("/bin/sh");
            command.args(["-c", "trap '' HUP; printf 'READY\\n'; exec /bin/sleep 15"]);
            Session::open_command(command).unwrap()
        };
        let mut closing = [open(), open()];
        let mut survivor = Session::open().unwrap();
        let ready = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        for session in &mut closing {
            while !session.rows().join("\n").contains("READY") {
                assert!(Instant::now() < ready, "synthetic PTY did not become ready");
                session.receive();
                thread::sleep(Duration::from_millis(5));
            }
        }
        let pids = closing.each_ref().map(|session| {
            session
                .child
                .as_ref()
                .and_then(|child| *child.pid.lock().unwrap())
                .unwrap()
        });
        let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        let handles = closing.each_mut().map(|session| {
            let cleanup = session.begin_shutdown(deadline).expect("cleanup worker");
            assert!(session.write(b"cannot cross into a closing PTY").is_err());
            cleanup
        });
        survivor
            .write(b"printf '\\nSURVIVING_%s\\n' PTY\n")
            .unwrap();
        while !survivor.rows().join("\n").contains("SURVIVING_PTY") {
            assert!(Instant::now() < deadline, "independent PTY stopped");
            survivor.receive();
            thread::sleep(Duration::from_millis(5));
        }
        for cleanup in handles {
            cleanup.wait(deadline);
        }
        for (session, pid) in closing.iter().zip(pids) {
            assert_eq!(session.cleanup_state.load(Ordering::Acquire), 1);
            assert!(matches!(
                waitid(
                    WaitId::Pid(pid),
                    WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG
                ),
                Err(rustix::io::Errno::CHILD)
            ));
        }
        assert!(survivor.exit_status.is_none());

        survivor.write(b"exit 7\n").unwrap();
        let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        while !survivor.observe_child_exit() {
            assert!(
                Instant::now() < deadline,
                "independent child exit did not arrive"
            );
            thread::sleep(Duration::from_millis(5));
        }
        // Final-output collection is time-bounded; sample the label only after
        // it settles, so the comparison does not depend on host timing.
        while survivor.status_label().contains(COLLECTING_EXIT_OUTPUT) {
            assert!(Instant::now() < deadline, "exit output collection did not settle");
            survivor.receive();
            thread::sleep(Duration::from_millis(5));
        }
        let exit_label = survivor.status_label();
        survivor.fail_output_limit(OutputLimitExceeded::CharacterInput);
        assert!(matches!(&survivor.exit_status, Some(Ok(status)) if status.exit_code() == 7));
        assert!(survivor.status_label().starts_with(&exit_label));
        assert!(survivor.status_label().contains("Terminal output stopped"));
    }

    #[cfg(unix)]
    #[test]
    fn cancellation_discards_pending_write_without_draining_transport() {
        let (writer, mut peer) = UnixStream::pair().unwrap();
        writer.set_nonblocking(true).unwrap();
        let mut reader = writer.try_clone().unwrap();
        let writer: OwnedFd = writer.into();
        let mut writer = File::from(writer);
        let mut previously_written = 0;
        loop {
            match writer.write(&[b'x'; 4096]) {
                Ok(0) => panic!("socket setup returned a zero-byte write"),
                Ok(written) => previously_written += written,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => panic!("socket setup failed: {error}"),
            }
        }
        let (stop, wake) = InputStop::pair().unwrap();
        let worker_stop = stop.clone();
        let (done, finished) = mpsc::sync_channel(1);
        let worker = thread::spawn(move || {
            let result = write_pty_input(&mut writer, &wake, &worker_stop, b"late input");
            done.send(result).unwrap();
        });
        stop.cancel();
        assert!(!finished
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap());
        worker.join().unwrap();

        peer.write_all(b"final output").unwrap();
        let mut output = [0; 12];
        reader.read_exact(&mut output).unwrap();
        assert_eq!(&output, b"final output");
        drop(reader);

        let mut received = Vec::new();
        peer.read_to_end(&mut received).unwrap();
        assert_eq!(received, vec![b'x'; previously_written]);
    }
}

impl Session {
    fn open() -> Result<Self, Box<dyn std::error::Error>> {
        Self::open_sized(TerminalSize::DEFAULT)
    }

    fn open_sized(size: TerminalSize) -> Result<Self, Box<dyn std::error::Error>> {
        let mut command = CommandBuilder::new("/bin/sh");
        command.arg("-i");
        Self::open_command_in(command, &std::env::temp_dir(), true, size)
    }

    fn open_project_shell(cwd: &std::path::Path) -> Result<Self, Box<dyn std::error::Error>> {
        Self::open_project_shell_sized(cwd, TerminalSize::DEFAULT)
    }

    fn open_project_shell_sized(
        cwd: &std::path::Path,
        size: TerminalSize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut command = bench::child_command().unwrap_or_else(|| {
            let mut command = CommandBuilder::new("/bin/sh");
            command.arg("-i");
            command
        });
        // portable-pty falls back to the child's HOME if cwd disappears.
        // Keep that fallback inside the same synthetic directory.
        command.env("HOME", cwd);
        command.env("TMPDIR", cwd);
        command.env_remove("CYPRESS_READONLY_PLANT_CASA");
        command.env_remove("CYPRESS_READONLY_PLANT_QUICK");
        command.env("PS1", "$ ");
        command.env("PS2", "> ");
        Self::open_command_in(command, cwd, true, size)
    }

    /// A plain terminal: the user's shell in `start` (the home folder unless a
    /// bookmark names another), tied to no project. It takes an admission lease
    /// like every other console, but it never touches a registered folder and
    /// has no startup handshake to wait for, so the shell starts directly. A
    /// start folder that is not a directory is refused, never replaced by home.
    fn open_plain_terminal(
        shell: &std::path::Path,
        start: &std::path::Path,
        size: TerminalSize,
        admission: terminal_admission::Lease,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        if !start.is_dir() {
            return Err(format!("{} is not a folder that exists", start.display()).into());
        }
        let mut command = CommandBuilder::new(shell);
        // A login shell reads the user's profile, which puts their tools on PATH.
        command.arg("-l");
        // Test hooks of the read-only plant fixtures never belong in a user shell.
        command.env_remove("CYPRESS_READONLY_PLANT_CASA");
        command.env_remove("CYPRESS_READONLY_PLANT_QUICK");
        Self::open_command_with_admission(command, start, false, size, Some(admission))
    }

    /// The folder the shell of this session runs in now, asked of the operating
    /// system on this call only. `Gone` once the shell has ended.
    fn shell_working_directory(&self) -> Result<std::path::PathBuf, process_cwd::Unavailable> {
        match self.shell_process_id() {
            Some(pid) => process_cwd::of(pid),
            None => Err(process_cwd::Unavailable::Gone),
        }
    }

    /// The process id of the program this session started (the shell, or the
    /// harness a project console runs), while it is known.
    fn shell_process_id(&self) -> Option<u32> {
        #[cfg(unix)]
        let pid = self
            .child
            .as_ref()
            .and_then(|child| child.pid.lock().ok().and_then(|pid| *pid))
            .map(|pid| pid.as_raw_nonzero().get() as u32);
        #[cfg(windows)]
        let pid = self
            .child
            .as_ref()
            .and_then(|child| child.pid.lock().ok().and_then(|pid| *pid));
        pid
    }

    /// Whether the program has drawn anything yet (a shell's prompt moves the
    /// cursor off the first cell).
    fn has_drawn(&self) -> bool {
        let point = self.term.grid().cursor.point;
        point.line.0 != 0 || point.column.0 != 0
    }

    #[cfg(unix)]
    fn open_registered_console(
        command: CommandBuilder,
        size: TerminalSize,
        admission: terminal_admission::Lease,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // The helper verifies and enters the selected project fd before exec.
        Self::open_command_with_admission(
            command,
            std::path::Path::new("/"),
            false,
            size,
            Some(admission),
        )
    }

    #[cfg(unix)]
    fn registered_startup_pid(&self) -> io::Result<i32> {
        self.child
            .as_ref()
            .and_then(|child| child.pid.lock().ok().and_then(|pid| *pid))
            .map(rustix::process::Pid::as_raw_nonzero)
            .map(std::num::NonZeroI32::get)
            .ok_or_else(|| io::Error::other("The console helper exited before startup"))
    }

    #[cfg(unix)]
    fn verify_registered_startup(&mut self) -> io::Result<()> {
        use rustix::process::{waitid, WaitId, WaitIdOptions};

        let abrupt = || {
            io::Error::other(
                "Startup could not be confirmed because the executable or launch helper exited immediately",
            )
        };
        let child = self.child.as_ref().ok_or_else(abrupt)?;
        let active = child.pid.lock().map_err(|_| abrupt())?;
        if let Some(pid) = *active {
            let status = loop {
                match waitid(
                    WaitId::Pid(pid),
                    WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG,
                ) {
                    Err(rustix::io::Errno::INTR) => continue,
                    result => break result?,
                }
            };
            return match status {
                None => Ok(()),
                Some(status) if status.exit_status() == Some(0) => Ok(()),
                Some(_) => Err(abrupt()),
            };
        }
        drop(active);
        self.observe_child_exit();
        if matches!(&self.exit_status, Some(Ok(status)) if status.success()) {
            Ok(())
        } else {
            Err(abrupt())
        }
    }

    /// Windows has no descriptor-passing launch helper: the shell starts
    /// directly in the registered folder after its identity was checked.
    #[cfg(windows)]
    fn open_registered_console_in(
        command: CommandBuilder,
        cwd: &std::path::Path,
        size: TerminalSize,
        admission: terminal_admission::Lease,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::open_command_with_admission(command, cwd, false, size, Some(admission))
    }

    /// Windows: there is no launch handshake, so give a shell that fails at
    /// once (missing runtime, bad arguments, access denied after spawn) a short
    /// bounded window to show it before the console counts as started. A
    /// console that already exited unsuccessfully did not start.
    #[cfg(windows)]
    fn verify_registered_startup(&mut self) -> io::Result<()> {
        let settle = Instant::now() + Duration::from_millis(150);
        while !self.observe_child_exit() && Instant::now() < settle {
            thread::sleep(Duration::from_millis(10));
        }
        match &self.exit_status {
            None => Ok(()),
            Some(Ok(status)) if status.success() => Ok(()),
            Some(_) => Err(io::Error::other(
                "Startup could not be confirmed because the executable exited immediately",
            )),
        }
    }

    fn abort_registered_startup(&self) -> io::Result<()> {
        if let Some(child) = &self.child {
            child.signal(StopSignal::Kill)?;
        }
        Ok(())
    }

    fn open_command(command: CommandBuilder) -> Result<Self, Box<dyn std::error::Error>> {
        Self::open_command_in(command, &std::env::temp_dir(), true, TerminalSize::DEFAULT)
    }

    fn open_command_in(
        command: CommandBuilder,
        cwd: &std::path::Path,
        disposable: bool,
        size: TerminalSize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::open_command_with_admission(command, cwd, disposable, size, None)
    }

    fn open_command_with_admission(
        mut command: CommandBuilder,
        cwd: &std::path::Path,
        disposable: bool,
        size: TerminalSize,
        admission: Option<terminal_admission::Lease>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let harness = dynamic_panes::launched_program(command.get_argv())
            .map(dynamic_panes::harness_label)
            .unwrap_or_default();
        let drop_shell = terminal_drop::Shell::for_program(
            dynamic_panes::launched_program(command.get_argv()).unwrap_or(""),
            cfg!(windows),
        );
        let pty = native_pty_system().openpty(size.pty())?;
        command.cwd(cwd);
        command.env("TERM", "xterm-256color");
        if disposable {
            // Prevent inherited startup hooks or history from writing into
            // an inspected project during read-only experiments.
            command.env_remove("ENV");
            command.env_remove("BASH_ENV");
            command.env_remove("PROMPT_COMMAND");
            #[cfg(unix)]
            command.env("HISTFILE", "/dev/null");
        }
        let (mut reader, mut pty_writer) = pty_endpoints(&*pty.master)?;
        let (reader_stop, reader_shutdown) = UnixStream::pair()?;
        let (input_stop, writer_stop) = InputStop::pair()?;
        let (writer, input) = mpsc::sync_channel::<Vec<u8>>(MAX_INPUT_CHUNKS);
        let (error_tx, writer_errors) = mpsc::sync_channel(1);
        let (writer_done, writer_finished) = mpsc::sync_channel(1);
        let output_ready = Arc::new(AtomicBool::new(true));
        let writer_ready = output_ready.clone();
        let writer_input_stop = input_stop.clone();
        let writer_admission = admission.clone();
        thread::Builder::new().spawn(move || {
            while let Ok(bytes) = input.recv() {
                match write_pty_input(&mut pty_writer, &writer_stop, &writer_input_stop, &bytes) {
                    Ok(true) => wake_terminal_output(&writer_ready),
                    Ok(false) => break,
                    Err(error) => {
                        let _ = error_tx.try_send(error);
                        wake_terminal_output(&writer_ready);
                        break;
                    }
                }
            }
            drop(pty_writer);
            drop(writer_stop);
            drop(writer_input_stop);
            drop(writer_admission);
            let _ = writer_done.try_send(());
        })?;
        let (sender, output) = mpsc::sync_channel::<Vec<u8>>(OUTPUT_CHUNKS_PER_RECEIVE);
        let output_backpressured = Arc::new(AtomicBool::new(false));
        let reader_backpressured = output_backpressured.clone();
        let (reader_error_tx, reader_errors) = mpsc::sync_channel(1);
        let (reader_done, reader_finished) = mpsc::sync_channel(1);
        let reader_ready = output_ready.clone();
        let output_hidden = Arc::new(AtomicBool::new(false));
        #[cfg(unix)]
        let reader_hidden = output_hidden.clone();
        let reader_eof = Arc::new(AtomicBool::new(false));
        let completed_eof = reader_eof.clone();
        let reader_input_stop = input_stop.clone();
        let reader_admission = admission.clone();
        thread::Builder::new().spawn(move || {
            let mut buf = [0u8; 8192];
            let mut discarding = false;
            // When the UI was last woken for output, and when a wake-up held
            // for a pane that is not on screen is due.
            let mut woken: Option<Instant> = None;
            let mut held: Option<Instant> = None;
            // When output was last read, and when output left for the UI's
            // frame pass must wake it anyway (see `FRAME_OUTPUT_HOLD`).
            #[cfg(unix)]
            let mut last_read: Option<Instant> = None;
            #[cfg(unix)]
            let mut frame_due: Option<Instant> = None;
            #[cfg(unix)]
            let mut frame_held = 0usize;
            #[cfg(not(unix))]
            let frame_due: Option<Instant> = None;
            loop {
                let due = match (held, frame_due) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
                let timeout = due.map(|due| due.saturating_duration_since(Instant::now()));
                match reader_is_ready(&reader, &reader_stop, timeout) {
                    Ok(Some(true)) => {}
                    Ok(Some(false)) => break,
                    Ok(None) => {
                        let now = Instant::now();
                        #[cfg(unix)]
                        if frame_due.is_some_and(|due| due <= now) {
                            frame_due = None;
                            frame_held = 0;
                            // The frame pass did not come: wake the UI for it.
                            if reader_ready.load(Ordering::Acquire) {
                                wake_ui();
                            }
                        }
                        if held.is_some_and(|due| due <= now) {
                            held = None;
                            woken = Some(now);
                            wake_terminal_output(&reader_ready);
                        }
                        continue;
                    }
                    Err(error) => {
                        let _ = reader_error_tx.try_send(error);
                        break;
                    }
                }
                match reader.read(&mut buf) {
                    Ok(0) => {
                        completed_eof.store(true, Ordering::Release);
                        break;
                    }
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                        ) =>
                    {
                        continue
                    }
                    // Unix PTYs report EIO and Windows pipes BrokenPipe when the other end closes.
                    Err(error) if is_pty_hangup(&error) => {
                        completed_eof.store(true, Ordering::Release);
                        break;
                    }
                    Err(error) => {
                        let _ = reader_error_tx.try_send(error);
                        break;
                    }
                    Ok(n) => {
                        // Windows: once nobody wants the output, keep reading
                        // and discarding until the pipe ends. ClosePseudoConsole
                        // (run when the master drops) can block before Windows
                        // 11 24H2 while conhost is stuck writing to an undrained
                        // pipe, which would stall cleanup and the kill.
                        if discarding {
                            continue;
                        }
                        match sender.try_send(buf[..n].to_vec()) {
                            Ok(()) => {}
                            Err(TrySendError::Full(bytes)) => {
                                reader_backpressured.store(true, Ordering::Release);
                                // The UI must drain the queue, held or not.
                                held = None;
                                woken = Some(Instant::now());
                                wake_terminal_output(&reader_ready);
                                if sender.send(bytes).is_err() {
                                    if cfg!(windows) {
                                        discarding = true;
                                        continue;
                                    }
                                    break;
                                }
                            }
                            Err(TrySendError::Disconnected(_)) => {
                                if cfg!(windows) {
                                    discarding = true;
                                    continue;
                                }
                                break;
                            }
                        }
                        let now = Instant::now();
                        #[cfg(unix)]
                        if reader_hidden.load(Ordering::Acquire) {
                            if let Some(last) =
                                woken.filter(|last| now.duration_since(*last) < HIDDEN_OUTPUT_WAKE)
                            {
                                held.get_or_insert(last + HIDDEN_OUTPUT_WAKE);
                                continue;
                            }
                        }
                        #[cfg(unix)]
                        {
                            let streaming = last_read;
                            last_read = Some(now);
                            if frame_due.is_some() && !reader_ready.load(Ordering::Acquire) {
                                // The UI took what was left for it.
                                frame_due = None;
                                frame_held = 0;
                            }
                            // A burst that would fill the queue before the
                            // frame wakes the UI as before, instead of the
                            // reader stalling on a full queue.
                            if frame_held < OUTPUT_CHUNKS_PER_RECEIVE / 2
                                && leaves_output_for_frame(streaming, now, || {
                                // Mark the output first: a UI that stops
                                // waiting for its frame between the two
                                // steps finds it (`wait_ui`).
                                reader_ready.store(true, Ordering::SeqCst);
                                UI_FRAME_WAIT.load(Ordering::SeqCst)
                            })
                            {
                                frame_held += 1;
                                frame_due.get_or_insert(now + FRAME_OUTPUT_HOLD);
                                continue;
                            }
                        }
                        held = None;
                        woken = Some(now);
                        wake_terminal_output(&reader_ready);
                    }
                }
            }
            reader_input_stop.cancel();
            drop(reader);
            drop(reader_stop);
            drop(reader_input_stop);
            drop(reader_admission);
            // Make disconnection visible before waking the UI; otherwise the
            // last wake can race the sender's implicit drop at thread exit.
            drop(sender);
            let _ = reader_done.try_send(());
            wake_terminal_output(&reader_ready);
        })?;
        // A worker startup failure must leave existing sessions alive. Start
        // all three workers before launching a shell that would need cleanup.
        let child = ChildObserver::start(
            input_stop.clone(),
            output_ready.clone(),
            admission.clone(),
            || Ok(pty.slave.spawn_command(command)?),
        )?;
        drop(pty.slave);
        let config = Config {
            scrolling_history: dynamic_panes::scrollback::Limit::DEFAULT.lines(),
            // Copy only: a query is never answered (SPEC-0002 §6.6, A9).
            osc52: alacritty_terminal::term::Osc52::OnlyCopy,
            ..Config::default()
        };
        let replies = EventSink::default();
        Ok(Self {
            harness,
            drop_shell,
            term: Term::new(
                config.clone(),
                &TermSize::new(size.cols as usize, size.rows as usize),
                replies.clone(),
            ),
            terminal_config: config,
            terminal_revision: 0,
            cursor_blink: render::CursorBlink::default(),
            grid_memo: std::cell::RefCell::default(),
            focus_negotiation: Arc::default(),
            parser: session_processor(),
            master: Some(pty.master),
            admission,
            writer: Some(writer),
            reader_shutdown: Some(reader_shutdown),
            input_stop,
            reader_finished: Some(reader_finished),
            writer_finished: Some(writer_finished),
            cleanup: None,
            cleanup_state: Arc::new(AtomicU8::new(0)),
            retirement_output_incomplete: false,
            user_stop_requested: false,
            stop_output_deadline: None,
            exit_output_deadline: None,
            writer_errors,
            reader_errors,
            output_backpressured,
            output_ready,
            output_hidden,
            revealing: AtomicBool::new(false),
            reveal_chunks: 0,
            synchronized_output_unseen: false,
            osc_string_unseen: false,
            reader_eof,
            pending_input: VecDeque::new(),
            input_notice: None,
            key_sent: None,
            keyboard_backpressured: false,
            keyboard_rejection_epoch: 0,
            keyboard_recovery_epoch: 0,
            paste_rejection_epoch: 0,
            paste_recovery_epoch: 0,
            replies,
            failure: None,
            output_limit_failed: false,
            connection_closed: false,
            exit_status: None,
            child: Some(child),
            output: Some(output),
            geometry: ResizeState::new(size),
        })
    }
    fn update_cursor_blink(&mut self, now: Instant, frame: &Frame, focused: bool) -> bool {
        self.update_cursor_blink_in_viewport(
            now,
            (
                (frame.w() - terminal_geometry::FRAME_HORIZONTAL).max(0),
                (frame.h() - terminal_geometry::frame_vertical()).max(0),
            ),
            focused && frame.visible_r() && frame.has_focus(),
        )
    }

    fn update_cursor_blink_in_viewport(
        &mut self,
        now: Instant,
        viewport_pixels: (i32, i32),
        focused: bool,
    ) -> bool {
        self.cursor_blink.update(
            now,
            &self.term,
            focused
                && self.writer.is_some()
                && !self.user_stop_requested
                && !self.connection_closed
                && self.exit_status.is_none(),
            viewport_pixels,
            self.geometry.actual.text,
        )
    }

    fn wake_deadline(&self, visible: bool) -> Option<Instant> {
        if self.output_limit_failed {
            return None;
        }
        self.parser
            .sync_timeout()
            .sync_timeout()
            .into_iter()
            .chain(self.geometry.retry_at.filter(|_| {
                visible
                    && self.master.is_some()
                    && !self.connection_closed
                    && self.exit_status.is_none()
            }))
            .chain(self.stop_output_deadline)
            .chain(self.exit_output_deadline)
            .chain(self.cursor_blink.deadline())
            .min()
    }

    fn take_terminal_bell(&self) -> bool {
        self.replies.take_bell()
    }

    /// The newest OSC 52 copy this session's program wrote since the last
    /// take, once (SPEC-0002 §6.6 `drain`).
    fn take_clipboard_store(&mut self) -> Option<program_copy::Store> {
        self.replies.0.lock().unwrap().clipboard_store.take()
    }

    /// Whether the parser discarded an over-limit OSC 52 since the last take,
    /// once (SPEC-0002 §6.6 A5, the "too large" notice).
    fn take_discarded_osc52(&mut self) -> bool {
        self.parser.take_discarded_osc52()
    }

    /// Put a program copy's outcome in the pane's one notice slot (SPEC-0002
    /// §6.6 `notice_slot`): an accepted copy always, a refusal only when the
    /// slot does not hold the copy notice, which only a later copy or a
    /// notice of the user's own action in this pane replaces (A8, A11).
    fn note_program_copy(&mut self, outcome: Result<(), program_copy::Refusal>) {
        match outcome {
            Ok(()) => self.input_notice = Some(program_copy::COPIED_NOTICE.into()),
            Err(refusal) if self.input_notice.as_deref() != Some(program_copy::COPIED_NOTICE) => {
                self.input_notice = Some(refusal.notice().into());
            }
            Err(_) => {}
        }
    }

    fn receive(&mut self) -> bool {
        self.receive_at(Instant::now())
    }

    fn receive_at(&mut self, now: Instant) -> bool {
        self.output_ready.swap(false, Ordering::AcqRel);
        let mut received_output = false;
        let changed = self.receive_terminal_updates(now, &mut received_output)
            | self.update_stop_output()
            | self.update_exit_output();
        self.focus_negotiation.update(
            self.writer.is_some()
                && self
                    .term
                    .mode()
                    .contains(alacritty_terminal::term::TermMode::FOCUS_IN_OUT),
        );
        let focus_overflow = self.focus_negotiation.take_overflow();
        if focus_overflow {
            self.input_notice = Some(FOCUS_REPORT_QUEUE_FULL.into());
        }
        if changed || received_output {
            self.terminal_revision = self.terminal_revision.wrapping_add(1);
        }
        changed || focus_overflow
    }

    /// Tell the reader whether the pane is on screen. True when it has just
    /// come back: the caller receives before painting, so it shows the
    /// current state at once. A reveal lasts until a receive made while shown
    /// finds the queue empty or has taken it past its bound (§6.6 `reveal`); see `receive_terminal_updates`.
    fn show_output(&self, shown: bool) -> bool {
        let revealed = self.output_hidden.swap(!shown, Ordering::AcqRel) && shown;
        if revealed {
            self.revealing.store(true, Ordering::Release);
        }
        revealed
    }

    /// Whether a store dispatched by the parse about to run is `seen` (§6.6
    /// `store`): the receive is seen, no bytes held by synchronized output,
    /// which this parse may replay, carry an unseen receive's mark, and the
    /// parse does not continue an OSC string an unseen parse left open.
    fn dispatch_seen(&self, receive_seen: bool) -> bool {
        receive_seen && !self.synchronized_output_unseen && !self.osc_string_unseen
    }

    /// After a parse: the held buffer keeps the unseen mark of an unseen
    /// receive that fed it, and loses every mark once it is empty.
    fn mark_synchronized_output(&mut self, receive_seen: bool) {
        self.synchronized_output_unseen = self.has_synchronized_output()
            && (self.synchronized_output_unseen || !receive_seen);
    }

    /// After a parse that dispatched under `dispatched_seen`: an OSC string
    /// still open carries that parse's mark into the next one; a parse that
    /// ends outside any OSC string drops it (§6.6 `osc_unseen`).
    fn mark_osc_string(&mut self, dispatched_seen: bool) {
        self.osc_string_unseen = self.parser.in_osc_string() && !dispatched_seen;
    }

    fn output_turn_ready(&self, now: Instant) -> bool {
        self.focus_negotiation.has_overflow()
            || self
                .stop_output_deadline
                .is_some_and(|deadline| deadline <= now)
            || self
                .exit_output_deadline
                .is_some_and(|deadline| deadline <= now)
            || (!self.output_limit_failed
                && (self.output_ready.load(Ordering::Acquire)
                    || self
                        .parser
                        .sync_timeout()
                        .sync_timeout()
                        .is_some_and(|deadline| deadline <= now)))
    }

    fn receive_terminal_updates(&mut self, now: Instant, received_output: &mut bool) -> bool {
        if self.output_limit_failed {
            return false;
        }
        if self.output_hidden.load(Ordering::Acquire) {
            self.reveal_chunks = 0;
        }
        // A receive is seen when the pane is shown and not in its reveal.
        let receive_seen =
            !self.output_hidden.load(Ordering::Acquire) && !self.revealing.load(Ordering::Acquire);
        let replies = self.replies.clone();
        let palette = &terminal_palette::current();
        let mut after_color_query = |term: &Term<EventSink>| {
            replies.resolve_color_query(term, palette);
        };
        let dispatched_seen = self.dispatch_seen(receive_seen);
        self.replies.set_dispatch_seen(dispatched_seen);
        let expired = expire_synchronized_output(
            &mut self.parser,
            &mut self.term,
            now,
            &mut after_color_query,
        );
        self.mark_synchronized_output(receive_seen);
        self.mark_osc_string(dispatched_seen);
        let mut changed = match expired {
            Ok(changed) => changed,
            Err(error) => {
                self.replies.set_dispatch_seen(false);
                self.fail_output_limit(error);
                return true;
            }
        };
        // Bound each pass. A still-busy producer wakes the UI after queue space opens.
        let mut disconnected = false;
        let mut processed = 0;
        for _ in 0..OUTPUT_CHUNKS_PER_RECEIVE {
            match self.output.as_ref().map(Receiver::try_recv) {
                Some(Ok(bytes)) => {
                    *received_output = true;
                    let buffered_before = self
                        .has_synchronized_output()
                        .then(|| self.parser.sync_bytes_count());
                    let dispatched_seen = self.dispatch_seen(receive_seen);
                    self.replies.set_dispatch_seen(dispatched_seen);
                    let parse_started = bench::parse_begin();
                    let advanced = self.parser.advance_guarded_with_color_queries(
                        &mut self.term,
                        &bytes,
                        allow_terminal_character,
                        &mut after_color_query,
                    );
                    bench::parse_end(parse_started, &bytes);
                    self.mark_synchronized_output(receive_seen);
                    self.mark_osc_string(dispatched_seen);
                    if let Err(error) = advanced {
                        self.replies.set_dispatch_seen(false);
                        self.fail_output_limit(error);
                        return true;
                    }
                    // In the pinned VTE sync path, an unchanged active buffer
                    // prefix plus every new byte proves no visible dispatch.
                    // End, restart, and overflow all remove any replayed bytes.
                    let only_buffered = self.has_synchronized_output()
                        && buffered_before.and_then(|length| length.checked_add(bytes.len()))
                            == Some(self.parser.sync_bytes_count());
                    changed |= !only_buffered;
                    processed += 1;
                }
                Some(Err(TryRecvError::Disconnected)) => {
                    disconnected = true;
                    break;
                }
                Some(Err(TryRecvError::Empty)) => {
                    // A receive made while shown found the queue empty: the
                    // reveal ends here, and the next receive is seen. The
                    // reader may still hold bytes written before the reveal;
                    // they count as seen (§6.6 `residual`).
                    if !self.output_hidden.load(Ordering::Acquire) {
                        self.revealing.store(false, Ordering::Release);
                    }
                    break;
                }
                None => break,
            }
        }
        self.replies.set_dispatch_seen(false);
        // What was queued while the pane was hidden is at most a full queue and
        // the chunk the reader held for it. A program that never lets the queue
        // read empty ends its reveal once that much has been received.
        if self.revealing.load(Ordering::Acquire) && !self.output_hidden.load(Ordering::Acquire) {
            self.reveal_chunks += processed;
            if self.reveal_chunks > OUTPUT_CHUNKS_PER_RECEIVE {
                self.revealing.store(false, Ordering::Release);
            }
        }
        if !self.revealing.load(Ordering::Acquire) {
            self.reveal_chunks = 0;
        }
        // A producer can finish after filling the queue. Ensure another pass
        // observes the disconnect when this pass used its entire allowance.
        if processed == OUTPUT_CHUNKS_PER_RECEIVE {
            wake_terminal_output(&self.output_ready);
        }
        if let Ok(error) = self.writer_errors.try_recv() {
            self.failure = Some(format!("Terminal input failed: {error}"));
            // A definitive writer failure must not be overwritten by a later
            // disconnected-queue error, or allow pending bytes to be flushed.
            self.discard_input();
            changed = true;
        }
        if let Ok(error) = self.reader_errors.try_recv() {
            self.failure = Some(format!("Terminal output failed: {error}"));
            changed = true;
        }
        if disconnected {
            self.output.take();
            self.reader_shutdown.take();
            if !self.connection_closed {
                self.connection_closed = true;
                changed = true;
            }
        }
        changed |= self.observe_child_exit();
        // Disconnection is visible only after buffered output has been parsed.
        // Reclaim the master after actual PTY EOF and observed child exit.
        // The frozen grid and cleanup ownership remain intact.
        if self.connection_closed
            && matches!(self.exit_status, Some(Ok(_)))
            && self.reader_eof.load(Ordering::Acquire)
        {
            self.master.take();
            self.admission.take();
        }

        let (events, overflow) = {
            let mut replies = self.replies.0.lock().unwrap();
            (
                std::mem::take(&mut replies.events),
                std::mem::take(&mut replies.overflow),
            )
        };
        if self.input_stop.is_stopped() {
            self.discard_input();
            return changed;
        }
        self.queue_protocol_replies(events, overflow) | changed
    }

    fn queue_protocol_replies(&mut self, events: VecDeque<TerminalEvent>, overflow: bool) -> bool {
        if self.failure.is_some() {
            return false;
        }
        if events.is_empty() && !overflow {
            self.flush_input();
            return self.failure.is_some();
        }
        let size = WindowSize {
            num_lines: self.geometry.actual.rows,
            num_cols: self.geometry.actual.cols,
            cell_width: self.geometry.actual.text.cell_width() as u16,
            cell_height: self.geometry.actual.text.cell_height() as u16,
        };
        let replies: Vec<_> = events
            .into_iter()
            .filter_map(|event| match event {
                TerminalEvent::PtyWrite(text) => Some(text.into_bytes()),
                TerminalEvent::TextAreaSizeRequest(formatter) => Some(formatter(size).into_bytes()),
                _ => None,
            })
            .collect();
        self.flush_input();
        if self.failure.is_some() {
            return true;
        }
        if overflow
            || replies.len() > MAX_INPUT_CHUNKS.saturating_sub(self.pending_input.len())
            || replies.iter().any(|reply| reply.len() > MAX_INPUT_BYTES)
        {
            // A partial reply batch can leave the terminal application waiting
            // for a response indefinitely. Report failure and close input.
            self.failure = Some(PROTOCOL_REPLY_FAILURE.into());
            self.discard_input();
            return true;
        }
        self.pending_input.extend(replies);
        self.flush_input();
        self.failure.is_some()
    }
    fn fail_output_limit(&mut self, error: OutputLimitExceeded) {
        let limits = OutputLimits::selected();
        let detail = match error {
            OutputLimitExceeded::OscPayload => {
                format!("OSC payload exceeded {} bytes", limits.osc_payload_bytes)
            }
            OutputLimitExceeded::OscColorParameters { maximum_pairs } => {
                format!("OSC 4 exceeded {maximum_pairs} indexed color pairs")
            }
            OutputLimitExceeded::CharacterInput => {
                format!(
                    "A cell exceeded {} zero-width characters",
                    limits.cell_zero_width_chars
                )
            }
        };
        self.output_limit_failed = true;
        self.failure = Some(format!("Terminal output stopped · {detail}"));
        self.connection_closed = true;
        self.replies.0.lock().unwrap().events.clear();
        self.cleanup = self.begin_shutdown(Instant::now() + SESSION_SHUTDOWN_TIMEOUT);
    }

    fn observe_child_exit(&mut self) -> bool {
        if self.exit_status.is_some() {
            return false;
        }
        let Some(child) = &self.child else {
            return false;
        };
        self.exit_status = match child.exit.try_recv() {
            Ok(status) => Some(status),
            Err(TryRecvError::Disconnected) => Some(Err("child observer stopped".into())),
            Err(TryRecvError::Empty) => None,
        };
        if self.exit_status.is_some() {
            self.discard_input();
            if self.has_exit_tail() {
                self.exit_output_deadline = Some(Instant::now() + IO_SHUTDOWN_GRACE);
                app::awake();
            }
            true
        } else {
            false
        }
    }

    fn discard_input(&mut self) {
        self.focus_negotiation.update(false);
        self.input_stop.cancel();
        self.pending_input.clear();
        self.keyboard_backpressured = false;
        self.keyboard_recovery_epoch = self.keyboard_rejection_epoch;
        self.writer.take();
    }

    fn resize(&mut self, size: TerminalSize) -> bool {
        let actual = self.geometry.actual;
        let live_master = self
            .master
            .as_ref()
            .filter(|_| !self.connection_closed && self.exit_status.is_none());
        let clear_error = live_master.is_none() && self.geometry.error.is_some();
        if clear_error {
            self.geometry = ResizeState::new(actual);
        }
        let changed = self.geometry.update(size, Instant::now(), |pty_size| {
            live_master.map_or(Ok(()), |master| {
                master
                    .resize(pty_size)
                    .map_err(|error| format!("{error:#}"))
            })
        });
        let applied = self.geometry.actual;
        if applied != actual {
            self.term
                .resize(TermSize::new(applied.cols as usize, applied.rows as usize));
            self.terminal_revision = self.terminal_revision.wrapping_add(1);
        }
        changed || clear_error
    }

    fn can_retry_resize(&self) -> bool {
        self.master.is_some()
            && !self.connection_closed
            && self.exit_status.is_none()
            && !self.user_stop_requested
            && self.geometry.can_retry()
    }

    fn retry_resize(&mut self) -> bool {
        self.can_retry_resize() && self.geometry.request_retry(Instant::now())
    }
    fn send_user_input(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.try_write(bytes)?;
        self.key_sent = Some(Instant::now());
        Ok(())
    }

    fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        let result = self.send_user_input(bytes);
        if result.as_ref().is_err_and(is_write_limit) {
            self.failure = Some("Terminal input limit exceeded; input was not sent".into());
        }
        result
    }

    fn try_write(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.observe_child_exit();
        if self.input_stop.is_stopped() {
            self.discard_input();
            return Err(io::Error::other("Session input is unavailable"));
        }
        if self.failure.is_some() {
            return Err(io::Error::other("Session input is unavailable"));
        }
        if bytes.len() > MAX_INPUT_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Terminal input is too large",
            ));
        }
        if self.pending_input.len() >= MAX_INPUT_CHUNKS {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "Terminal input queue is full",
            ));
        }
        self.pending_input.push_back(bytes.to_vec());
        self.flush_input();
        if self.failure.is_some() || self.writer.is_none() {
            Err(io::Error::other("Terminal input is unavailable"))
        } else {
            Ok(())
        }
    }

    fn write_focus_report(&mut self, change: terminal_focus::Change, observed: u64) {
        if self.focus_negotiation.current() != Some(observed)
            || !self
                .term
                .mode()
                .contains(alacritty_terminal::term::TermMode::FOCUS_IN_OUT)
            || self.writer.is_none()
            || self.input_stop.is_stopped()
            || self.user_stop_requested
        {
            return;
        }
        // Do not consume the separate PTY capacity held for mouse releases.
        if self
            .try_write(change.bytes())
            .as_ref()
            .is_err_and(is_write_limit)
        {
            self.focus_negotiation.note_overflow();
        }
    }

    fn write_mouse_report(&mut self, bytes: &[u8]) -> io::Result<()> {
        let result = self.try_write(bytes);
        if result.as_ref().is_err_and(is_write_limit) {
            self.input_notice = Some("Terminal mouse report was not queued".into());
        }
        result
    }

    fn write_mouse_release(&mut self, bytes: &[u8]) -> bool {
        self.observe_child_exit();
        if self.input_stop.is_stopped() || self.writer.is_none() {
            self.input_notice =
                Some("Terminal mouse release could not be sent: input is closed".into());
            return true;
        }
        if bytes.len() > MAX_INPUT_BYTES || self.pending_input.len() >= MAX_INPUT_WITH_RELEASES {
            self.input_notice = Some("Terminal mouse release queue is full".into());
            return true;
        }
        self.pending_input.push_back(bytes.to_vec());
        self.flush_input();
        if self.writer.is_none() {
            self.input_notice =
                Some("Terminal mouse release could not be sent: input is closed".into());
            return true;
        }
        false
    }

    fn write_terminal_key(&mut self, bytes: &[u8]) -> bool {
        self.write_terminal_key_in_epoch(self.keyboard_rejection_epoch, bytes)
    }

    fn block_outer_keyboard(&mut self) {
        self.keyboard_rejection_epoch = self.keyboard_rejection_epoch.wrapping_add(1);
    }

    fn keyboard_input_paused(&self, keyboard_epoch: u64) -> bool {
        self.keyboard_backpressured || self.keyboard_recovery_epoch != keyboard_epoch
    }

    fn write_terminal_key_in_epoch(&mut self, keyboard_epoch: u64, bytes: &[u8]) -> bool {
        let previously_paused = self.keyboard_input_paused(keyboard_epoch);
        if previously_paused && bytes != b"\x03" {
            return true;
        }
        if self.try_write_keyboard(keyboard_epoch, bytes) {
            self.follow_live() || previously_paused
        } else {
            true
        }
    }

    fn try_write_keyboard(&mut self, keyboard_epoch: u64, bytes: &[u8]) -> bool {
        match self.send_user_input(bytes) {
            Ok(()) => {
                if bytes == b"\x03" {
                    self.keyboard_backpressured = false;
                    self.keyboard_recovery_epoch = keyboard_epoch;
                }
                true
            }
            Err(error) => {
                if is_write_limit(&error) {
                    self.keyboard_backpressured = true;
                }
                false
            }
        }
    }

    fn paste_submission_blocked(&self) -> bool {
        self.paste_rejection_epoch != self.paste_recovery_epoch
    }

    fn recover_paste(&mut self, epoch: u64) -> bool {
        self.recover_paste_in_epoch(epoch, self.keyboard_rejection_epoch)
    }

    fn recover_paste_in_epoch(&mut self, epoch: u64, keyboard_epoch: u64) -> bool {
        if self.try_write_keyboard(keyboard_epoch, b"\x03") {
            self.follow_live();
            self.paste_recovery_epoch = epoch;
        }
        self.input_notice = self
            .paste_submission_blocked()
            .then(|| PASTE_RETRY_NOTICE.into());
        true
    }

    #[cfg(test)]
    fn write_guarded_submission(&mut self, epoch: u64, bytes: &[u8]) -> bool {
        self.write_guarded_submission_in_epoch(epoch, self.keyboard_rejection_epoch, bytes)
    }

    fn write_guarded_submission_in_epoch(
        &mut self,
        epoch: u64,
        keyboard_epoch: u64,
        bytes: &[u8],
    ) -> bool {
        if self.paste_recovery_epoch != epoch {
            self.input_notice = Some(PASTE_RETRY_NOTICE.into());
            return true;
        }
        self.write_terminal_key_in_epoch(keyboard_epoch, bytes)
    }

    fn block_paste_submission(&mut self) {
        self.paste_rejection_epoch = self.paste_rejection_epoch.wrapping_add(1);
        self.input_notice = Some(PASTE_RETRY_NOTICE.into());
    }

    fn bracketed_paste(&self) -> bool {
        self.term
            .mode()
            .contains(alacritty_terminal::term::TermMode::BRACKETED_PASTE)
    }

    fn paste_clipboard(
        &mut self,
        snapshot: Result<Option<String>, terminal_paste::PasteError>,
        rejection_epoch: u64,
    ) -> bool {
        self.paste_read(snapshot, rejection_epoch, CLIPBOARD_EMPTY_NOTICE)
    }

    /// Paste what a read returned; `empty` names the source that had nothing.
    fn paste_read(
        &mut self,
        snapshot: Result<Option<String>, terminal_paste::PasteError>,
        rejection_epoch: u64,
        empty: &str,
    ) -> bool {
        if self.keyboard_backpressured {
            return false;
        }
        self.input_notice = match snapshot {
            Ok(Some(text)) if !text.is_empty() => match self.paste(&text) {
                Ok(()) => {
                    self.follow_live();
                    self.paste_recovery_epoch = rejection_epoch;
                    self.input_notice = self
                        .paste_submission_blocked()
                        .then(|| PASTE_RETRY_NOTICE.into());
                    return true;
                }
                Err(error) => Some(error),
            },
            // Nothing was pasted: say so, or the key press looks dead.
            Ok(_) => Some(empty.into()),
            Err(error) => Some(error.to_string()),
        };
        false
    }

    fn follow_live(&mut self) -> bool {
        self.scrollback(Scroll::Bottom)
    }

    fn set_scrollback(&mut self, limit: dynamic_panes::scrollback::Limit) -> bool {
        let changed =
            dynamic_panes::scrollback::apply(&mut self.term, &mut self.terminal_config, limit);
        if changed {
            self.terminal_revision = self.terminal_revision.wrapping_add(1);
        }
        changed
    }

    fn clear_scrollback(&mut self) -> bool {
        let changed = dynamic_panes::scrollback::clear(&mut self.term);
        if changed {
            self.terminal_revision = self.terminal_revision.wrapping_add(1);
        }
        changed
    }

    fn scrollback_key(&self, key: Key, state: Shortcut) -> Option<i32> {
        use alacritty_terminal::term::TermMode;
        let modifiers = Shortcut::Meta | Shortcut::Ctrl | Shortcut::Alt | Shortcut::Shift;
        if state & modifiers != Shortcut::Shift || self.term.mode().contains(TermMode::ALT_SCREEN) {
            return None;
        }
        let page = i32::from(self.geometry.actual.rows.saturating_sub(1)).max(1);
        let delta = match key {
            Key::PageUp => page,
            Key::PageDown => -page,
            _ => return None,
        };
        Some(delta)
    }

    fn can_return_live(&self) -> bool {
        self.term.grid().display_offset() != 0
            && !self
                .term
                .mode()
                .contains(alacritty_terminal::term::TermMode::ALT_SCREEN)
    }

    fn scrollback(&mut self, scroll: Scroll) -> bool {
        terminal_selection::scroll(&mut self.term, scroll)
    }

    fn finish_copy(
        &mut self,
        selection: Result<Option<String>, terminal_selection::CopyError>,
    ) -> Option<String> {
        use terminal_selection::CopyError;
        match selection {
            Ok(text) => {
                self.input_notice = None;
                text
            }
            Err(error) => {
                self.input_notice = Some(
                    match error {
                        CopyError::HiddenText => "Selection contains hidden text",
                        CopyError::NullCharacter => "Selection contains invalid clipboard text",
                        CopyError::TooLarge => "Selection is too large to copy",
                        CopyError::UnavailableText => "Selection text is unavailable",
                    }
                    .into(),
                );
                None
            }
        }
    }

    fn paste(&mut self, text: &str) -> Result<(), String> {
        if self.keyboard_backpressured {
            return Err(KEYBOARD_BACKPRESSURE_NOTICE.into());
        }
        self.observe_child_exit();
        if self.input_stop.is_stopped() {
            self.discard_input();
        }
        if self.failure.is_some() || self.writer.is_none() {
            return Err("Terminal input is unavailable".into());
        }
        let bracketed = self.bracketed_paste();
        let available = MAX_INPUT_CHUNKS.saturating_sub(self.pending_input.len());
        let chunks = terminal_paste::encode(text, bracketed, available)
            .map_err(|error| error.to_string())?;
        self.pending_input.extend(chunks);
        self.flush_input();
        if self.failure.is_some() || self.writer.is_none() {
            return Err("Terminal input is unavailable".into());
        }
        Ok(())
    }
    fn flush_input(&mut self) {
        if self.input_stop.is_stopped() {
            self.discard_input();
            return;
        }
        let Some(writer) = &self.writer else {
            return;
        };
        while let Some(bytes) = self.pending_input.pop_front() {
            match writer.try_send(bytes) {
                Ok(()) => {}
                Err(TrySendError::Full(bytes)) => {
                    self.pending_input.push_front(bytes);
                    break;
                }
                Err(TrySendError::Disconnected(_)) => {
                    if !self.input_stop.is_stopped() {
                        self.failure = Some("Terminal writer stopped; input was not sent".into());
                    }
                    self.discard_input();
                    break;
                }
            }
        }
    }
    fn status_label(&self) -> String {
        let viewport = self.can_return_live().then(|| {
            let rows = self.term.grid().display_offset();
            let unit = if rows == 1 { "row" } else { "rows" };
            format!("Scrollback · {rows} {unit} above live")
        });
        let status = if self.user_stop_requested {
            let status = match self.retirement() {
                TerminalRetirement::OpenOrPending if self.stop_output_deadline.is_some() => {
                    COLLECTING_STOP_OUTPUT
                }
                TerminalRetirement::OpenOrPending => "Stopping terminal…",
                TerminalRetirement::Confirmed => "Stopped · Start console to open a terminal",
                TerminalRetirement::Unconfirmed => "Terminal stop could not be confirmed",
            };
            Some(status.to_owned())
        } else {
            match &self.exit_status {
                Some(Ok(status)) => Some(status.to_string()),
                Some(Err(error)) => Some(format!("Shell exit status unavailable: {error}")),
                None if self.connection_closed => Some("Terminal connection closed".into()),
                None => None,
            }
        };
        let label = [
            viewport.as_deref(),
            status.as_deref(),
            self.failure.as_deref(),
            self.input_notice.as_deref(),
            // A program's copy takes the notice slot; a paste it blocked must
            // still say why Enter does nothing.
            (self.paste_submission_blocked()
                && self.input_notice.as_deref().is_some_and(program_copy::is_notice))
            .then_some(PASTE_RETRY_NOTICE),
            self.keyboard_input_paused(self.keyboard_rejection_epoch)
                .then_some(KEYBOARD_BACKPRESSURE_NOTICE),
            self.retry_waiting_for_output()
                .then_some(COLLECTING_EXIT_OUTPUT),
            (!self.retry_waiting_for_output()
                && self.has_exit_tail()
                && !self.retirement_output_incomplete)
                .then_some("Final output may be incomplete"),
            self.retirement_output_incomplete
                .then_some("Previous terminal output may be incomplete"),
            (self.retirement() == TerminalRetirement::Unconfirmed).then_some(
                "Cleanup unconfirmed. Close this pane and open a new console to continue.",
            ),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
        match &self.geometry.error {
            Some(error) if label.is_empty() => error.clone(),
            Some(error) => format!("{label} · {error}"),
            None => label,
        }
    }

    fn rows(&self) -> Vec<String> {
        let mut rows = vec![String::new(); self.geometry.actual.rows as usize];
        for cell in self.term.renderable_content().display_iter {
            let row = cell.point.line.0;
            if row >= 0 && (row as usize) < rows.len() {
                rows[row as usize].push(cell.c);
            }
        }
        rows
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum TerminalRetirement {
    OpenOrPending,
    Confirmed,
    Unconfirmed,
}

const SESSION_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);
const IO_SHUTDOWN_GRACE: Duration = Duration::from_millis(500);
const COLLECTING_STOP_OUTPUT: &str = "Stopping terminal · collecting final output…";
const COLLECTING_EXIT_OUTPUT: &str = "Collecting final output…";

struct SessionCleanup {
    finished: Receiver<()>,
    state: Arc<AtomicU8>,
}

impl SessionCleanup {
    fn is_pending(&self) -> bool {
        self.state.load(Ordering::Acquire) == 0
    }

    fn is_unconfirmed(&self) -> bool {
        self.state.load(Ordering::Acquire) >= 2
    }

    fn wait(self, deadline: Instant) {
        if self.is_pending()
            && self
                .finished
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .is_err()
        {
            if self
                .state
                .compare_exchange(0, 3, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                eprintln!("Terminal experiment cleanup was not confirmed before the deadline");
            }
        }
    }
}

struct CleanupJob {
    child: ChildObserver,
    exit_status: Option<ChildExit>,
    reader_finished: Receiver<()>,
    writer_finished: Receiver<()>,
    master: Option<Box<dyn MasterPty + Send>>,
    admission: Option<terminal_admission::Lease>,
    state: Arc<AtomicU8>,
    deadline: Instant,
    collect_final_output: bool,
}

impl CleanupJob {
    fn run(self) {
        let io_deadline = self.deadline.min(Instant::now() + IO_SHUTDOWN_GRACE);
        // A collecting terminal must receive HUP immediately so its final
        // output can be parsed while the owned child exits.
        // Windows: the reader only ends once the pseudoconsole closes (it keeps
        // draining until then), and that happens when the master drops below,
        // so waiting for it here would only spend the grace period.
        let reader_stopped = cfg!(unix)
            && !self.collect_final_output
            && self
                .reader_finished
                .recv_timeout(io_deadline.saturating_duration_since(Instant::now()))
                .is_ok();
        let writer_stopped = !self.collect_final_output
            && self
                .writer_finished
                .recv_timeout(io_deadline.saturating_duration_since(Instant::now()))
                .is_ok();
        // Keep the terminal attached during the shell's brief hangup grace
        // so an interactive shell can forward HUP to its job table. Release
        // the master before any direct-child KILL escalation.
        let result = self
            .child
            .close(self.exit_status, self.deadline, self.master);
        if let Err(error) = &result {
            eprintln!("Terminal experiment cleanup: {error}");
        }

        // A worker can take longer than the initial I/O grace period and
        // still exit after the owned child closes. Retain the same shared
        // deadline while checking for that completion.
        let reader_stopped = reader_stopped
            || self
                .reader_finished
                .recv_timeout(self.deadline.saturating_duration_since(Instant::now()))
                .is_ok();
        let writer_stopped = writer_stopped
            || self
                .writer_finished
                .recv_timeout(self.deadline.saturating_duration_since(Instant::now()))
                .is_ok();
        let io_stopped = reader_stopped && writer_stopped;
        if !io_stopped {
            eprintln!("Terminal experiment cleanup: I/O workers did not stop in time");
        }
        drop(self.admission);
        self.state.store(
            if io_stopped && result.is_ok() { 1 } else { 2 },
            Ordering::Release,
        );
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.shutdown(|work| thread::Builder::new().spawn(work).map(|_| ()));
    }
}

impl Session {
    fn shutdown(&mut self, spawn_cleanup: impl FnOnce(Box<dyn FnOnce() + Send>) -> io::Result<()>) {
        let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        self.finish_stop_output();
        if let Some(cleanup) = self.start_cleanup(deadline, spawn_cleanup) {
            cleanup.wait(deadline);
        }
    }

    fn retirement(&self) -> TerminalRetirement {
        if self.stop_output_deadline.is_some() {
            return TerminalRetirement::OpenOrPending;
        }
        match self.cleanup_state.load(Ordering::Acquire) {
            0 => TerminalRetirement::OpenOrPending,
            1 => TerminalRetirement::Confirmed,
            _ => TerminalRetirement::Unconfirmed,
        }
    }

    fn can_stop(&self) -> bool {
        !self.user_stop_requested
            && self.exit_status.is_none()
            && self.child.as_ref().is_some_and(|child| {
                // Transport failure can occur while the waitable child is
                // still alive. The observer retains authority over its PID.
                child.pid.try_lock().is_ok_and(|pid| pid.is_some())
            })
    }

    fn stop_preserving_output(&mut self, deadline: Instant) -> Option<SessionCleanup> {
        self.observe_child_exit();
        if !self.can_stop() {
            return None;
        }
        self.user_stop_requested = true;
        if self.output.is_some() || self.has_synchronized_output() {
            self.stop_output_deadline = Some(deadline.min(Instant::now() + IO_SHUTDOWN_GRACE));
        }
        self.start_cleanup(deadline, |work| {
            thread::Builder::new().spawn(work).map(|_| ())
        })
    }

    fn update_stop_output(&mut self) -> bool {
        if self.stop_output_deadline.is_some_and(|deadline| {
            // PTY EOF can arrive while DEC synchronized output still holds
            // the final frame. The guarded parser timeout will replay it.
            (self.output.is_none() && !self.has_synchronized_output()) || Instant::now() >= deadline
        }) {
            self.finish_stop_output();
            return true;
        }
        false
    }

    fn finish_stop_output(&mut self) {
        if self.stop_output_deadline.take().is_some() {
            self.retirement_output_incomplete |= self.output.is_some()
                || self.has_synchronized_output()
                || !self.reader_eof.load(Ordering::Acquire);
            self.output.take();
            self.reader_shutdown.take();
        }
    }

    fn has_synchronized_output(&self) -> bool {
        self.parser.sync_timeout().sync_timeout().is_some()
    }

    fn has_exit_tail(&self) -> bool {
        !self.user_stop_requested
            && !self.output_limit_failed
            && matches!(self.exit_status, Some(Ok(_)))
            && (self.output.is_some() || self.has_synchronized_output())
    }

    fn update_exit_output(&mut self) -> bool {
        if self
            .exit_output_deadline
            .is_some_and(|deadline| !self.has_exit_tail() || Instant::now() >= deadline)
        {
            self.exit_output_deadline = None;
            return true;
        }
        false
    }

    fn retry_waiting_for_output(&self) -> bool {
        self.exit_output_deadline.is_some()
            || (!self.user_stop_requested
                && !self.output_limit_failed
                && !matches!(self.exit_status, Some(Ok(_)))
                && self.connection_closed
                && self.has_synchronized_output())
    }

    fn can_retry(&self) -> bool {
        !self.retry_waiting_for_output()
            && (self.exit_status.is_some() || self.connection_closed || self.failure.is_some())
    }

    fn retire_for_retry(
        &mut self,
        deadline: Instant,
    ) -> Result<Option<SessionCleanup>, &'static str> {
        // Retry may still be deferred for output, but accepted input for the
        // failed/exited terminal must never flush during this refresh.
        self.discard_input();
        self.receive();
        if self.retry_waiting_for_output() {
            return Err(COLLECTING_EXIT_OUTPUT);
        }
        // Keep the grid captured so far. The bounded receive pass may not
        // reach EOF, so mark any unread tail we are about to abandon.
        self.retirement_output_incomplete |=
            (self.output.is_some() && !self.connection_closed) || self.has_synchronized_output();
        Ok(self.begin_shutdown(deadline))
    }

    fn begin_shutdown(&mut self, deadline: Instant) -> Option<SessionCleanup> {
        self.finish_stop_output();
        self.exit_output_deadline = None;
        self.start_cleanup(deadline, |work| {
            thread::Builder::new().spawn(work).map(|_| ())
        })
    }

    fn start_cleanup(
        &mut self,
        deadline: Instant,
        spawn_cleanup: impl FnOnce(Box<dyn FnOnce() + Send>) -> io::Result<()>,
    ) -> Option<SessionCleanup> {
        if self.cleanup.is_some() {
            return self.cleanup.take();
        }
        let child = self.child.take()?;
        let collect_final_output = self.stop_output_deadline.is_some();
        if !collect_final_output {
            self.reader_shutdown.take();
            self.output.take();
        }
        self.discard_input();
        let job = CleanupJob {
            child,
            exit_status: self.exit_status.clone(),
            reader_finished: self.reader_finished.take().expect("started reader"),
            writer_finished: self.writer_finished.take().expect("started writer"),
            master: self.master.take(),
            admission: self.admission.take(),
            state: self.cleanup_state.clone(),
            deadline,
            collect_final_output,
        };
        let (owner, incoming) = mpsc::sync_channel::<CleanupJob>(1);
        let (done, finished) = mpsc::sync_channel(1);
        let spawned = spawn_cleanup(Box::new(move || {
            if let Ok(job) = incoming.recv() {
                job.run();
                let _ = done.try_send(());
                app::awake();
            }
        }));
        if let Err(error) = spawned {
            eprintln!("Terminal experiment cleanup worker could not start: {error}");
            job.run();
            return None;
        }
        if let Err(mpsc::SendError(job)) = owner.send(job) {
            job.run();
            return None;
        }
        Some(SessionCleanup {
            finished,
            state: self.cleanup_state.clone(),
        })
    }
}
#[derive(Clone)]
struct ReaderSurface {
    display: TextDisplay,
    text: TextBuffer,
    styles: TextBuffer,
    wrap: Rc<RefCell<ReaderWrap>>,
}

/// The reader's display never wraps (a code block keeps its lines whole and a
/// horizontal scroll bar reaches the long ones); the prose is broken at the
/// viewport width by `markdown::wrap_prose`, which only turns spaces into
/// newlines, so every offset stays exact. This keeps what the renderer wrote
/// (the display's buffer holds the broken copy) and what is needed to break it
/// again when the panel is resized.
struct ReaderWrap {
    text: String,
    styles: String,
    /// Viewport width in pixels that `text` was last broken for; 0 until known.
    width: i32,
    /// Font and size of each style letter, from `A`.
    faces: Vec<(Font, i32)>,
    advances: HashMap<(u8, char), f32>,
}

impl ReaderWrap {
    fn broken(&mut self) -> String {
        if self.width <= 0 {
            return self.text.clone();
        }
        let previous = (draw::font(), draw::size());
        let (faces, advances) = (&self.faces, &mut self.advances);
        let broken = markdown::wrap_prose(&self.text, &self.styles, self.width as f32, &mut |ch, style| {
            *advances.entry((style, ch)).or_insert_with(|| {
                let (font, size) = faces
                    .get(usize::from(style.wrapping_sub(b'A')))
                    .or(faces.first())
                    .copied()
                    .unwrap_or((Font::Helvetica, READER_BODY_SIZE));
                draw::set_font(font, size);
                draw::width(ch.encode_utf8(&mut [0; 4])) as f32
            })
        });
        if previous.1 > 0 {
            draw::set_font(previous.0, previous.1);
        }
        broken
    }
}

/// The byte offset where line `line` (1-based) starts.
fn line_offset(text: &str, line: i32) -> usize {
    let mut offset = 0;
    for _ in 1..line.max(1) {
        match text[offset..].find('\n') {
            Some(at) => offset += at + 1,
            None => break,
        }
    }
    offset
}

/// The 1-based line that holds byte `offset`.
fn line_of(text: &str, offset: usize) -> i32 {
    1 + text.as_bytes()[..offset.min(text.len())].iter().filter(|b| **b == b'\n').count() as i32
}

/// Show `text` with its `styles` (the same length), broken for the current width.
fn put_reader_text(reader: &mut ReaderSurface, text: String, styles: String) {
    let broken = {
        let mut wrap = reader.wrap.borrow_mut();
        wrap.text = text;
        wrap.styles = styles;
        wrap.broken()
    };
    let styles = reader.wrap.borrow().styles.clone();
    reader.styles.set_text(&styles);
    reader.text.set_text(&broken);
    reader.display.scroll(0, 0);
}

/// Break the prose again for a viewport of `width` pixels, keeping the first
/// visible line in view and dropping nothing else.
pub(crate) fn rewrap_reader(reader: &mut ReaderSurface, width: i32) {
    let (broken, shown) = {
        let mut wrap = reader.wrap.borrow_mut();
        if wrap.width == width {
            return;
        }
        wrap.width = width;
        (wrap.broken(), reader.text.text())
    };
    if broken == shown {
        return;
    }
    let top = line_offset(&shown, reader.display.get_absolute_top_line_number());
    let line = line_of(&broken, top);
    reader.text.set_text(&broken);
    reader.display.scroll(line, 0);
}

/// The text as rendered, before any soft break (what find searches).
pub(crate) fn reader_logical_text(reader: &ReaderSurface) -> String {
    reader.wrap.borrow().text.clone()
}
const READER_MONO_SIZE: i32 = 13;
const READER_BODY_SIZE: i32 = 15;
const READER_TABLE_HEAD_SIZE: i32 = 13;
/// The unused style that sets the reader's line pitch (about 25 px).
const READER_LINE_PITCH_SIZE: i32 = 20;

#[cfg(feature = "plant-link-check")]
fn configure_reader_table_width(
    demo: &mut link_demo::LinkDemo,
    surface: &ReaderSurface,
    minimum_widget_width: i32,
) {
    let previous = (draw::font(), draw::size());
    let fonts = [Font::Courier, Font::CourierBold, Font::CourierItalic];
    let glyph_widths = fonts.map(|font| {
        draw::set_font(font, READER_MONO_SIZE);
        draw::width("M")
    });
    // The table look sets its columns in the body faces: measure them here, on
    // the interface thread, for the renderer that runs elsewhere.
    let faces = [
        (theme::fonts::chrome_font(), READER_BODY_SIZE),
        (theme::fonts::chrome_bold_font(), READER_BODY_SIZE),
        (theme::fonts::chrome_bold_font(), READER_TABLE_HEAD_SIZE),
    ]
    .map(|(font, size)| {
        draw::set_font(font, size);
        let mut widths = [0.0_f32; 95];
        for (width, ch) in widths.iter_mut().zip(' '..='~') {
            *width = draw::width(&ch.to_string()) as f32;
        }
        widths
    });
    markdown::install_table_metrics(markdown::TableMetrics::new(faces, glyph_widths[0] as f32));
    if previous.1 > 0 {
        draw::set_font(previous.0, previous.1);
    }
    let scrollbar = surface.display.scrollbar_size();
    let scrollbar = if scrollbar > 0 {
        scrollbar
    } else {
        app::scrollbar_size()
    };
    let glyph_width = if glyph_widths
        .iter()
        .all(|width| width.is_finite() && *width > 0.0)
    {
        glyph_widths.into_iter().fold(0.0_f64, f64::max)
    } else {
        0.0
    };
    demo.set_table_columns(markdown::reader_table_columns(
        minimum_widget_width,
        scrollbar,
        glyph_width,
    ));
}

fn reader_surface() -> ReaderSurface {
    let mut reader_display = TextDisplay::default();
    let text_buffer = TextBuffer::default();
    let style_buffer = TextBuffer::default();
    reader_display.set_buffer(text_buffer.clone());
    // The interface's own sans font (the same one the chrome uses), one body
    // size and a heading scale as in the reference's document inspector. The
    // FLTK's text display gives every line the height of its tallest style, so
    // the line pitch is set once here, by the last (unused) entry, to the
    // reference's 25 px; headings differ by weight and colour and stay under it.
    // The style letters are the ones `markdown.rs` writes: A body, B section
    // heading, C code, D muted, E bold, F italic, G link, H..K code variants,
    // L title, M sub-heading, N field label, P code block, Q table header row, R table body row.
    let sans = theme::fonts::chrome_font();
    let sans_bold = theme::fonts::chrome_bold_font();
    let entry = |color: fltk::enums::Color, font: Font, size: i32| StyleTableEntryExt {
        color,
        font,
        size,
        attr: TextAttr::None,
        bgcolor: theme::Role::Reader.color(),
    };
    // A fenced code block is a block surface: monospace on the window fill, the
    // fill running to the end of each line.
    let code_block = StyleTableEntryExt {
        attr: TextAttr::BgColorExt,
        bgcolor: theme::Role::Window.color(),
        ..entry(theme::Role::Text.color(), Font::Courier, READER_MONO_SIZE)
    };
    let entries = vec![
            entry(theme::Role::Text.color(), sans, READER_BODY_SIZE),
            entry(theme::Role::Text.color(), sans_bold, 17),
            entry(theme::Role::Text.color(), Font::Courier, READER_MONO_SIZE),
            entry(theme::Role::Muted.color(), sans, 13),
            entry(theme::Role::Text.color(), sans_bold, READER_BODY_SIZE),
            entry(theme::Role::Text.color(), theme::fonts::chrome_italic_font(), READER_BODY_SIZE),
            entry(theme::Role::Link.color(), sans, READER_BODY_SIZE),
            entry(theme::Role::Text.color(), Font::Courier, READER_MONO_SIZE),
            entry(theme::Role::Text.color(), Font::CourierBold, READER_MONO_SIZE),
            entry(theme::Role::Link.color(), Font::Courier, READER_MONO_SIZE),
            entry(theme::Role::Text.color(), Font::CourierItalic, READER_MONO_SIZE),
            entry(theme::Role::Text.color(), sans_bold, 18),
            entry(theme::Role::Text.color(), sans_bold, 16),
            entry(theme::Role::Muted.color(), sans_bold, 13),
            // Unused: its height is the line pitch of the whole display.
            entry(theme::Role::Text.color(), sans, READER_LINE_PITCH_SIZE),
            // P: the text of a fenced code block.
            code_block,
            // Q: a table's header row, bold and muted; R: a table's body row.
            entry(theme::Role::Muted.color(), sans_bold, READER_TABLE_HEAD_SIZE),
            entry(theme::Role::Text.color(), sans, READER_BODY_SIZE),
        ];
    let faces = entries.iter().map(|entry| (entry.font, entry.size)).collect();
    reader_display.set_highlight_data_ext(style_buffer.clone(), entries);
    reader_display.set_frame(fltk::enums::FrameType::FlatBox);
    reader_display.set_color(theme::Role::Sidebar.color());
    reader_display.set_selection_color(theme::Role::SelectionBackground.color());
    reader_display.set_text_color(theme::Role::Text.color());
    reader_display.set_text_font(sans);
    reader_display.set_text_size(READER_BODY_SIZE);
    reader_display.wrap_mode(WrapMode::None, 0);
    theme::style_display_scrollbars(&reader_display, theme::Role::Sidebar);
    ReaderSurface {
        display: reader_display,
        text: text_buffer,
        styles: style_buffer,
        wrap: Rc::new(RefCell::new(ReaderWrap {
            text: String::new(),
            styles: String::new(),
            width: 0,
            faces,
            advances: HashMap::new(),
        })),
    }
}
fn set_reader_text(reader: &mut ReaderSurface, text: &str) {
    let safe = text.replace('\0', "�");
    let styles = "A".repeat(safe.len());
    put_reader_text(reader, safe, styles);
}
fn capture_fixture_hotkey(window: &Window) -> bool {
    if app::event_key() != Key::F12 {
        return false;
    }
    let Some(directory) = std::env::var_os("CYPRESS_TERMINAL_FIXTURE_CAPTURE_DIR") else {
        return false;
    };
    match capture::capture_window(&mut window.clone(), std::path::Path::new(&directory)) {
        Ok(path) => eprintln!("Private fixture capture saved: {}", path.display()),
        Err(error) => eprintln!("Fixture capture failed: {error}"),
    }
    true
}
#[cfg(feature = "plant-link-check")]
fn show_reader_update(reader: &mut ReaderSurface, update: &link_demo::ReaderUpdate) {
    if update.preserve_view {
        return;
    }
    let safe = update.text.replace('\0', "�");
    let styles = update
        .styles
        .as_ref()
        .filter(|styles| styles.len() == safe.len())
        .cloned()
        // Raw source (no styles of its own) reads as code: the terminal's face.
        .unwrap_or_else(|| (if update.source_mode { "C" } else { "A" }).repeat(safe.len()));
    put_reader_text(reader, safe, styles);
    if let Some(position) = update.focus_byte {
        focus_reader_position(&mut reader.display, position);
    }
}
#[cfg(feature = "plant-link-check")]
fn focus_reader_position(display: &mut TextDisplay, position: i32) {
    display.set_insert_position(position);
    display.show_insert_position();
}

#[cfg(feature = "plant-link-check")]
fn set_reader_link_error(status: &mut Frame, error: &str) {
    let mut reason = error
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch });
    let mut visible: String = reason.by_ref().take(38).collect();
    if reason.next().is_some() {
        visible.push('…');
    }
    status.set_label(&format!("LINK UNAVAILABLE\n{visible}"));
    status.set_tooltip(error);
}

#[cfg(feature = "plant-link-check")]
fn reader_link_at(
    display: &TextDisplay,
    text: &TextBuffer,
    demo: &link_demo::LinkDemo,
    x: i32,
    y: i32,
) -> Option<link_demo::LinkHit> {
    demo.link_at(reader_text_position(display, text, x, y)?)
}

/// Whether a plain press at `position` falls outside the reader's selection.
/// The reader's handler runs before FLTK's (its right press moves the copy
/// epoch before FLTK's menu copies), so FLTK has not yet cleared a selection
/// the press is outside of; a press inside one starts FLTK's drag and keeps it.
#[cfg(feature = "plant-link-check")]
fn press_outside_selection(text: &TextBuffer, position: usize) -> bool {
    text.selection_position()
        .is_none_or(|(start, end)| !(start as usize..end as usize).contains(&position))
}

#[cfg(feature = "plant-link-check")]
fn reader_text_position(display: &TextDisplay, text: &TextBuffer, x: i32, y: i32) -> Option<usize> {
    use fltk::text::PositionType::Character;

    // Reserve the right scrollbar gutter even when the document fits.
    let scrollbar = display.scrollbar_size();
    let scrollbar = if scrollbar > 0 {
        scrollbar
    } else {
        app::scrollbar_size()
    };
    if x < display.x()
        || x >= display.x() + display.w() - scrollbar
        || y < display.y()
        || y >= display.y() + display.h() - 1
    {
        return None;
    }
    let mut position = display.xy_to_position(x, y, Character);
    if !(0..text.length()).contains(&position) {
        return None;
    }
    let (left, top) = display.position_to_xy(position);
    let (pointer_row, _) = display.xy_to_rowcol(x, y, Character);
    let (text_row, _) = display.xy_to_rowcol(left, top, Character);
    if y < top || pointer_row != text_row || (left, top) == (0, 0) {
        return None;
    }
    // FLTK can return the insertion point after a character for its right
    // half. Walk back to the prior UTF-8 character only on the same row.
    if x < left {
        if position == 0 {
            return None;
        }
        position -= 1;
        while text.byte_at(position) & 0xC0 == 0x80 {
            position -= 1;
        }
        let (previous_left, previous_top) = display.position_to_xy(position);
        if previous_top != top || x < previous_left {
            return None;
        }
    }
    let character = text.char_at(position)?;
    if character.is_whitespace() || character.is_control() {
        return None;
    }
    Some(position as usize)
}

#[cfg(feature = "plant-link-check")]
fn install_reader_link_handler(
    reader: &mut ReaderSurface,
    demo: Rc<RefCell<link_demo::LinkDemo>>,
    reader_active: Rc<Cell<bool>>,
    clipboard_paste: Rc<ClipboardPaste<usize>>,
    mut window: Window,
    activation: Rc<RefCell<Option<link_demo::LinkHit>>>,
) {
    let text = reader.text.clone();
    let mut press = None;
    // Runs before FLTK's handler, so the right press moves the copy epoch
    // before FLTK's menu copies.
    reader.display.super_handle_first(false);
    reader.display.handle(move |display, event| {
        terminal_paste::prepare_display_copy(event);
        let x = app::event_x();
        let y = app::event_y();
        let modifiers = Shortcut::Shift | Shortcut::Ctrl | Shortcut::Alt | Shortcut::Meta;
        let plain_left = || {
            app::event_button() == 1
                && !app::event_clicks()
                && !app::event_state().intersects(modifiers)
        };
        match event {
            Event::Push => {
                clipboard_paste.cancel_pastes();
                if !reader_active.replace(true) {
                    app::redraw();
                }
                press = None;
                if plain_left() {
                    press = reader_text_position(display, &text, x, y)
                        .filter(|&position| press_outside_selection(&text, position))
                        .and_then(|position| demo.borrow().link_at(position))
                        .map(|hit| (x, y, hit));
                }
            }
            Event::Released => {
                if let Some((start_x, start_y, hit)) = press.take() {
                    if plain_left()
                        && app::event_is_click()
                        && start_x.abs_diff(x) <= 3
                        && start_y.abs_diff(y) <= 3
                        && !text.selected()
                        && reader_link_at(display, &text, &demo.borrow(), x, y).as_ref()
                            == Some(&hit)
                    {
                        // Let FLTK finish native text selection and release
                        // handling before the main loop changes the reader.
                        *activation.borrow_mut() = Some(hit);
                    }
                }
            }
            Event::Enter | Event::Move => {
                if reader_link_at(display, &text, &demo.borrow(), x, y).is_some() {
                    window.set_cursor(fltk::enums::Cursor::Hand);
                    return true;
                }
                window.set_cursor(fltk::enums::Cursor::Default);
            }
            Event::Focus => {
                clipboard_paste.cancel_pastes();
                if !reader_active.replace(true) {
                    app::redraw();
                }
            }
            Event::KeyDown | Event::Drag | Event::MouseWheel | Event::Leave | Event::Unfocus => {
                press = None;
            }
            _ => {}
        }
        false
    });
}
fn fixture_link_at<T: EventListener>(
    term: &Term<T>,
    viewport: terminal_selection::Viewport,
    position: terminal_selection::CellPosition,
    real_mode: bool,
) -> Option<String> {
    hit_test::viewport_link_candidate(term, viewport, position)
        .and_then(|candidate| (real_mode || candidate.text == "ADR-034").then_some(candidate.text))
}

fn check_paste_input() -> Result<(), Box<dyn std::error::Error>> {
    let mut command = CommandBuilder::new("/bin/sh");
    command.args([
        "-c",
        r#"stty raw -echo
printf '\033[?2004hPASTE_READY\r\n'
set -- $(/bin/dd bs=1 count=4118 2>/dev/null | /usr/bin/cksum)
if [ "$1 $2" = "1167090860 4118" ]; then
    printf 'PASTE_ORDER_OK\r\n'
fi"#,
    ]);
    let mut session = Session::open_command(command)?;
    let deadline = Instant::now() + Duration::from_secs(8);
    while !session.rows().join("\n").contains("PASTE_READY") {
        session.receive();
        if Instant::now() >= deadline {
            return Err("paste input fixture did not become ready".into());
        }
        thread::sleep(Duration::from_millis(5));
    }

    // At most one chunk remains available. A rejected paste must not change
    // the queued bytes, send a prefix, or break the next valid input.
    session
        .pending_input
        .resize(MAX_INPUT_CHUNKS - 1, b"still queued".to_vec());
    let queued = session.pending_input.clone();
    let text = format!("{}界\nline", "x".repeat(MAX_INPUT_BYTES));
    if session.paste(&text).is_ok() || session.pending_input != queued || session.failure.is_some()
    {
        return Err("a rejected paste affected pending input".into());
    }
    session.pending_input.clear();
    session.write(b"B")?;
    // The raw shell checks the exact stream B, bracketed UTF-8 paste, then A.
    session.paste(&text)?;
    session.write(b"A")?;
    while !session.rows().join("\n").contains("PASTE_ORDER_OK") {
        session.receive();
        if Instant::now() >= deadline {
            return Err("bracketed PTY paste had unexpected content or order".into());
        }
        thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}

/// Windows self-check: one disposable ConPTY console must run a command and
/// report its output and success exit. The Unix check below also exercises
/// signals, saturation and descriptor cleanup, which have no Windows form here.
#[cfg(windows)]
fn self_check() -> Result<(), Box<dyn std::error::Error>> {
    let mut command = CommandBuilder::new("cmd.exe");
    command.args(["/Q", "/C", "echo CYPRESS_PTY_OK"]);
    let mut session = Session::open_command(command)?;
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        session.receive();
        let seen = session.rows().join("\n").contains("CYPRESS_PTY_OK");
        if seen && session.exit_status.is_some() {
            break;
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "console did not report its output and exit (output seen: {seen}, exit: {:?}, screen: {:?}, eof: {})",
                session.exit_status.as_ref().map(|status| status.is_ok()),
                session.rows().join("|").trim(),
                session.reader_eof.load(Ordering::Acquire)
            )
            .into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    if !matches!(&session.exit_status, Some(Ok(status)) if status.success()) {
        return Err("console exit was not a success".into());
    }
    println!("PASS: Windows ConPTY console ran a command, delivered its output and reported exit");
    Ok(())
}

#[cfg(unix)]
fn self_check() -> Result<(), Box<dyn std::error::Error>> {
    use std::time::{Duration, Instant};
    check_paste_input()?;
    let mut failed_writer = Session::open()?;
    let (sender, errors) = mpsc::sync_channel(1);
    failed_writer.writer_errors = errors;
    failed_writer
        .pending_input
        .push_back(b"must not be sent".to_vec());
    sender.send(io::Error::other("specific fixture failure"))?;
    failed_writer.receive();
    if failed_writer.failure.as_deref() != Some("Terminal input failed: specific fixture failure")
        || !failed_writer.pending_input.is_empty()
        || !failed_writer.input_stop.is_stopped()
    {
        return Err("writer failure did not preserve its diagnostic and discard input".into());
    }
    drop(failed_writer);
    let mut sessions: Vec<Session> = (0..4).map(|_| Session::open()).collect::<Result<_, _>>()?;
    // The failed launch must release its workers and leave running PTYs usable.
    let mut missing_shell = CommandBuilder::new("/dev/null/cypress-nonexistent-shell");
    missing_shell.arg("-i");
    if Session::open_command(missing_shell).is_ok() {
        return Err("unavailable shell unexpectedly started".into());
    }
    for (index, session) in sessions.iter_mut().enumerate() {
        session.write(format!("test -t 0 && printf 'PTY_%s\\n' {index}\n").as_bytes())?;
    }
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        for session in &mut sessions {
            session.receive();
        }
        if sessions
            .iter()
            .enumerate()
            .all(|(index, session)| session.rows().join("\n").contains(&format!("PTY_{index}")))
        {
            break;
        }
        if Instant::now() >= deadline {
            return Err("PTY output verification timed out".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    for (index, session) in sessions.iter().enumerate() {
        let output = session.rows().join("\n");
        for other in 0..4 {
            if other != index && output.contains(&format!("PTY_{other}")) {
                return Err("PTY outputs crossed sessions".into());
            }
        }
    }
    sessions[0].write(b"printf '\\r\\n %s-%s \\r\\n' ADR 034\n")?;
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        sessions[0].receive();
        let candidate = sessions[0]
            .term
            .renderable_content()
            .display_iter
            .filter(|cell| cell.c == 'A')
            .any(|cell| {
                hit_test::candidate_at(
                    &sessions[0].term,
                    cell.point.line.0,
                    cell.point.column.0,
                    sessions[0].geometry.actual.cols as usize,
                )
                .is_some_and(|candidate| candidate.text == "ADR-034")
            });
        if candidate {
            break;
        }
        if Instant::now() >= deadline {
            return Err("real PTY token hit test timed out".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    sessions[0].write(b"printf '\\033[?1049hALT_ONLY'\n")?;
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        sessions[0].receive();
        if sessions[0]
            .term
            .mode()
            .contains(alacritty_terminal::term::TermMode::ALT_SCREEN)
            && sessions[0].rows().join("\n").contains("ALT_ONLY")
        {
            break;
        }
        if Instant::now() >= deadline {
            return Err("alternate screen did not activate".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    sessions[0].write(b"printf '\\033[?1049l'\n")?;
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        sessions[0].receive();
        if !sessions[0]
            .term
            .mode()
            .contains(alacritty_terminal::term::TermMode::ALT_SCREEN)
        {
            break;
        }
        if Instant::now() >= deadline {
            return Err("alternate screen did not restore".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    if !sessions[0].rows().join("\n").contains("PTY_0") {
        return Err("primary screen contents were not restored".into());
    }
    // Ask for the cursor position from inside the real PTY. The raw read has
    // a finite timeout so the disposable child cannot wait indefinitely.
    sessions[0].write(b"stty raw -echo min 0 time 10; printf '\\033[H\\033[6n'; dd bs=1 count=6 2>/dev/null | od -An -tx1; stty sane; printf 'DSR_%s\\n' OK\n")?;
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        sessions[0].receive();
        let output = sessions[0].rows().join("\n");
        let normalized = output.split_whitespace().collect::<Vec<_>>().join(" ");
        if output.contains("DSR_OK") && normalized.contains("1b 5b 31 3b 31 52") {
            break;
        }
        if Instant::now() >= deadline {
            return Err("terminal cursor-position reply was not received".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    drop(sessions.remove(0));
    sessions[0].write(b"printf 'STILL_%s\\n' RUNNING\n")?;
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        sessions[0].receive();
        if sessions[0].rows().join("\n").contains("STILL_RUNNING") {
            break;
        }
        if Instant::now() >= deadline {
            return Err("remaining PTY stopped after another closed".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    // Close with an unsubmitted command. If closing injects a newline, this
    // unique marker would be created in the disposable shell's temporary cwd.
    let marker_name = format!(
        "cypress_no_submit_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    );
    let marker_path = std::env::temp_dir().join(&marker_name);
    if marker_path.exists() {
        return Err("unsubmitted-command marker already exists".into());
    }
    let mut unsubmitted = Session::open()?;
    unsubmitted.write(format!("touch {marker_name}").as_bytes())?;
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        unsubmitted.receive();
        if unsubmitted
            .rows()
            .iter()
            .any(|row| row.contains(&marker_name))
        {
            break;
        }
        if Instant::now() >= deadline {
            return Err("unsubmitted input did not reach the shell".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let unsubmitted_cleanup = unsubmitted.cleanup_state.clone();
    drop(unsubmitted);
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        match unsubmitted_cleanup.load(Ordering::Acquire) {
            1 => break,
            2 => return Err("unsubmitted session cleanup failed".into()),
            _ if Instant::now() >= deadline => {
                return Err("unsubmitted session cleanup remained pending".into())
            }
            _ => std::thread::sleep(Duration::from_millis(25)),
        }
    }
    if marker_path.exists() {
        return Err("closing submitted an unexecuted command".into());
    }

    let mut exited = Session::open()?;
    exited.write(b"yes X | head -c 131072; printf 'FINAL_OUTPUT_%s\\n' 37; exit 7\n")?;
    let deadline = Instant::now() + Duration::from_secs(8);
    while !exited.connection_closed || exited.exit_status.is_none() {
        exited.receive();
        if Instant::now() >= deadline {
            return Err("terminal closure was not reported".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    if !exited.rows().join("\n").contains("FINAL_OUTPUT_37")
        || !matches!(&exited.exit_status, Some(Ok(status)) if status.exit_code() == 7)
        || exited.write(b"unexpected input\n").is_ok()
    {
        return Err("closed terminal state or final output was incorrect".into());
    }
    drop(exited);

    // Closing every slave descriptor can produce EOF before the child exits.
    // Replace the shell with a short-lived executable so the test leaves no
    // background job and can observe the later exit through the same PID.
    let mut command = CommandBuilder::new("/bin/sh");
    command.set_controlling_tty(false);
    command.args(["-c", "exec 0<&- 1>&- 2>&-; exec /bin/sleep 2"]);
    let mut closed = Session::open_command(command)?;
    closed
        .pending_input
        .push_back(b"discard this input".to_vec());
    closed
        .replies
        .send_event(TerminalEvent::PtyWrite("discard this reply".into()));
    closed.failure = Some("Synthetic input failure".into());
    let closed_pid = closed
        .child
        .as_ref()
        .and_then(|child| *child.pid.lock().unwrap())
        .ok_or("EOF test child exited before the fixture obtained its PID")?;
    let deadline = Instant::now() + Duration::from_secs(8);
    while !closed.connection_closed {
        closed.receive();
        if Instant::now() >= deadline {
            return Err("terminal closure before child exit was not reported".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    if closed.exit_status.is_some()
        || !closed.pending_input.is_empty()
        || closed.writer.is_some()
        || !closed.replies.0.lock().unwrap().events.is_empty()
        || closed.status_label() != "Terminal connection closed · Synthetic input failure"
        || closed.write(b"unexpected input\n").is_ok()
    {
        return Err("closed PTY was not reported separately from child exit".into());
    }
    while closed.exit_status.is_none() {
        closed.receive();
        if Instant::now() >= deadline {
            return Err("child exit after terminal closure was not reported".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    if !matches!(&closed.exit_status, Some(Ok(status)) if status.exit_code() == 0)
        || closed.status_label() != "Success · Synthetic input failure"
    {
        return Err("child exit after terminal closure had the wrong status".into());
    }
    use rustix::process::{waitid, WaitId, WaitIdOptions};
    if !matches!(
        waitid(
            WaitId::Pid(closed_pid),
            WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG
        ),
        Err(rustix::io::Errno::CHILD)
    ) {
        return Err("child exit was reported before reaping".into());
    }
    let cleanup = closed.cleanup_state.clone();
    drop(closed);
    if cleanup.load(Ordering::Acquire) != 1 {
        return Err("child and I/O shutdown after terminal closure was not confirmed".into());
    }

    // The marker follows installation of the HUP ignore disposition. exec
    // preserves it and avoids creating another process that could outlive us.
    let mut command = CommandBuilder::new("/bin/sh");
    command.args([
        "-c",
        "trap '' HUP; printf 'HANGUP_IGNORED\\n'; exec /bin/sleep 10",
    ]);
    let mut stubborn = Session::open_command(command)?;
    let deadline = Instant::now() + Duration::from_secs(8);
    while !stubborn.rows().join("\n").contains("HANGUP_IGNORED") {
        stubborn.receive();
        if Instant::now() >= deadline {
            return Err("hangup fixture did not reach its ready state".into());
        }
        thread::sleep(Duration::from_millis(10));
    }
    let pid = stubborn
        .child
        .as_ref()
        .and_then(|child| *child.pid.lock().unwrap())
        .ok_or("hangup test child already exited")?;
    let started = Instant::now();
    stubborn.shutdown(|_| Err(io::Error::other("injected cleanup worker startup failure")));
    if stubborn.cleanup_state.load(Ordering::Acquire) != 1
        || started.elapsed() > Duration::from_secs(3)
        || !matches!(
            waitid(
                WaitId::Pid(pid),
                WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG
            ),
            Err(rustix::io::Errno::CHILD)
        )
    {
        return Err("HUP-ignoring child was not reaped after cleanup worker startup failed".into());
    }
    drop(stubborn);

    // A shell temporarily stops reading. Flooding its PTY must not block the
    // caller indefinitely, and saturation must become an explicit failure.
    let mut stalled = Session::open()?;
    stalled.write(b"stty raw -echo; printf 'SATURATION_%s\\n' READY; exec /bin/sleep 10\n")?;
    let deadline = Instant::now() + Duration::from_secs(8);
    while !stalled.rows().join("\n").contains("SATURATION_READY") {
        stalled.receive();
        if Instant::now() >= deadline {
            return Err("raw input saturation fixture did not become ready".into());
        }
        thread::sleep(Duration::from_millis(10));
    }
    let started = Instant::now();
    let block = vec![b'x'; MAX_INPUT_BYTES];
    let mut rejected = false;
    // The kernel's PTY buffer absorbs a host-dependent amount before the
    // writer blocks (about one chunk on macOS, several on Linux), so the bound
    // allows 64 KiB of it on top of the channel and the pending queue.
    for _ in 0..(MAX_INPUT_CHUNKS * 2 + 4 + 16) {
        if stalled.write(&block).is_err() {
            rejected = true;
            break;
        }
    }
    if !rejected || stalled.failure.is_none() || stalled.pending_input.len() > MAX_INPUT_CHUNKS {
        return Err("terminal input saturation was not reported within its bound".into());
    }
    if started.elapsed() > Duration::from_secs(2) {
        return Err("terminal input blocked the caller".into());
    }
    let cleanup = stalled.cleanup_state.clone();
    let closing = Instant::now();
    drop(stalled);
    if closing.elapsed() > Duration::from_secs(3) {
        return Err("terminal close exceeded its bound".into());
    }
    let cleanup_deadline = Instant::now() + Duration::from_secs(15);
    loop {
        match cleanup.load(Ordering::Acquire) {
            1 => break,
            2 => return Err("stalled session cleanup failed".into()),
            _ if Instant::now() >= cleanup_deadline => {
                return Err("stalled session cleanup remained pending".into())
            }
            _ => std::thread::sleep(Duration::from_millis(25)),
        }
    }
    // Let an active shell fill the output channel without consuming it. Close
    // must release the reader even if it is blocked by that backpressure.
    let mut flooding = Session::open()?;
    flooding.write(b"while :; do printf '0123456789abcdef0123456789abcdef\\n'; done\n")?;
    let deadline = Instant::now() + Duration::from_secs(3);
    while !flooding.output_backpressured.load(Ordering::Acquire) {
        if Instant::now() >= deadline {
            return Err("output test did not reach backpressure".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let cleanup = flooding.cleanup_state.clone();
    let closing = Instant::now();
    drop(flooding);
    if closing.elapsed() > Duration::from_secs(3) || cleanup.load(Ordering::Acquire) != 1 {
        return Err(
            "output-backpressured session did not finish cleanup within its deadline".into(),
        );
    }
    println!("PASS: independent PTYs, survival after failed shell launch, terminal token hit testing, alternate screen, cursor reply, bracketed paste bytes and FIFO ordering, unsubmitted-input safety, terminal closure and shell exit, exit after PTY EOF, KILL escalation, bounded input saturation, output-backpressure cleanup, and survival after another session closed");
    Ok(())
}
#[derive(Debug, PartialEq, Eq)]
enum StartupMode {
    Workspace,
    DynamicTrial {
        accessibility: bool,
    },
    TerminalFixture,
    TerminalCheck,
    DynamicCheck,
    #[cfg(feature = "plant-link-check")]
    PlantCheck,
    #[cfg(feature = "plant-link-check")]
    PlantFixture,
    Help,
    Version,
}

const STARTUP_HELP: &str = "CYPRESS Workspace (experimental)\n\
Run cypress-workspace with no arguments to open the registered workspace.\n\
  --dynamic-layout                 Dynamic trial; honors fixture selectors\n\
  --dynamic-layout-accessibility   Dynamic trial with native accessibility\n\
  --terminal-fixture               Fixed four-console shell fixture\n\
  --version                        Print the independent workspace version\n\
  --self-check                     Run disposable terminal checks\n\
  --dynamic-layout-self-check      Run disposable dynamic layout checks";

impl StartupMode {
    fn parse(
        flag: Option<std::ffi::OsString>,
        mut remaining: impl Iterator<Item = std::ffi::OsString>,
    ) -> io::Result<Self> {
        if remaining.next().is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected one launch option; see --help",
            ));
        }
        let Some(flag) = flag else {
            return Ok(Self::Workspace);
        };
        let mode = match flag.to_str() {
            Some("--dynamic-layout") => Self::DynamicTrial {
                accessibility: false,
            },
            Some("--dynamic-layout-accessibility") => Self::DynamicTrial {
                accessibility: true,
            },
            Some("--terminal-fixture") => Self::TerminalFixture,
            Some("--self-check") => Self::TerminalCheck,
            Some("--dynamic-layout-self-check") => Self::DynamicCheck,
            #[cfg(feature = "plant-link-check")]
            Some("--plant-link-check") => Self::PlantCheck,
            #[cfg(feature = "plant-link-check")]
            Some("--interactive-plant-link-check") => Self::PlantFixture,
            Some("--help" | "-h") => Self::Help,
            Some("--version" | "-V") => Self::Version,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("Unknown launch option {flag:?}; see --help"),
                ));
            }
        };
        Ok(mode)
    }
}

fn main() {
    // Before any thread starts: a Dock launch gets launchd's minimal PATH.
    login_path::adopt();
    // A command-line mode prints where it was run; a plain start has no
    // console, so a startup failure goes to a message box instead.
    #[cfg(windows)]
    let gui_start = std::env::args_os().len() <= 1;
    #[cfg(windows)]
    if gui_start {
        std::panic::set_hook(Box::new(|info| {
            winsys::message_box(
                "CYPRESS Workspace stopped",
                &format!("The workspace hit an internal error and must close.\n\n{info}"),
            );
        }));
    } else {
        winsys::attach_parent_console();
    }
    if let Err(error) = run_main() {
        #[cfg(windows)]
        if gui_start {
            winsys::message_box(
                "CYPRESS Workspace could not start",
                &error.to_string(),
            );
            std::process::exit(1);
        }
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run_main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let first = arguments.next();
    #[cfg(unix)]
    if first.as_deref() == Some(std::ffi::OsStr::new(dynamic_panes::EXEC_ARG)) {
        return Ok(dynamic_panes::exec_registered(arguments)?);
    }
    // Hidden stress-benchmark flags (see bench.rs); not part of the help text.
    if first.as_deref() == Some(std::ffi::OsStr::new("--bench-child")) {
        let kind = arguments.next().unwrap_or_default().to_string_lossy().into_owned();
        let seed = arguments
            .next()
            .and_then(|seed| seed.to_string_lossy().parse().ok())
            .unwrap_or(1);
        std::process::exit(bench::child_main(&kind, seed));
    }
    if first.as_deref() == Some(std::ffi::OsStr::new("--bench-decoy")) {
        std::process::exit(bench::decoy_main());
    }
    let bench_requested = first.as_deref() == Some(std::ffi::OsStr::new("--bench"));
    let first = if bench_requested {
        let options = bench::parse(arguments.by_ref()).map_err(io::Error::other)?;
        bench::install(options);
        // The benchmark runs the dynamic trial with synthetic projects.
        std::env::set_var("CYPRESS_DYNAMIC_INSPECTOR_FIXTURE", "1");
        Some(std::ffi::OsString::from("--dynamic-layout"))
    } else {
        first
    };
    let mode = StartupMode::parse(first, arguments)?;
    if mode == StartupMode::Help {
        println!("{STARTUP_HELP}");
        #[cfg(feature = "plant-link-check")]
        println!("  --plant-link-check               Run explicitly configured read-only plant check\n  --interactive-plant-link-check   Fixed read-only plant fixture");
        return Ok(());
    }
    if mode == StartupMode::Version {
        println!("CYPRESS Workspace {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let _ = OUTPUT_LIMITS.set(OutputLimits::from_env()?);
    let application = || {
        let app = app::App::default();
        theme::selected().apply_defaults();
        app
    };
    match mode {
        StartupMode::Workspace => {
            dynamic_panes::run(application(), cfg!(target_os = "macos"), false)
        }
        StartupMode::DynamicTrial { accessibility } => {
            #[cfg(feature = "plant-link-check")]
            if std::env::var("CYPRESS_DYNAMIC_READER_TABLES_LAYOUT_FIXTURE").as_deref() == Ok("1") {
                let _app = application();
                reader_tables::layout_fixture();
                println!("Offscreen Reader Tables fixture passed");
                return Ok(());
            }
            let result = dynamic_panes::run(application(), accessibility, true);
            if bench::enabled() && result.is_ok() {
                std::process::exit(bench::exit_code());
            }
            result
        }
        StartupMode::TerminalFixture => fixed_terminal_fixture(application(), false),
        StartupMode::DynamicCheck => dynamic_panes::self_check(),
        StartupMode::TerminalCheck => self_check(),
        #[cfg(feature = "plant-link-check")]
        StartupMode::PlantFixture => fixed_terminal_fixture(application(), true),
        #[cfg(feature = "plant-link-check")]
        StartupMode::PlantCheck => {
            terminal_plant_link_test::real_pty_token_resolves_in_each_read_only_plant()?;
            println!("PASS: PTY token resolved to a recorded heading in each supplied plant");
            Ok(())
        }
        StartupMode::Help => unreachable!("help was handled before runtime initialization"),
        StartupMode::Version => unreachable!("version was handled before runtime initialization"),
    }
}

fn fixed_terminal_fixture(
    app: app::App,
    #[cfg_attr(not(feature = "plant-link-check"), allow(unused_variables))] inspect_plants: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "plant-link-check")]
    let link_demo = if inspect_plants {
        Some(Rc::new(RefCell::new(
            link_demo::LinkDemo::from_environment()?,
        )))
    } else {
        None
    };
    #[cfg(feature = "plant-link-check")]
    let real_link_mode = link_demo.is_some();
    #[cfg(not(feature = "plant-link-check"))]
    let real_link_mode = false;
    #[cfg(feature = "plant-link-check")]
    let shell_scratch = real_link_mode
        .then(dynamic_panes::SyntheticProjects::create)
        .transpose()?;
    let mut window = Window::default()
        .with_size(1200, 800)
        .with_label("CYPRESS terminal-stack experiment — limited, not a product");
    let palette = theme::selected();
    palette.style_window(&mut window);
    let sessions: Rc<RefCell<Vec<Session>>> = Rc::new(RefCell::new(Vec::new()));
    let selected = Rc::new(RefCell::new(0usize));
    let clipboard_paste = Rc::new(ClipboardPaste::default());
    let mut outer = Flex::default_fill().column();
    let mut header = Frame::default()
        .with_label("TERMINAL STACK EXPERIMENT · four disposable PTYs · limited interaction");
    palette.style_frame(&mut header, theme::Role::Header, 14);
    let mut row = Flex::default().row();
    let mut sidebar =
        Frame::default().with_label("ACTIVE PLANT\n\nFixture A\n\nNo plant files opened");
    #[cfg(feature = "plant-link-check")]
    if let Some(demo) = &link_demo {
        sidebar.set_label(&format!(
            "ACTIVE PLANT\n\n{}\n\nRead-only inspection\nShell in temporary directory",
            demo.borrow().name(0)
        ));
        header.set_label("READ-ONLY LINK EXPERIMENT · four temporary-directory shells");
    }
    sidebar.set_align(Align::Inside | Align::Top | Align::Left);
    palette.style_frame(&mut sidebar, theme::Role::Sidebar, 12);
    let mut grid = Tile::new(180, 40, 720, 760, None);
    let fixture_reader: Rc<RefCell<Option<ReaderSurface>>> = Rc::new(RefCell::new(None));
    let reader_header: Rc<RefCell<Option<Frame>>> = Rc::new(RefCell::new(None));
    let reader_toggle: Rc<RefCell<Option<Button>>> = Rc::new(RefCell::new(None));
    let reader_active = Rc::new(Cell::new(false));
    let mut frames = Vec::new();
    let mut pointers = Vec::new();
    for r in 0..2 {
        for c in 0..2 {
            let index = (r * 2 + c) as usize;
            let mut frame = Frame::new(180 + c * 360, 40 + r * 380, 360, 380, None);
            frame.set_color(theme::Role::TerminalBackground.color());
            let draw_sessions = sessions.clone();
            let draw_selected = selected.clone();
            let draw_reader_active = reader_active.clone();
            #[cfg(feature = "plant-link-check")]
            let draw_demo = link_demo.clone();
            frame.draw(move |f| {
                draw::set_draw_color(theme::Role::TerminalBackground.color());
                draw::draw_rectf(f.x(), f.y(), f.w(), f.h());
                draw::set_draw_color(if *draw_selected.borrow() == index {
                    theme::Role::Focus.color()
                } else {
                    theme::Role::Border.color()
                });
                draw::draw_rect(f.x(), f.y(), f.w(), f.h());
                draw::set_draw_color(theme::Role::Header.color());
                draw::draw_rectf(f.x() + 1, f.y() + 1, f.w() - 2, 24);
                draw::set_draw_color(theme::Role::Text.color());
                draw::set_font(Font::Helvetica, 12);
                let fixture_project = if index % 2 == 0 {
                    "Fixture A"
                } else {
                    "Fixture B"
                };
                #[cfg(feature = "plant-link-check")]
                let project = draw_demo
                    .as_ref()
                    .map(|demo| demo.borrow().name(index % 2).to_owned())
                    .unwrap_or_else(|| fixture_project.to_owned());
                #[cfg(not(feature = "plant-link-check"))]
                let project = fixture_project.to_owned();
                let sessions = draw_sessions.borrow();
                let session = &sessions[index];
                let status = session.status_label();
                let mut title = format!("{project} / Shell {index}");
                if !status.is_empty() {
                    title.push_str(" · ");
                    title.push_str(&status);
                }
                draw::draw_text2(
                    &title,
                    f.x() + 7,
                    f.y() + 2,
                    f.w() - 14,
                    20,
                    Align::Left | Align::Inside,
                );
                render::grid(
                    &sessions[index].term,
                    f.x() + 6,
                    f.y() + 28,
                    f.w() - 12,
                    f.h() - 32,
                    TextSize::DEFAULT,
                    *draw_selected.borrow() == index
                        && !session.connection_closed
                        && session.exit_status.is_none()
                        && !draw_reader_active.get()
                        && session.cursor_blink.visible(),
                );
            });
            let input_sessions = sessions.clone();
            let input_selected = selected.clone();
            let input_paste = clipboard_paste.clone();
            let mut active_sidebar = sidebar.clone();
            let capture_window = window.clone();
            let cursor_window = window.clone();
            let reader_target = fixture_reader.clone();
            #[cfg(feature = "plant-link-check")]
            let header_target = reader_header.clone();
            #[cfg(feature = "plant-link-check")]
            let toggle_target = reader_toggle.clone();
            let reader_focus = reader_active.clone();
            #[cfg(feature = "plant-link-check")]
            let pane_demo = link_demo.clone();
            let pointer = Rc::new(RefCell::new(terminal_pointer::Pointer::default()));
            pointers.push(pointer.clone());
            let viewport = |f: &Frame| {
                terminal_selection::Viewport::new(
                    f.x() + 6,
                    f.y() + 28,
                    f.w() - 12,
                    f.h() - 32,
                    CELL_WIDTH,
                    CELL_HEIGHT,
                )
            };
            let pointer_selected = input_selected.clone();
            let pointer_reader = reader_focus.clone();
            let pointer_sessions = input_sessions.clone();
            let pointer_input = Rc::downgrade(&input_paste);
            let pointer_state = pointer.clone();
            let pointer_reader_target = reader_target.clone();
            #[cfg(feature = "plant-link-check")]
            let pointer_demo = pane_demo.clone();
            #[cfg(feature = "plant-link-check")]
            let pointer_header = header_target.clone();
            #[cfg(feature = "plant-link-check")]
            let pointer_toggle = toggle_target.clone();
            let route_pointer = Rc::new(move |f: &mut Frame, input: terminal_pointer::Input| {
                let Some(pointer_input) = pointer_input.upgrade() else {
                    return;
                };
                let mut pointer = pointer_state.borrow_mut();
                if input.event == Event::Leave {
                    pointer.leave();
                    cursor_window
                        .clone()
                        .set_cursor(fltk::enums::Cursor::Default);
                    return;
                }
                let mut sessions = pointer_sessions.borrow_mut();
                let session = &mut sessions[index];
                if *pointer_selected.borrow() != index
                    || pointer_reader.get()
                    || !f.has_focus()
                    || !f.visible_r()
                    || !f.active_r()
                {
                    if pointer_input.finish_pointer(index, session, &mut pointer) {
                        f.redraw();
                    }
                    return;
                }
                let viewport = viewport(f);
                if input.event == Event::Move {
                    let link = input.matches_viewport(&session.term)
                        && viewport
                            .position(&session.term, input.x, input.y)
                            .and_then(|position| {
                                fixture_link_at(&session.term, viewport, position, real_link_mode)
                            })
                            .is_some();
                    cursor_window.clone().set_cursor(if link {
                        fltk::enums::Cursor::Hand
                    } else {
                        fltk::enums::Cursor::Default
                    });
                }
                let action = pointer.route(&mut session.term, viewport, input, |term, position, _| {
                    fixture_link_at(term, viewport, position, real_link_mode)
                });
                match action {
                    // The legacy fixture has no edge autoscroll tick: the drag
                    // past the edge extends the selection to the edge only.
                    terminal_pointer::Action::Redraw | terminal_pointer::Action::Autoscroll => {
                        f.redraw();
                    }
                    terminal_pointer::Action::Report(bytes) => {
                        if session.write_mouse_report(&bytes).is_err() {
                            if input.event == Event::Push {
                                pointer.cancel();
                            }
                            f.redraw();
                        }
                    }
                    terminal_pointer::Action::Release(bytes) => {
                        if session.write_mouse_release(&bytes) {
                            f.redraw();
                        }
                    }
                    // The legacy fixture keeps the middle button out of paste.
                    terminal_pointer::Action::None | terminal_pointer::Action::PastePrimary => {}
                    terminal_pointer::Action::ReleaseOpen(bytes, _) => {
                        // The legacy fixture does not open a reference under
                        // mouse tracking: only the program's release.
                        if session.write_mouse_release(&bytes) {
                            f.redraw();
                        }
                    }
                    terminal_pointer::Action::Open(_candidate) => {
                        drop(pointer);
                        drop(sessions);
                        pointer_input.cancel_pastes();
                        pointer_input.cancel_later_terminal_keys(index);
                        pointer_reader.set(true);
                        #[cfg(feature = "plant-link-check")]
                        if let Some(demo) = &pointer_demo {
                            let label = demo.borrow_mut().begin(index % 2, _candidate);
                            if let Some(reader) = pointer_reader_target.borrow_mut().as_mut() {
                                set_reader_text(reader, &label);
                            }
                            if let Some(header) = pointer_header.borrow_mut().as_mut() {
                                header.set_label("SEARCHING RECORDS…");
                            }
                            if let Some(toggle) = pointer_toggle.borrow_mut().as_mut() {
                                toggle.deactivate();
                                toggle.set_label("Source");
                            }
                        } else if let Some(reader) = pointer_reader_target.borrow_mut().as_mut() {
                            let project = if index % 2 == 0 {
                                "Fixture A"
                            } else {
                                "Fixture B"
                            };
                            set_reader_text(reader, &format!("SIMULATED SOURCE · {project}\n\nADR-034 · Fixture decision\n\nThis record is simulated.\nNo plant was opened.\n\nClick a pane to resume input."));
                        }
                        #[cfg(not(feature = "plant-link-check"))]
                        if let Some(reader) = pointer_reader_target.borrow_mut().as_mut() {
                            let project = if index % 2 == 0 {
                                "Fixture A"
                            } else {
                                "Fixture B"
                            };
                            set_reader_text(reader, &format!("SIMULATED SOURCE · {project}\n\nADR-034 · Fixture decision\n\nThis record is simulated.\nNo plant was opened.\n\nClick a pane to resume input."));
                        }
                        f.redraw();
                    }
                }
            });
            let pointer_queue = Rc::new(PointerQueue::default());
            frame.handle(move |f, event| {
                let queue_pointer = |f: &mut Frame, event: Event| {
                    let offset = input_sessions.borrow()[index].term.grid().display_offset();
                    let input = terminal_pointer::Input::capture(event, offset);
                    if !input_paste.queue_pointer(f, input, &pointer_queue, &route_pointer) {
                        input_sessions.borrow_mut()[index].input_notice =
                            Some("Terminal pointer action queue is full".into());
                        f.redraw();
                    }
                };
                match event {
                Event::Push => {
                    if *input_selected.borrow() != index || reader_focus.get() {
                        input_paste.cancel_pastes();
                    }
                    #[cfg(feature = "plant-link-check")]
                    if let Some(demo) = &pane_demo {
                        if *input_selected.borrow() % 2 != index % 2 {
                            let label = demo.borrow_mut().switch(index % 2);
                            if let Some(reader) = reader_target.borrow_mut().as_mut() { set_reader_text(reader, &label); }
                            if let Some(header) = header_target.borrow_mut().as_mut() { header.set_label("READ-ONLY INSPECTOR"); }
                            if let Some(toggle) = toggle_target.borrow_mut().as_mut() { toggle.deactivate(); toggle.set_label("Source"); }
                        }
                    }
                    reader_focus.set(false);
                    if !real_link_mode && *input_selected.borrow() % 2 != index % 2 {
                        if let Some(reader) = reader_target.borrow_mut().as_mut() {
                            let project = if index % 2 == 0 { "Fixture A" } else { "Fixture B" };
                            set_reader_text(reader, &format!("SPECIFICATION · FIXTURE\n\nSelected project: {project}\n\nSource and evidence are simulated."));
                        }
                    }
                    *input_selected.borrow_mut() = index;
                    #[cfg(feature = "plant-link-check")]
                    if let Some(demo) = &pane_demo {
                        active_sidebar.set_label(&format!("ACTIVE PLANT\n\n{}\n\nRead-only inspection\nShell in temporary directory", demo.borrow().name(index % 2)));
                    } else {
                        active_sidebar.set_label(if index % 2 == 0 { "ACTIVE PLANT\n\nFixture A\n\nNo plant files opened" } else { "ACTIVE PLANT\n\nFixture B\n\nNo plant files opened" });
                    }
                    #[cfg(not(feature = "plant-link-check"))]
                    active_sidebar.set_label(if index % 2 == 0 {
                        "ACTIVE PLANT\n\nFixture A\n\nNo plant files opened"
                    } else {
                        "ACTIVE PLANT\n\nFixture B\n\nNo plant files opened"
                    });
                    let _ = f.take_focus();
                    queue_pointer(f, event);
                    app::redraw();
                    true
                }
                Event::Drag | Event::MouseWheel => {
                    queue_pointer(f, event);
                    true
                }
                Event::Released => {
                    queue_pointer(f, event);
                    true
                }
                Event::Enter => true,
                Event::Move => {
                    queue_pointer(f, event);
                    true
                }
                Event::Leave => {
                    queue_pointer(f, event);
                    false
                }
                Event::KeyDown if *input_selected.borrow() == index => {
                    let key = app::event_key();
                    if !real_link_mode && capture_fixture_hotkey(&capture_window) {
                        return true;
                    }
                    if reader_focus.get() {
                        #[cfg(feature = "plant-link-check")]
                        if let Some(demo) = &pane_demo {
                            let label = match key {
                                Key::Up => demo.borrow_mut().step(-1),
                                Key::Down => demo.borrow_mut().step(1),
                                Key::Enter | Key::KPEnter => demo.borrow_mut().open(),
                                _ => None,
                            };
                            if matches!(key, Key::Up | Key::Down) && label.is_some() {
                                if let Some(toggle) = toggle_target.borrow_mut().as_mut() { toggle.deactivate(); toggle.set_label("Source"); }
                                if let Some(header) = header_target.borrow_mut().as_mut() { header.set_label("CHOOSE SOURCE"); }
                            }
                            if matches!(key, Key::Enter | Key::KPEnter) && label.is_some() {
                                if let Some(toggle) = toggle_target.borrow_mut().as_mut() { toggle.deactivate(); toggle.set_label("Source"); }
                                if let Some(header) = header_target.borrow_mut().as_mut() { header.set_label("LOADING SOURCE…"); }
                            }
                            if let (Some(label), Some(reader)) = (label, reader_target.borrow_mut().as_mut()) { set_reader_text(reader, &label); }
                        }
                        return true;
                    }
                    let state = app::event_state();
                    if clipboard_copy_shortcut(key, state) && f.has_focus() {
                        input_paste.request_copy(index, &mut input_sessions.borrow_mut()[index]);
                        f.redraw();
                        return true;
                    }
                    if clipboard_paste_shortcut(key, state) {
                        if f.has_focus() {
                            if !input_paste.request_paste(index, &mut input_sessions.borrow_mut()[index]) {
                                f.redraw();
                            }
                            return true;
                        }
                        return false;
                    }
                    let mut sessions = input_sessions.borrow_mut();
                    let session = &mut sessions[index];
                    if let Some(delta) = session.scrollback_key(key, state) {
                        if input_paste.scroll(index, session, delta) {
                            pointer.borrow_mut().leave();
                            f.redraw();
                        }
                        return true;
                    }
                    if let Some(bytes) = encode_terminal_key(key, state, &app::event_text(), *session.term.mode()) {
                        if input_paste.write_key(index, session, bytes) {
                            pointer.borrow_mut().leave();
                            f.redraw();
                        }
                    }
                    true
                }
                Event::Unfocus | Event::Hide => {
                    pointer_queue.reset();
                    input_paste.cancel(index);
                    if input_paste.finish_pointer(index, &mut input_sessions.borrow_mut()[index], &mut pointer.borrow_mut()) {
                        f.redraw();
                    }
                    event == Event::Unfocus
                }
                Event::Focus => true,
                _ => false,
                }
            });
            frames.push(frame);
        }
    }
    grid.end();
    for frame in &frames {
        grid.size_range_by_child(frame, 160, 120, 0, 0);
    }
    let mut reader_panel = Flex::default().column();
    let mut reader_bar = Flex::default().row();
    let mut status = Frame::default().with_label("READ-ONLY INSPECTOR · EXPERIMENT");
    palette.style_frame(&mut status, theme::Role::Header, 13);
    status.set_align(Align::Inside | Align::Left | Align::Wrap);
    *reader_header.borrow_mut() = Some(status.clone());
    let mut source_button = Button::default().with_label("Source");
    palette.style_button(&mut source_button);
    source_button.deactivate();
    *reader_toggle.borrow_mut() = Some(source_button.clone());
    reader_bar.fixed(&source_button, 76);
    reader_bar.end();
    const READER_FIXED_WIDTH: i32 = 420;
    let mut reader = reader_surface();
    #[cfg(feature = "plant-link-check")]
    let reader_activation = Rc::new(RefCell::new(None));
    set_reader_text(&mut reader, "SPECIFICATION · FIXTURE\n\nSelecting a console changes\nthe active plant context.\n\nSource and evidence are simulated.");
    if !real_link_mode {
        let reader_paste = clipboard_paste.clone();
        // Runs before FLTK's handler, so the right press moves the copy
        // epoch before FLTK's menu copies.
        reader.display.super_handle_first(false);
        reader.display.handle(move |_, event| {
            terminal_paste::prepare_display_copy(event);
            if matches!(event, Event::Push | Event::Focus) {
                reader_paste.cancel_pastes();
            }
            false
        });
    }
    #[cfg(feature = "plant-link-check")]
    if let Some(demo) = &link_demo {
        configure_reader_table_width(&mut demo.borrow_mut(), &reader, READER_FIXED_WIDTH);
        set_reader_text(&mut reader, &demo.borrow_mut().switch(0));
        install_reader_link_handler(
            &mut reader,
            demo.clone(),
            reader_active.clone(),
            clipboard_paste.clone(),
            window.clone(),
            reader_activation.clone(),
        );
    }
    *fixture_reader.borrow_mut() = Some(reader.clone());
    #[cfg(feature = "plant-link-check")]
    {
        let callback_demo = link_demo.clone();
        let mut callback_reader = reader.clone();
        let mut callback_status = status.clone();
        let callback_paste = clipboard_paste.clone();
        source_button.set_callback(move |button| {
            callback_paste.cancel_pastes();
            if let Some(demo) = &callback_demo {
                if let Some(update) = demo.borrow_mut().toggle_source() {
                    show_reader_update(&mut callback_reader, &update);
                    callback_status.set_label(&update.status);
                    callback_status
                        .set_tooltip(update.status_tooltip.as_deref().unwrap_or(&update.status));
                    button.set_label(if update.source_mode {
                        "Formatted"
                    } else {
                        "Source"
                    });
                }
            }
        });
    }
    reader_panel.fixed(&reader_bar, 54);
    reader_panel.end();
    row.fixed(&sidebar, 180);
    row.fixed(&reader_panel, READER_FIXED_WIDTH);
    row.end();
    outer.fixed(&header, 40);
    outer.end();
    window.end();
    window.make_resizable(true);
    window.size_range(730, 200, 0, 0);
    outer.layout();
    row.layout();
    *sessions.borrow_mut() = frames
        .iter()
        .enumerate()
        .map(|(_index, frame)| {
            let size = TerminalSize::for_pane(frame.w(), frame.h());
            #[cfg(feature = "plant-link-check")]
            if let Some(scratch) = &shell_scratch {
                return Session::open_project_shell_sized(
                    scratch.working_directory(_index % 2 != 0)?,
                    size,
                );
            }
            Session::open_sized(size)
        })
        .collect::<Result<_, _>>()?;
    window.show();
    theme::Theme::current().style_native_chrome(&window);
    let mut sync_wakeup = SyncWakeup::default();
    while wait_ui(&app, false, None).0 {
        #[cfg(feature = "plant-link-check")]
        if let Some(demo) = &link_demo {
            if let Some(hit) = reader_activation.borrow_mut().take() {
                let activation = demo.borrow_mut().activate_link(hit);
                match activation {
                    Some(link_demo::LinkActivation::Loading) => {
                        status.set_label("LOADING LINKED DOCUMENT…");
                        status.set_tooltip("The current document stays open while the link loads.");
                    }
                    Some(link_demo::LinkActivation::Focus(position)) => {
                        focus_reader_position(&mut reader.display, position);
                        if let Some((label, tooltip)) = demo.borrow().source_status() {
                            status.set_label(&label);
                            status.set_tooltip(&tooltip);
                        }
                    }
                    Some(link_demo::LinkActivation::ImageLoading { .. }) => {}
                    Some(link_demo::LinkActivation::Unavailable(error)) => {
                        set_reader_link_error(&mut status, &error);
                    }
                    None => {}
                }
            }
            if let Some(update) = demo.borrow_mut().poll() {
                show_reader_update(&mut reader, &update);
                let detail = update.status_tooltip.as_deref().unwrap_or(&update.status);
                if update.preserve_view {
                    set_reader_link_error(&mut status, detail);
                } else {
                    status.set_label(&update.status);
                    status.set_tooltip(detail);
                }
                if update.source_available {
                    source_button.activate();
                } else {
                    source_button.deactivate();
                }
                source_button.set_label(if update.source_mode {
                    "Formatted"
                } else {
                    "Source"
                });
            }
        }
        let output_ready = clipboard_paste.drain_stamped(|input, keyboard_epoch| match input {
            // The legacy fixture has neither file drops nor middle-click paste.
            ClipboardInput::Dropped(..) | ClipboardInput::PastePrimary(..) => {}
            ClipboardInput::Paste(index, rejection_epoch) => {
                let owns_paste = || {
                    native_window_is_key(&window)
                        && !sessions.borrow()[index].keyboard_input_paused(keyboard_epoch)
                        && *selected.borrow() == index
                        && !reader_active.get()
                        && frames[index].has_focus()
                        && frames[index].visible_r()
                        && frames[index].active_r()
                };
                let accepted = clipboard_paste
                    .read_owned_clipboard(index, owns_paste, terminal_paste::clipboard_text)
                    .is_some_and(|snapshot| {
                        sessions.borrow_mut()[index].paste_clipboard(snapshot, rejection_epoch)
                    });
                if !accepted {
                    clipboard_paste.discard_paste_submissions(index);
                }
                frames[index].redraw();
            }
            ClipboardInput::Copy(index, selection) => {
                let text = sessions.borrow_mut()[index].finish_copy(selection);
                if let Some(text) = text {
                    crate::terminal_paste::copy(&text);
                }
                frames[index].redraw();
            }
            ClipboardInput::CopySelection(index) => {
                let mut sessions = sessions.borrow_mut();
                let session = &mut sessions[index];
                let selection = terminal_selection::copy_text(&session.term);
                if let Some(text) = session.finish_copy(selection) {
                    crate::terminal_paste::copy(&text);
                }
                frames[index].redraw();
            }
            ClipboardInput::Viewport { run, .. } | ClipboardInput::FocusReport(_, run) => run(),
            ClipboardInput::Scroll(index, delta) => {
                if sessions.borrow_mut()[index].scrollback(delta) {
                    pointers[index].borrow_mut().leave();
                    frames[index].redraw();
                }
            }
            ClipboardInput::Key(index, bytes) => {
                if sessions.borrow_mut()[index].write_terminal_key_in_epoch(keyboard_epoch, &bytes)
                {
                    pointers[index].borrow_mut().leave();
                    frames[index].redraw();
                }
            }
            ClipboardInput::PasteRecovery(index, epoch) => {
                sessions.borrow_mut()[index].recover_paste_in_epoch(epoch, keyboard_epoch);
                frames[index].redraw();
            }
            ClipboardInput::GuardedSubmission(index, epoch, bytes) => {
                if sessions.borrow_mut()[index].write_guarded_submission_in_epoch(
                    epoch,
                    keyboard_epoch,
                    &bytes,
                ) {
                    pointers[index].borrow_mut().leave();
                    frames[index].redraw();
                }
            }
            ClipboardInput::Release(index, bytes) => {
                if sessions.borrow_mut()[index].write_mouse_release(&bytes) {
                    frames[index].redraw();
                }
            }
        });
        if output_ready {
            let mut sessions = sessions.borrow_mut();
            for (frame, session) in frames.iter_mut().zip(sessions.iter_mut()) {
                let resized = session.resize(TerminalSize::for_pane(frame.w(), frame.h()));
                if session.receive() || resized {
                    frame.redraw();
                }
            }
        }
        let mut sessions = sessions.borrow_mut();
        let now = Instant::now();
        let owns_terminal = !reader_active.get() && native_window_is_key(&window);
        let selected = *selected.borrow();
        for (index, (frame, session)) in frames.iter_mut().zip(sessions.iter_mut()).enumerate() {
            if session.update_cursor_blink(now, frame, owns_terminal && selected == index) {
                frame.redraw();
            }
        }
        sync_wakeup.schedule(
            sessions
                .iter()
                .filter_map(|session| session.wake_deadline(true))
                .min(),
        );
    }
    let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
    let cleanups: Vec<_> = sessions
        .borrow_mut()
        .iter_mut()
        .filter_map(|session| session.begin_shutdown(deadline))
        .collect();
    for cleanup in cleanups {
        cleanup.wait(deadline);
    }
    Ok(())
}

#[cfg(feature = "plant-link-check")]
mod terminal_plant_link_test {
    use super::*;
    use std::time::{Duration, Instant};

    pub fn real_pty_token_resolves_in_each_read_only_plant(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let demo = link_demo::LinkDemo::from_environment()?;
        let scratch = dynamic_panes::SyntheticProjects::create()?;
        for project in 0..2 {
            let plant = demo.plant(project);
            for (section, prefix) in [(3, "ADR"), (1, "SPEC")] {
                let paths = plant.list(section).unwrap();
                let (path, number) = paths
                    .paths
                    .iter()
                    .find_map(|path| {
                        let filename = path.file_name()?.to_str()?;
                        let mut parts = filename.split('-');
                        let prefix = parts.next()?;
                        let number = parts.next()?;
                        (prefix.eq_ignore_ascii_case(if section == 3 { "adr" } else { "spec" })
                            && !number.is_empty()
                            && number.bytes().all(|c| c.is_ascii_digit()))
                        .then_some((path.clone(), number.to_owned()))
                    })
                    .expect("record identifier");
                let expected = format!("{prefix}-{number}");
                let mut session =
                    Session::open_project_shell(scratch.working_directory(project != 0)?)?;
                // Both arguments are fixed/validated ASCII; this shell runs in the
                // system temporary directory, never in the inspected plant.
                session
                    .write(format!("printf '\\r\\n %s-%s \\r\\n' {prefix} {number}\n").as_bytes())
                    .unwrap();
                let deadline = Instant::now() + Duration::from_secs(8);
                let token = loop {
                    session.receive();
                    let found = session
                        .term
                        .renderable_content()
                        .display_iter
                        .filter(|cell| cell.c == prefix.chars().next().unwrap())
                        .filter_map(|cell| {
                            hit_test::candidate_at(
                                &session.term,
                                cell.point.line.0,
                                cell.point.column.0,
                                session.geometry.actual.cols as usize,
                            )
                        })
                        .find(|candidate| candidate.text == expected);
                    if let Some(candidate) = found {
                        break candidate.text;
                    }
                    assert!(Instant::now() < deadline, "PTY token not found");
                    std::thread::sleep(Duration::from_millis(10));
                };
                let owner = identifier::find_owner_cancellable(
                    plant,
                    &token,
                    &std::sync::atomic::AtomicBool::new(false),
                )
                .unwrap()
                .expect("supported owner collection");
                assert!(
                    !owner.ambiguous && !owner.results.incomplete,
                    "owner scan must be complete and unique"
                );
                let results = owner.results;
                let primary = identifier::primary_source(&results, &token)
                    .expect("unique identifier-matching record");
                assert_eq!(results.hits[primary].path, path);
                let hit = results
                    .hits
                    .iter()
                    .find(|hit| hit.path == path && hit.heading)
                    .expect("source heading");
                let preview = plant
                    .read_segment(&hit.path, hit.offset, None, Some(hit.version))
                    .unwrap();
                assert!(preview
                    .text
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_ascii_uppercase()
                    .contains(&expected));
                let loaded =
                    link_demo::load_source(plant, hit, &std::sync::atomic::AtomicBool::new(false))
                        .unwrap();
                assert!(loaded.text.to_ascii_uppercase().contains(&expected));
                assert!(loaded
                    .formatted
                    .text
                    .to_ascii_uppercase()
                    .contains(&expected));
            }
        }
        Ok(())
    }
}
