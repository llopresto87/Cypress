//! A transient panel anchored over the work area: the shared frame of the
//! Projects launcher and, later, the Settings panel.
//!
//! The overlay is a transparent group laid over the area below the top bar and
//! a panel group inside it. It gives every anchored panel the same behaviour:
//!
//! * a click outside the panel dismisses it and goes no further, so it can never
//!   reach a terminal underneath; the one exception, on the panels a Search
//!   project request replaces (Projects, Bookmarks, Settings), is a press
//!   `run()` admits (a Search project row), which goes on to its own control,
//!   whose request closes the panel;
//! * Escape dismisses it;
//! * it remembers which widget had the keyboard and hands it back on close, so a
//!   terminal that was typing before the panel opened is typing again after;
//! * nothing is polled: it exists only while open and is hidden otherwise.
//!
//! It performs no action itself. Dismissal calls the closure installed by
//! `run()`, which goes through the same ownership gates as every other control.
use super::*;
use crate::theme::tokens::tokens;
use fltk::{group::Group, widget::Widget};

/// A rectangle in window coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Bounds {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) w: i32,
    pub(super) h: i32,
}

impl Bounds {
    pub(super) fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Where a panel of `want` size goes: its left edge at `anchor_x` but never past
/// the window's right edge, its top at `top`, and never taller than the room
/// below it (minus `margin`). Pure, so the placement rules are tested.
pub(super) fn place_panel(
    window: (i32, i32),
    anchor_x: i32,
    top: i32,
    want: (i32, i32),
    margin: i32,
) -> Bounds {
    let w = want.0.min((window.0 - 2 * margin).max(1));
    let h = want.1.min((window.1 - top - margin).max(1));
    let x = anchor_x.min(window.0 - margin - w).max(margin);
    Bounds { x, y: top, w, h }
}

thread_local! {
    /// Window points whose press passes an open panel to the control beneath.
    static ADMITTED: RefCell<Option<Box<dyn Fn(i32, i32) -> bool>>> = RefCell::new(None);
}

/// Let a press at a point `admits` accepts pass every panel to the widget
/// beneath instead of dismissing the panel.
pub(super) fn admit_presses(admits: impl Fn(i32, i32) -> bool + 'static) {
    ADMITTED.with(|admitted| *admitted.borrow_mut() = Some(Box::new(admits)));
}

/// What an overlay does with a press outside its panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OutsidePress {
    /// Every outside press dismisses the panel.
    Dismisses,
    /// A press `admit_presses` accepts goes on to the widget beneath; every
    /// other outside press dismisses the panel.
    PassesAdmitted,
}

impl OutsidePress {
    fn passes(self, x: i32, y: i32) -> bool {
        self == Self::PassesAdmitted && admitted(x, y)
    }
}

fn admitted(x: i32, y: i32) -> bool {
    ADMITTED.with(|admitted| {
        admitted
            .borrow()
            .as_ref()
            .is_some_and(|admits| admits(x, y))
    })
}

pub(super) struct Overlay {
    pub(super) root: Group,
    pub(super) panel: Group,
    /// Sits under the panel's own widgets and swallows presses none of them
    /// took, so a click on blank panel never reaches a terminal underneath.
    backdrop: Widget,
    open: Rc<Cell<bool>>,
    panel_bounds: Rc<Cell<Bounds>>,
}

impl Overlay {
    /// Create the overlay as the last (topmost) child of `window`. `dismiss` is
    /// called for Escape and for an outside click `outside` does not pass on.
    /// Add the panel's own widgets with `overlay.panel.begin()` ...
    /// `overlay.panel.end()`.
    pub(super) fn new(
        window: &mut fltk::window::Window,
        dismiss: Rc<dyn Fn()>,
        outside: OutsidePress,
    ) -> Self {
        window.begin();
        let mut root = Group::new(0, 0, 10, 10, None);
        root.set_frame(fltk::enums::FrameType::NoBox);
        let mut panel = Group::new(0, 0, 10, 10, None);
        let mut backdrop = Widget::new(0, 0, 10, 10, None);
        panel.end();
        root.end();
        backdrop.handle(|_, event| {
            matches!(
                event,
                Event::Push | Event::Released | Event::Drag | Event::Move | Event::MouseWheel
            )
        });
        window.end();
        root.hide();

        let open = Rc::new(Cell::new(false));
        let panel_bounds = Rc::new(Cell::new(Bounds {
            x: 0,
            y: 0,
            w: 10,
            h: 10,
        }));
        panel.draw({
            let bounds = panel_bounds.clone();
            move |group| {
                // The shell (shadow, surface, border) is painted only on a full
                // redraw. A partial redraw must leave it alone: painting it
                // again would cover children that FLTK then skips, because only
                // damaged children are redrawn. Each child paints its own
                // surface for that reason.
                if group.damage_type().contains(fltk::enums::Damage::All) {
                    let t = tokens();
                    let b = bounds.get();
                    draw::set_draw_color(theme::color(t.popover_shadow));
                    draw::draw_rounded_rectf(b.x + 2, b.y + 5, b.w, b.h, 10);
                    draw::set_draw_color(theme::color(t.popover));
                    draw::draw_rounded_rectf(b.x, b.y, b.w, b.h, 10);
                    draw::set_draw_color(theme::color(t.popover_border));
                    draw::draw_rounded_rect(b.x, b.y, b.w, b.h, 10);
                }
                group.draw_children();
            }
        });
        root.handle({
            let bounds = panel_bounds.clone();
            let dismiss = dismiss.clone();
            move |_, event| match event {
                // An outside press is consumed here and dismisses the panel,
                // unless it is admitted to the control beneath.
                Event::Push if !bounds.get().contains(app::event_x(), app::event_y()) => {
                    if outside.passes(app::event_x(), app::event_y()) {
                        return false;
                    }
                    dismiss();
                    true
                }
                Event::KeyDown if app::event_key() == Key::Escape => {
                    dismiss();
                    true
                }
                _ => false,
            }
        });
        Self {
            root,
            panel,
            backdrop,
            open,
            panel_bounds,
        }
    }

    pub(super) fn is_open(&self) -> bool {
        self.open.get()
    }

    pub(super) fn bounds(&self) -> Bounds {
        self.panel_bounds.get()
    }

    /// Show the panel at `bounds`, covering `area` (the region it may be
    /// dismissed from). Returning the keyboard to the console that had it is the
    /// caller's job, through the same gate every other control uses.
    pub(super) fn show(&mut self, area: Bounds, bounds: Bounds) {
        self.place(area, bounds);
        self.root.show();
        self.open.set(true);
        self.root.redraw();
    }

    /// Move and resize while open (a window resize).
    pub(super) fn place(&mut self, area: Bounds, bounds: Bounds) {
        self.root.resize(area.x, area.y, area.w, area.h);
        self.panel.resize(bounds.x, bounds.y, bounds.w, bounds.h);
        self.backdrop.resize(bounds.x, bounds.y, bounds.w, bounds.h);
        self.panel_bounds.set(bounds);
        self.root.redraw();
    }

    /// A widget below the panel is being repainted in `damaged` (window
    /// coordinates). FLTK redraws only damaged widgets, so a terminal repainted
    /// under an open panel would be left painted over it (bands of terminal
    /// text and background across the card); the whole panel is redrawn after
    /// it, in the same flush.
    pub(super) fn repaint_over(&mut self, damaged: &[(i32, i32, i32, i32)]) {
        if !self.open.get() {
            return;
        }
        let b = self.panel_bounds.get();
        let hit = damaged
            .iter()
            .any(|&(x, y, w, h)| x < b.x + b.w + 6 && x + w > b.x - 6 && y < b.y + b.h + 8 && y + h > b.y - 6);
        if hit {
            self.panel.redraw();
        }
    }

    /// Hide the panel. The caller returns the keyboard to the console that had
    /// it once its own gates allow.
    pub(super) fn hide(&mut self) {
        if !self.open.replace(false) {
            return;
        }
        self.root.hide();
        // The area under the panel needs repainting by its owners.
        if let Some(mut parent) = self.root.parent() {
            parent.redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_stays_inside_the_window() {
        // Wide window: the panel sits at its anchor.
        let b = place_panel((1920, 1080), 312, 60, (700, 765), 12);
        assert_eq!(
            b,
            Bounds {
                x: 312,
                y: 60,
                w: 700,
                h: 765
            }
        );
        // The anchor too near the right edge is pulled back to fit.
        let b = place_panel((900, 800), 700, 60, (700, 765), 12);
        assert_eq!(b.x + b.w, 900 - 12);
        assert!(b.x >= 12);
        // A window narrower than the panel shrinks it to the margins.
        let b = place_panel((400, 800), 300, 60, (700, 765), 12);
        assert_eq!((b.x, b.w), (12, 376));
        // A short window shrinks the height, never below one pixel.
        let b = place_panel((1000, 300), 100, 60, (700, 765), 12);
        assert_eq!((b.y, b.h), (60, 228));
        let b = place_panel((1000, 40), 100, 60, (700, 765), 12);
        assert_eq!(b.h, 1);
    }

    #[test]
    fn only_an_opted_in_overlay_passes_an_admitted_press() {
        // The registration card dismisses on every outside press, a Search
        // project row included; the panels the search replaces pass it on.
        admit_presses(|x, _| x < 100);
        assert!(!OutsidePress::Dismisses.passes(50, 50));
        assert!(OutsidePress::PassesAdmitted.passes(50, 50));
        assert!(!OutsidePress::PassesAdmitted.passes(150, 50));
    }

    #[test]
    fn bounds_contain_their_interior_only() {
        let b = Bounds {
            x: 10,
            y: 20,
            w: 30,
            h: 40,
        };
        assert!(b.contains(10, 20));
        assert!(b.contains(39, 59));
        assert!(!b.contains(40, 20));
        assert!(!b.contains(10, 60));
        assert!(!b.contains(9, 30));
    }
}
