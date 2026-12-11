//! Picking a pane up by its header and dropping it somewhere else.
//!
//! The geometry (which drop zone lies under the pointer, where the pane would
//! land) is pure and tested below. The interaction keeps a snapshot of the work
//! area in a transient child window drawn above it: the terminals underneath are
//! never asked to repaint while the pointer moves, and the window is deleted
//! when the drag ends. The dragged pane's header keeps FLTK's pointer grab, so
//! the move and release events still reach it.

use super::pane_header::Rect;
use super::*;
use crate::pane_layout::{Edge, MoveTarget, DOCK_SHARE};
use crate::theme::tokens::tokens;
use fltk::{enums::Cursor, window::DoubleWindow};

/// How far the pointer travels from the press before the pane is picked up.
pub(super) const START_DISTANCE: i32 = 5;
/// Each side strip of a pane is this share of its width or height.
const ZONE_SHARE: f64 = 0.28;
/// The strips along the work area's edges are this share of its size.
const EDGE_SHARE: f64 = 0.08;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Zone {
    /// Dock on this side of the pane under the pointer.
    Side(Edge),
    /// Swap places with it.
    Center,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Landing {
    Pane(ConsoleId, Zone),
    Workspace(Edge),
}

impl Landing {
    pub(super) fn target(self) -> MoveTarget {
        match self {
            Landing::Pane(other, Zone::Side(edge)) => MoveTarget::Beside(other, edge),
            Landing::Pane(other, Zone::Center) => MoveTarget::Swap(other),
            Landing::Workspace(edge) => MoveTarget::Workspace(edge),
        }
    }
}

/// Whether the pointer has moved far enough from the press to pick the pane up.
pub(super) fn picked_up(press: (i32, i32), now: (i32, i32)) -> bool {
    let (dx, dy) = (now.0 - press.0, now.1 - press.1);
    dx * dx + dy * dy > START_DISTANCE * START_DISTANCE
}

/// The side strip of `rect` (each `share` of its size) the point is in, the
/// left and right strips taking the corners.
fn side(rect: Rect, share: f64, x: i32, y: i32) -> Option<Edge> {
    if !rect.contains(x, y) || rect.w <= 0 || rect.h <= 0 {
        return None;
    }
    let (fx, fy) = (
        f64::from(x - rect.x) / f64::from(rect.w),
        f64::from(y - rect.y) / f64::from(rect.h),
    );
    if fx < share {
        Some(Edge::Left)
    } else if fx >= 1.0 - share {
        Some(Edge::Right)
    } else if fy < share {
        Some(Edge::Above)
    } else if fy >= 1.0 - share {
        Some(Edge::Below)
    } else {
        None
    }
}

/// What a drop at `(x, y)` would do. `panes` are the visible panes' frames;
/// the dragged one has no zones of its own, and with fewer than two panes
/// there is nowhere to go.
pub(super) fn drop_at(
    work: Rect,
    panes: &[(ConsoleId, Rect)],
    dragged: ConsoleId,
    x: i32,
    y: i32,
) -> Option<Landing> {
    if panes.len() < 2 || !work.contains(x, y) {
        return None;
    }
    if let Some(edge) = side(work, EDGE_SHARE, x, y) {
        return Some(Landing::Workspace(edge));
    }
    let (id, rect) = panes.iter().find(|(_, rect)| rect.contains(x, y))?;
    if *id == dragged {
        return None;
    }
    let zone = side(*rect, ZONE_SHARE, x, y).map_or(Zone::Center, Zone::Side);
    Some(Landing::Pane(*id, zone))
}

fn share_of(length: i32, share: f64) -> i32 {
    ((f64::from(length) * share).round() as i32).clamp(1, length.max(1))
}

/// The strip of `rect` along `edge`, `share` of its size deep.
fn strip(rect: Rect, edge: Edge, share: f64) -> Rect {
    match edge {
        Edge::Left => Rect { w: share_of(rect.w, share), ..rect },
        Edge::Right => {
            let w = share_of(rect.w, share);
            Rect { x: rect.x + rect.w - w, w, ..rect }
        }
        Edge::Above => Rect { h: share_of(rect.h, share), ..rect },
        Edge::Below => {
            let h = share_of(rect.h, share);
            Rect { y: rect.y + rect.h - h, h, ..rect }
        }
    }
}

/// Where the dragged pane would land: half of the pane it docks beside, all of
/// the pane it swaps with, or the share of the work area a dock takes.
pub(super) fn preview(work: Rect, panes: &[(ConsoleId, Rect)], drop: Landing) -> Option<Rect> {
    match drop {
        Landing::Workspace(edge) => Some(strip(work, edge, DOCK_SHARE)),
        Landing::Pane(id, zone) => {
            let rect = panes.iter().find(|(pane, _)| *pane == id)?.1;
            Some(match zone {
                Zone::Center => rect,
                Zone::Side(edge) => strip(rect, edge, 0.5),
            })
        }
    }
}

/// The four strips drawn faintly over the pane under the pointer.
fn guides(rect: Rect) -> [Rect; 4] {
    let left = strip(rect, Edge::Left, ZONE_SHARE);
    let right = strip(rect, Edge::Right, ZONE_SHARE);
    let middle = Rect { x: left.x + left.w, w: (right.x - left.x - left.w).max(0), ..rect };
    [
        left,
        right,
        strip(middle, Edge::Above, ZONE_SHARE),
        strip(middle, Edge::Below, ZONE_SHARE),
    ]
}

/// An RGB capture `have` pixels across, brought to `want` points across by
/// taking the nearest pixel, when it holds a whole number of pixels per point.
/// Anything else (a capture already in points, or one that does not match its
/// size) is returned as it is, and `crop` refuses what does not fit.
fn capture_in_points(pixels: Vec<u8>, have: (i32, i32), want: (i32, i32)) -> (Vec<u8>, (i32, i32)) {
    let (hw, hh) = have;
    let (ww, wh) = want;
    if (hw, hh) == (ww, wh)
        || ww <= 0
        || wh <= 0
        || hw % ww != 0
        || hh % wh != 0
        || hw / ww != hh / wh
        || pixels.len() != (hw * hh * 3) as usize
    {
        return (pixels, have);
    }
    let factor = hw / ww;
    let mut out = Vec::with_capacity((ww * wh * 3) as usize);
    for y in 0..wh {
        for x in 0..ww {
            let at = (((y * factor) * hw + x * factor) * 3) as usize;
            out.extend_from_slice(&pixels[at..at + 3]);
        }
    }
    (out, want)
}

/// The `rect` part of an RGB image `size` big, or `None` when it does not fit.
fn crop(pixels: &[u8], (width, height): (i32, i32), rect: Rect) -> Option<Vec<u8>> {
    let inside = rect.x >= 0 && rect.y >= 0 && rect.w > 0 && rect.h > 0;
    if !inside
        || rect.x + rect.w > width
        || rect.y + rect.h > height
        || pixels.len() != (width * height * 3) as usize
    {
        return None;
    }
    let row = (rect.w * 3) as usize;
    let mut out = Vec::with_capacity(row * rect.h as usize);
    for y in rect.y..rect.y + rect.h {
        let at = ((y * width + rect.x) * 3) as usize;
        out.extend_from_slice(&pixels[at..at + row]);
    }
    Some(out)
}

// ---- pixels ---------------------------------------------------------------

/// Blends `colour` over `rect` of an RGB image `width` pixels wide, `alpha` of
/// 256 being opaque. Anything outside the image is skipped.
fn blend(pixels: &mut [u8], width: i32, rect: Rect, colour: theme::Rgb, alpha: u32) {
    let height = pixels.len() as i32 / (3 * width.max(1));
    let (x0, x1) = (rect.x.max(0), (rect.x + rect.w).min(width));
    let (y0, y1) = (rect.y.max(0), (rect.y + rect.h).min(height));
    let channels = [colour.0, colour.1, colour.2];
    for y in y0..y1 {
        for x in x0..x1 {
            let at = ((y * width + x) * 3) as usize;
            for (channel, ink) in channels.iter().enumerate() {
                let below = u32::from(pixels[at + channel]);
                pixels[at + channel] =
                    ((below * (256 - alpha) + u32::from(*ink) * alpha) / 256) as u8;
            }
        }
    }
}

fn outline(pixels: &mut [u8], width: i32, rect: Rect, colour: theme::Rgb, alpha: u32) {
    let thick = 2.min(rect.w / 2).min(rect.h / 2).max(0);
    if thick == 0 {
        return;
    }
    for edge in [Edge::Left, Edge::Right, Edge::Above, Edge::Below] {
        let line = match edge {
            Edge::Left => Rect { w: thick, ..rect },
            Edge::Right => Rect { x: rect.x + rect.w - thick, w: thick, ..rect },
            Edge::Above => Rect { h: thick, ..rect },
            Edge::Below => Rect { y: rect.y + rect.h - thick, h: thick, ..rect },
        };
        blend(pixels, width, line, colour, alpha);
    }
}

/// The picture under the chip: the snapshot with the guides of the pane under
/// the pointer and the preview of the landing place laid over it.
fn compose(
    base: &[u8],
    width: i32,
    work: Rect,
    panes: &[(ConsoleId, Rect)],
    drop: Option<Landing>,
) -> Vec<u8> {
    let mut pixels = base.to_vec();
    let t = tokens();
    let local = |rect: Rect| Rect { x: rect.x - work.x, y: rect.y - work.y, ..rect };
    if let Some(Landing::Pane(id, _)) = drop {
        if let Some((_, rect)) = panes.iter().find(|(pane, _)| *pane == id) {
            for guide in guides(*rect) {
                blend(&mut pixels, width, local(guide), t.accent_bright, 28);
            }
        }
    }
    if let Some(rect) = drop.and_then(|drop| preview(work, panes, drop)) {
        blend(&mut pixels, width, local(rect), t.accent_bright, 84);
        outline(&mut pixels, width, local(rect), t.accent_bright, 230);
    }
    pixels
}

// ---- the interaction -------------------------------------------------------

/// What the header's drag handling should do after a pointer move.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Motion {
    Ignored,
    /// The pointer left the press by enough: ask the main loop to start.
    Begin(ConsoleId),
    Moved,
}

/// How a release ended.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Release {
    /// No drag was running (a plain click, or one that never began).
    Click,
    Cancelled,
    Move(ConsoleId, MoveTarget),
}

struct Carried {
    console: ConsoleId,
    window: DoubleWindow,
    parent: Window,
    scene: Rc<RefCell<Scene>>,
}

struct Scene {
    work: Rect,
    panes: Vec<(ConsoleId, Rect)>,
    dragged: ConsoleId,
    base: Vec<u8>,
    composed: Vec<u8>,
    pointer: (i32, i32),
    drop: Option<Landing>,
    chip: String,
}

#[derive(Default)]
enum Phase {
    #[default]
    Idle,
    Pressed {
        console: ConsoleId,
        press: (i32, i32),
    },
    Requested {
        console: ConsoleId,
    },
    Active(Carried),
}

/// One drag at a time, owned by `Focus`.
#[derive(Default)]
pub(super) struct PaneDrag {
    phase: RefCell<Phase>,
    engaged: Cell<bool>,
}

impl PaneDrag {
    /// Between the pointer leaving the press and the drag ending: terminal input
    /// and pane commands stand still.
    pub(super) fn engaged(&self) -> bool {
        self.engaged.get()
    }

    pub(super) fn press(&self, console: ConsoleId, at: (i32, i32)) {
        *self.phase.borrow_mut() = Phase::Pressed { console, press: at };
    }

    pub(super) fn pressed(&self) -> bool {
        !matches!(*self.phase.borrow(), Phase::Idle)
    }

    /// The pointer moved to `at` (window coordinates) with the button down.
    pub(super) fn motion(&self, at: (i32, i32)) -> Motion {
        let scene = {
            let mut phase = self.phase.borrow_mut();
            match &mut *phase {
                Phase::Pressed { console, press } if picked_up(*press, at) => {
                    let console = *console;
                    *phase = Phase::Requested { console };
                    self.engaged.set(true);
                    return Motion::Begin(console);
                }
                Phase::Active(carried) => carried.scene.clone(),
                _ => return Motion::Ignored,
            }
        };
        let mut overlay = {
            let mut scene = scene.borrow_mut();
            scene.pointer = at;
            let drop = drop_at(scene.work, &scene.panes, scene.dragged, at.0, at.1);
            if drop != scene.drop {
                scene.drop = drop;
                scene.composed =
                    compose(&scene.base, scene.work.w, scene.work, &scene.panes, drop);
            }
            match &*self.phase.borrow() {
                Phase::Active(carried) => carried.window.clone(),
                _ => return Motion::Ignored,
            }
        };
        // No borrow is held while FLTK is asked to draw.
        overlay.redraw();
        Motion::Moved
    }

    /// Starts the drag the main loop was asked for: snapshots the work area,
    /// dims the pane being carried and lays the overlay window above it.
    /// `false` means the drag could not start and is over.
    pub(super) fn begin(
        &self,
        window: &mut Window,
        work: Rect,
        panes: Vec<(ConsoleId, Rect)>,
        console: ConsoleId,
        chip: String,
        at: (i32, i32),
    ) -> bool {
        let requested = matches!(*self.phase.borrow(), Phase::Requested { console: c } if c == console);
        let source = panes.iter().find(|(id, _)| *id == console).map(|(_, rect)| *rect);
        let (Some(source), true, true) = (source, requested, panes.len() > 1) else {
            self.cancel();
            return false;
        };
        // The whole window is read and cropped here: the toolkit's partial
        // capture copies a window's worth of bytes out of a part-sized buffer.
        let Ok(image) = draw::capture_window(window) else {
            self.cancel();
            return false;
        };
        // On a Retina display the capture holds two pixels per point in each
        // direction (`data_w` against `w`); the scene works in points.
        let (pixels, size) = capture_in_points(
            image.to_rgb_data(),
            (image.data_w(), image.data_h()),
            (image.w(), image.h()),
        );
        let Some(mut base) = crop(&pixels, size, work) else {
            self.cancel();
            return false;
        };
        let t = tokens();
        let local = Rect { x: source.x - work.x, y: source.y - work.y, ..source };
        blend(&mut base, work.w, local, t.window, 140);
        let drop = drop_at(work, &panes, console, at.0, at.1);
        let composed = compose(&base, work.w, work, &panes, drop);
        let scene = Rc::new(RefCell::new(Scene {
            work,
            panes,
            dragged: console,
            base,
            composed,
            pointer: at,
            drop,
            chip,
        }));
        let mut overlay = DoubleWindow::new(work.x, work.y, work.w, work.h, None);
        overlay.set_border(false);
        overlay.end();
        let drawn = scene.clone();
        overlay.draw(move |overlay| draw_scene(overlay, &drawn.borrow()));
        // The overlay passes nothing on: the header that holds the pointer grab
        // gets every event of the drag.
        overlay.handle(|_, _| true);
        window.add(&overlay);
        overlay.show();
        overlay.set_cursor(Cursor::Move);
        window.set_cursor(Cursor::Move);
        overlay.redraw();
        *self.phase.borrow_mut() = Phase::Active(Carried {
            console,
            window: overlay,
            parent: window.clone(),
            scene,
        });
        true
    }

    /// The button came up.
    pub(super) fn release(&self) -> Release {
        let phase = std::mem::take(&mut *self.phase.borrow_mut());
        self.engaged.set(false);
        match phase {
            Phase::Idle | Phase::Pressed { .. } => Release::Click,
            Phase::Requested { .. } => Release::Cancelled,
            Phase::Active(carried) => {
                let drop = carried.scene.borrow().drop;
                let console = carried.console;
                dispose(carried);
                match drop {
                    Some(drop) => Release::Move(console, drop.target()),
                    None => Release::Cancelled,
                }
            }
        }
    }

    /// Escape, a hidden window or a lost grab: drop nothing.
    pub(super) fn cancel(&self) {
        let phase = std::mem::take(&mut *self.phase.borrow_mut());
        self.engaged.set(false);
        if let Phase::Active(carried) = phase {
            dispose(carried);
        }
    }
}

/// While a pane is carried the keyboard belongs to the drag: Escape ends it
/// and no key reaches a terminal or a pane command.
pub(super) fn swallow_key(drag: &PaneDrag, event: Event) -> bool {
    if !drag.engaged() || !matches!(event, Event::KeyDown | Event::KeyUp | Event::Shortcut) {
        return false;
    }
    if event == Event::KeyDown && app::event_key() == Key::Escape {
        drag.cancel();
    }
    true
}

fn dispose(carried: Carried) {
    let mut window = carried.parent;
    let mut overlay = carried.window;
    overlay.hide();
    window.remove(&overlay);
    window.set_cursor(Cursor::Default);
    fltk::prelude::WidgetBase::delete(overlay);
    window.redraw();
}

fn draw_scene(overlay: &DoubleWindow, scene: &Scene) {
    let _ = draw::draw_image(
        &scene.composed,
        0,
        0,
        scene.work.w,
        scene.work.h,
        fltk::enums::ColorDepth::Rgb8,
    );
    let t = tokens();
    draw::set_font(theme::fonts::chrome_bold_font(), 13);
    let label = reader::fit_heading(&scene.chip, 220, |text| draw::measure(text, false).0);
    let (w, h) = (draw::measure(&label, false).0 + 24, 28);
    let x = (scene.pointer.0 - scene.work.x + 14).clamp(0, (overlay.w() - w).max(0));
    let y = (scene.pointer.1 - scene.work.y + 14).clamp(0, (overlay.h() - h).max(0));
    draw::set_draw_color(theme::color(t.popover));
    draw::draw_rounded_rectf(x, y, w, h, 6);
    draw::set_draw_color(theme::color(t.accent_bright));
    draw::draw_rounded_rect(x, y, w, h, 6);
    draw::set_draw_color(theme::color(t.text_strong));
    draw::draw_text2(&label, x, y, w, h, Align::Center | Align::Inside | Align::Clip);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_layout::Layout;

    fn make_ids(count: usize) -> Vec<ConsoleId> {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let mut all = vec![first];
        while all.len() < count {
            all.push(layout.split(first, Axis::Vertical).unwrap().0);
        }
        all
    }

    const WORK: Rect = Rect { x: 100, y: 50, w: 1000, h: 600 };

    fn two() -> (Vec<ConsoleId>, Vec<(ConsoleId, Rect)>) {
        let ids = make_ids(2);
        let panes = vec![
            (ids[0], Rect { x: 100, y: 50, w: 500, h: 600 }),
            (ids[1], Rect { x: 600, y: 50, w: 500, h: 600 }),
        ];
        (ids, panes)
    }

    #[test]
    fn the_pane_is_picked_up_only_past_five_pixels() {
        assert!(!picked_up((10, 10), (10, 10)));
        assert!(!picked_up((10, 10), (15, 10)));
        assert!(!picked_up((10, 10), (13, 14)));
        assert!(picked_up((10, 10), (16, 10)));
        assert!(picked_up((10, 10), (14, 14)));
        assert!(picked_up((10, 10), (10, 3)));
    }

    #[test]
    fn a_pane_has_four_side_strips_and_a_centre() {
        let (ids, panes) = two();
        // The right pane: x 600..1100 (strips 140 wide), y 50..650 (strips 168).
        let at = |x, y| drop_at(WORK, &panes, ids[0], x, y);
        let target = ids[1];
        assert_eq!(at(700, 300), Some(Landing::Pane(target, Zone::Side(Edge::Left))));
        assert_eq!(at(1000, 300), Some(Landing::Pane(target, Zone::Side(Edge::Right))));
        assert_eq!(at(850, 120), Some(Landing::Pane(target, Zone::Side(Edge::Above))));
        assert_eq!(at(850, 600), Some(Landing::Pane(target, Zone::Side(Edge::Below))));
        assert_eq!(at(850, 350), Some(Landing::Pane(target, Zone::Center)));
        // The strip ends exactly at 28%.
        assert_eq!(at(739, 350), Some(Landing::Pane(target, Zone::Side(Edge::Left))));
        assert_eq!(at(740, 350), Some(Landing::Pane(target, Zone::Center)));
        // A corner belongs to the left or right strip.
        assert_eq!(at(610, 200), Some(Landing::Pane(target, Zone::Side(Edge::Left))));
    }

    #[test]
    fn the_workspace_edges_win_over_the_pane_under_them() {
        let (ids, panes) = two();
        let at = |x, y| drop_at(WORK, &panes, ids[1], x, y);
        // 8% of 1000 is 80, of 600 is 48.
        assert_eq!(at(150, 300), Some(Landing::Workspace(Edge::Left)));
        assert_eq!(at(1050, 300), Some(Landing::Workspace(Edge::Right)));
        assert_eq!(at(500, 60), Some(Landing::Workspace(Edge::Above)));
        assert_eq!(at(500, 640), Some(Landing::Workspace(Edge::Below)));
        assert_eq!(at(181, 300), Some(Landing::Pane(ids[0], Zone::Side(Edge::Left))));
        // Over the carried pane itself only the workspace edges count.
        assert_eq!(at(850, 350), None);
        assert_eq!(at(850, 640), Some(Landing::Workspace(Edge::Below)));
    }

    #[test]
    fn nothing_accepts_a_drop_outside_the_work_area_or_with_one_pane() {
        let (ids, panes) = two();
        assert_eq!(drop_at(WORK, &panes, ids[0], 50, 300), None);
        assert_eq!(drop_at(WORK, &panes, ids[0], 700, 20), None);
        assert_eq!(drop_at(WORK, &panes, ids[0], 1100, 300), None);
        assert_eq!(drop_at(WORK, &panes[..1], ids[0], 700, 300), None);
    }

    #[test]
    fn the_preview_is_where_the_pane_would_land() {
        let (ids, panes) = two();
        let rect = |drop| preview(WORK, &panes, drop).unwrap();
        let pane = panes[1].1;
        assert_eq!(
            rect(Landing::Pane(ids[1], Zone::Side(Edge::Left))),
            Rect { x: 600, y: 50, w: 250, h: 600 }
        );
        assert_eq!(
            rect(Landing::Pane(ids[1], Zone::Side(Edge::Right))),
            Rect { x: 850, y: 50, w: 250, h: 600 }
        );
        assert_eq!(
            rect(Landing::Pane(ids[1], Zone::Side(Edge::Above))),
            Rect { x: 600, y: 50, w: 500, h: 300 }
        );
        assert_eq!(
            rect(Landing::Pane(ids[1], Zone::Side(Edge::Below))),
            Rect { x: 600, y: 350, w: 500, h: 300 }
        );
        assert_eq!(rect(Landing::Pane(ids[1], Zone::Center)), pane);
        assert_eq!(rect(Landing::Workspace(Edge::Left)), Rect { x: 100, y: 50, w: 300, h: 600 });
        assert_eq!(rect(Landing::Workspace(Edge::Right)), Rect { x: 800, y: 50, w: 300, h: 600 });
        assert_eq!(rect(Landing::Workspace(Edge::Above)), Rect { x: 100, y: 50, w: 1000, h: 180 });
        assert_eq!(rect(Landing::Workspace(Edge::Below)), Rect { x: 100, y: 470, w: 1000, h: 180 });
        let gone = Landing::Pane(make_ids(3)[2], Zone::Center);
        assert_eq!(preview(WORK, &panes, gone), None, "a pane that is not shown has no preview");
    }

    #[test]
    fn a_drop_names_the_layout_move_it_asks_for() {
        let (ids, _) = two();
        assert_eq!(
            Landing::Pane(ids[1], Zone::Side(Edge::Below)).target(),
            MoveTarget::Beside(ids[1], Edge::Below)
        );
        assert_eq!(Landing::Pane(ids[1], Zone::Center).target(), MoveTarget::Swap(ids[1]));
        assert_eq!(Landing::Workspace(Edge::Left).target(), MoveTarget::Workspace(Edge::Left));
    }

    #[test]
    fn a_press_that_never_moves_far_is_a_click_and_one_that_does_asks_to_begin() {
        let id = make_ids(1)[0];
        let drag = PaneDrag::default();
        assert_eq!(drag.motion((5, 5)), Motion::Ignored, "no press, nothing to move");
        drag.press(id, (100, 100));
        assert!(!drag.engaged());
        assert_eq!(drag.motion((103, 104)), Motion::Ignored, "5 px is not past the threshold");
        assert!(!drag.engaged());
        assert_eq!(drag.release(), Release::Click);
        drag.press(id, (100, 100));
        assert_eq!(drag.motion((100, 90)), Motion::Begin(id));
        assert!(drag.engaged(), "the keyboard and the pane commands stand still");
        assert_eq!(drag.motion((100, 80)), Motion::Ignored, "asked once");
        assert_eq!(drag.release(), Release::Cancelled, "released before the overlay existed");
        assert!(!drag.engaged());
        assert_eq!(drag.release(), Release::Click, "nothing is left held");
    }

    #[test]
    fn cancelling_ends_a_requested_drag_and_forgets_the_press() {
        let id = make_ids(1)[0];
        let drag = PaneDrag::default();
        drag.press(id, (0, 0));
        assert_eq!(drag.motion((40, 0)), Motion::Begin(id));
        drag.cancel();
        assert!(!drag.engaged());
        assert_eq!(drag.motion((80, 0)), Motion::Ignored);
        assert_eq!(drag.release(), Release::Click);
    }

    #[test]
    fn a_retina_capture_is_brought_back_to_points() {
        // 2 x 2 points held as 4 x 4 pixels: the pixel at (2x, 2y) of each point.
        let pixels: Vec<u8> = (0..4 * 4).flat_map(|n| [n as u8, 0, 0]).collect();
        let (out, size) = capture_in_points(pixels.clone(), (4, 4), (2, 2));
        assert_eq!(size, (2, 2));
        assert_eq!(out, vec![0, 0, 0, 2, 0, 0, 8, 0, 0, 10, 0, 0]);
        // Already in points, or a size that does not match: untouched.
        assert_eq!(capture_in_points(pixels.clone(), (4, 4), (4, 4)).1, (4, 4));
        assert_eq!(capture_in_points(pixels.clone(), (4, 4), (3, 3)).1, (4, 4));
        assert_eq!(capture_in_points(pixels[..10].to_vec(), (4, 4), (2, 2)).1, (4, 4));
    }

    #[test]
    fn cropping_keeps_the_rows_of_the_rectangle_and_refuses_one_that_does_not_fit() {
        let pixels: Vec<u8> = (0..4 * 3 * 3).map(|n| n as u8).collect();
        let rect = Rect { x: 1, y: 1, w: 2, h: 2 };
        assert_eq!(
            crop(&pixels, (4, 3), rect),
            Some(vec![15, 16, 17, 18, 19, 20, 27, 28, 29, 30, 31, 32])
        );
        assert_eq!(crop(&pixels, (4, 3), Rect { x: 3, ..rect }), None);
        assert_eq!(crop(&pixels, (4, 3), Rect { x: -1, ..rect }), None);
        assert_eq!(crop(&pixels[..10], (4, 3), rect), None);
    }

    #[test]
    fn blending_touches_only_its_rectangle_and_stays_inside_the_image() {
        let mut pixels = vec![200u8; 10 * 6 * 3];
        blend(&mut pixels, 10, Rect { x: 8, y: 4, w: 10, h: 10 }, (0, 0, 0), 128);
        assert_eq!(pixels[(4 * 10 + 8) * 3], 100);
        assert_eq!(pixels[(5 * 10 + 9) * 3 + 2], 100);
        assert_eq!(pixels[(4 * 10 + 7) * 3], 200);
        assert_eq!(pixels[(3 * 10 + 8) * 3], 200);
        blend(&mut pixels, 10, Rect { x: -5, y: -5, w: 100, h: 100 }, (0, 0, 0), 0);
        assert_eq!(pixels[0], 200, "zero alpha changes nothing");
    }

    #[test]
    fn the_composed_scene_tints_the_landing_place_and_leaves_the_rest() {
        let (ids, panes) = two();
        let base = vec![0u8; (WORK.w * WORK.h * 3) as usize];
        let plain = compose(&base, WORK.w, WORK, &panes, None);
        assert_eq!(plain, base);
        let drop = Landing::Pane(ids[1], Zone::Side(Edge::Left));
        let scene = compose(&base, WORK.w, WORK, &panes, Some(drop));
        let at = |x: i32, y: i32| scene[(((y - WORK.y) * WORK.w + (x - WORK.x)) * 3) as usize + 1];
        assert!(at(700, 300) > 0, "inside the half it would take");
        assert_eq!(at(300, 300), 0, "the other pane is untouched");
    }
}
