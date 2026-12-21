//! The geometry dumper of SPEC-0002 §6.11 `geometry_dumper`: a test-only hook
//! that lists the window's controls and their rectangles for the UI crawl's
//! tree walk. Compiled only with `--features geometry-dump` (the whole module
//! sits behind it, from its `mod` line in `dynamic_panes.rs`), and active only
//! while `CYPRESS_WORKSPACE_GEOMETRY_DUMP` names a private directory the user
//! owns; otherwise the feature build behaves as a release build. The release
//! build holds none of it (RELEASE_BUILD_HAS_NO_GEOMETRY_DUMP).
//!
//! The crawl writes a request number, one per line, into `<dir>/request`, a
//! FIFO the app makes at start. A reader thread passes each number to the UI
//! thread and wakes it; after the turn's layout pass the UI thread writes
//! `<dir>/geometry-<n>.json` whole (a temporary file renamed). The rectangles
//! come from each module's own layout function through its one cfg-gated
//! accessor (top bar, sidebar, Settings, Projects) and, for everything with no
//! app type, from a walk of the FLTK children. No text a user typed and no
//! clipboard text is dumped: an input's value is never read, and the labels of
//! the widgets inside a console pane (whose title the user may have typed) are
//! left out.

use fltk::{app, prelude::*, widget::Widget, window::Window};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
};

/// The variable naming the dump directory. It is taken out of the process
/// environment when read, so no console's program inherits it.
const VARIABLE: &str = "CYPRESS_WORKSPACE_GEOMETRY_DUMP";

/// One custom-drawn control as its module's accessor reports it: a stable id
/// from the app's own types and its rectangle in window logical px.
pub(super) struct Placed {
    pub(super) id: String,
    pub(super) rect: [i32; 4],
    pub(super) visible: bool,
    pub(super) active: bool,
}

/// What the call site in `run()` lends the dump for one answer.
pub(super) struct Sources<'a> {
    pub(super) window: &'a Window,
    /// The FLTK widget each module draws its controls in, with the module's
    /// name and its controls: the walk names the widget by the module.
    pub(super) modules: Vec<(&'static str, Widget, Vec<Placed>)>,
    /// Other widgets the walk names by an app identity (the inspector's panel,
    /// each console pane's frame), each console frame with its terminal grid's
    /// rectangle from the app's own `grid_rect`, in the frame's coordinates.
    pub(super) named: Vec<(String, Widget, Option<[i32; 4]>)>,
}

pub(super) struct Dumper {
    dir: PathBuf,
    requests: Receiver<u64>,
}

impl Dumper {
    /// Read and remove the variable; start the request reader when it names a
    /// directory this user owns and nobody else can write. A refusal is said
    /// on stderr and leaves the dumper off.
    pub(super) fn from_env() -> Option<Self> {
        let dir = PathBuf::from(std::env::var_os(VARIABLE)?);
        std::env::remove_var(VARIABLE);
        match Self::start(&dir) {
            Ok(dumper) => Some(dumper),
            Err(reason) => {
                eprintln!("geometry dump: refused {}: {reason}", dir.display());
                None
            }
        }
    }

    #[cfg(unix)]
    fn start(dir: &Path) -> Result<Self, String> {
        use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt};
        let euid = unsafe { libc::geteuid() };
        let meta = std::fs::symlink_metadata(dir).map_err(|e| e.to_string())?;
        if !meta.is_dir() {
            return Err("not a directory".into());
        }
        if meta.uid() != euid {
            return Err("owned by another user".into());
        }
        if meta.mode() & 0o022 != 0 {
            return Err("others can write it".into());
        }
        let fifo = dir.join("request");
        if std::fs::symlink_metadata(&fifo).is_err() {
            let path = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes())
                .map_err(|e| e.to_string())?;
            if unsafe { libc::mkfifo(path.as_ptr(), 0o600) } != 0 {
                return Err(format!("mkfifo: {}", std::io::Error::last_os_error()));
            }
        }
        let meta = std::fs::symlink_metadata(&fifo).map_err(|e| e.to_string())?;
        if !meta.file_type().is_fifo() || meta.uid() != euid || meta.mode() & 0o077 != 0 {
            return Err("its request file is not this user's private FIFO".into());
        }
        // Read and write: the open does not wait for a writer, and the reader
        // never sees end of file between the crawl's requests.
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(&fifo)
            .map_err(|e| e.to_string())?;
        let (send, requests) = mpsc::channel();
        std::thread::Builder::new()
            .name("geometry-dump".into())
            .spawn(move || {
                use std::io::BufRead;
                for line in std::io::BufReader::new(file).lines() {
                    let Ok(line) = line else { break };
                    match line.trim().parse::<u64>() {
                        Ok(n) => {
                            if send.send(n).is_err() {
                                break;
                            }
                            app::awake();
                        }
                        Err(_) => eprintln!("geometry dump: ignored a request that is not a number"),
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            dir: dir.to_path_buf(),
            requests,
        })
    }

    #[cfg(not(unix))]
    fn start(_dir: &Path) -> Result<Self, String> {
        Err("the request FIFO needs a Unix system".into())
    }

    /// Answer every request waiting, after the turn's layout pass. `sources`
    /// is called only when one waits.
    pub(super) fn answer<'a>(&self, sources: impl FnOnce() -> Sources<'a>) {
        let pending: Vec<u64> = self.requests.try_iter().collect();
        if pending.is_empty() {
            return;
        }
        let sources = sources();
        for n in pending {
            let dump = dump(n, &sources);
            let path = self.dir.join(format!("geometry-{n}.json"));
            let temporary = self.dir.join(format!(".geometry-{n}.json.tmp"));
            let written = std::fs::write(&temporary, dump.to_string())
                .and_then(|()| std::fs::rename(&temporary, &path));
            if let Err(error) = written {
                eprintln!("geometry dump: could not write {}: {error}", path.display());
            }
        }
    }
}

/// The JSON of §6.11 `geometry_dumper` for request `n`.
fn dump(n: u64, sources: &Sources) -> Value {
    let window = sources.window;
    let focus = app::focus();
    let mut walk = Walk {
        sources,
        focus: focus.as_ref().map(|widget| widget.as_widget_ptr()),
        focused: None,
        controls: Vec::new(),
    };
    for index in 0..window.children() {
        if let Some(child) = window.child(index) {
            walk.visit(&child, format!("window/{index}"), "window", (0, 0), false);
        }
    }
    json!({
        "request": n,
        "window": [window.x(), window.y(), window.w(), window.h()],
        "focus": walk.focused,
        "controls": walk.controls,
    })
}

struct Walk<'a> {
    sources: &'a Sources<'a>,
    focus: Option<app::WidgetPtr>,
    focused: Option<String>,
    controls: Vec<Value>,
}

impl Walk<'_> {
    /// One FLTK widget and, depth first, its children. A widget with no app
    /// identity is named by its path, `fallback`: its parent's id and its
    /// index there. `origin` is the window offset of the subwindow it sits
    /// in; `private` leaves out labels inside a console pane.
    fn visit(&mut self, widget: &Widget, fallback: String, inside: &str, origin: (i32, i32), private: bool) {
        let pointer = widget.as_widget_ptr();
        let module = self
            .sources
            .modules
            .iter()
            .find(|(_, host, _)| host.as_widget_ptr() == pointer);
        let named = self
            .sources
            .named
            .iter()
            .find(|(_, candidate, _)| candidate.as_widget_ptr() == pointer);
        let id = module
            .map(|(name, _, _)| name.to_string())
            .or(named.map(|(name, _, _)| name.clone()))
            .unwrap_or(fallback);
        let private = private || id.starts_with("console:");
        let group = widget.as_group();
        let rect = [origin.0 + widget.x(), origin.1 + widget.y(), widget.w(), widget.h()];
        let focused = self.focus == Some(pointer);
        if focused {
            self.focused = Some(id.clone());
        }
        let mut entry = json!({
            "id": id,
            "kind": if group.is_some() { "fltk-group" } else { "fltk" },
            "label": if private { String::new() } else { widget.label() },
            "rect": rect,
            "visible": widget.visible_r(),
            "active": widget.active_r(),
            "focused": focused,
            "inside": inside,
        });
        // A console's grid, in the same window px as its `rect`.
        if let Some([x, y, w, h]) = named.and_then(|(_, _, grid)| *grid) {
            entry["grid"] = json!([origin.0 + x, origin.1 + y, w, h]);
        }
        self.controls.push(entry);
        if let Some((kind, _, placed)) = module {
            for control in placed {
                self.controls.push(json!({
                    "id": control.id,
                    "kind": kind,
                    "label": control.id.rsplit("::").next().unwrap_or_default(),
                    "rect": control.rect,
                    "visible": control.visible && widget.visible_r(),
                    "active": control.active && widget.active_r(),
                    "focused": false,
                    "inside": id,
                }));
            }
        }
        if let Some(group) = group {
            // A subwindow's children are placed in its own coordinates.
            let origin = if widget.as_window().is_some() {
                (rect[0], rect[1])
            } else {
                origin
            };
            for index in 0..group.children() {
                if let Some(child) = group.child(index) {
                    self.visit(&child, format!("{id}/{index}"), &id, origin, private);
                }
            }
        }
    }
}
