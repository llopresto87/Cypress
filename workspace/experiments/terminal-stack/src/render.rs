//! Minimal Alacritty grid presentation for the technical experiment.
//! This is not a complete terminal renderer.
use alacritty_terminal::{
    event::EventListener,
    grid::Dimensions,
    index::{Column, Line, Point},
    term::{
        cell::{Cell, Flags},
        color::Colors,
        point_to_viewport, Term,
    },
    vte::ansi::{Color as TerminalColor, CursorShape, NamedColor, Rgb},
};
use fltk::{
    draw,
    enums::{Align, Color, Font},
};

fn palette_rgb(
    input: TerminalColor,
    colors: &Colors,
    palette: &crate::terminal_palette::TerminalPalette,
) -> Rgb {
    let index = match input {
        TerminalColor::Named(named) => Some(named as usize),
        TerminalColor::Indexed(i) => Some(i as usize),
        TerminalColor::Spec(_) => None,
    };
    if let Some(rgb) = index.and_then(|i| colors[i]) {
        return rgb;
    }
    let rgb = match input {
        TerminalColor::Spec(rgb) => (rgb.r, rgb.g, rgb.b),
        TerminalColor::Named(NamedColor::Background) => palette.background,
        TerminalColor::Named(NamedColor::Cursor) => palette.cursor,
        TerminalColor::Named(named) if (named as usize) < 16 => palette.ansi[named as usize],
        TerminalColor::Named(_) => palette.foreground,
        TerminalColor::Indexed(i) if i < 16 => palette.ansi[i as usize],
        TerminalColor::Indexed(i) if i < 232 => {
            let n = i - 16;
            let channel = |x: u8| if x == 0 { 0 } else { 55 + x * 40 };
            (channel(n / 36), channel((n / 6) % 6), channel(n % 6))
        }
        TerminalColor::Indexed(i) => {
            let value = 8 + (i - 232) * 10;
            (value, value, value)
        }
    };
    Rgb {
        r: rgb.0,
        g: rgb.1,
        b: rgb.2,
    }
}

fn color(
    input: TerminalColor,
    colors: &Colors,
    palette: &crate::terminal_palette::TerminalPalette,
) -> Color {
    let rgb = palette_rgb(input, colors, palette);
    crate::theme::color((rgb.r, rgb.g, rgb.b))
}

pub(crate) fn queried_color(
    index: usize,
    colors: &Colors,
    palette: &crate::terminal_palette::TerminalPalette,
) -> Option<Rgb> {
    let input = match index {
        0..=255 => TerminalColor::Indexed(index as u8),
        index if index == NamedColor::Foreground as usize => {
            TerminalColor::Named(NamedColor::Foreground)
        }
        index if index == NamedColor::Background as usize => {
            TerminalColor::Named(NamedColor::Background)
        }
        index if index == NamedColor::Cursor as usize => TerminalColor::Named(NamedColor::Cursor),
        _ => return None,
    };
    Some(palette_rgb(input, colors, palette))
}

pub(crate) fn foreground(
    cell: &Cell,
    selected: bool,
    colors: &Colors,
    palette: &crate::terminal_palette::TerminalPalette,
) -> Color {
    if selected {
        return crate::theme::color(palette.selection_text);
    }
    let input = if cell.flags.contains(Flags::INVERSE) {
        cell.bg
    } else {
        cell.fg
    };
    let fg = palette_rgb(input, colors, palette);
    if !cell.flags.contains(Flags::DIM) {
        return crate::theme::color((fg.r, fg.g, fg.b));
    }

    // Bring the visible foreground one third toward its background. This
    // reduces contrast in both themes and keeps even a one-step RGB
    // difference distinct for the shared visibility checks.
    let background = background(cell, false, colors, palette).to_rgb();
    let (r, g, b) = crate::terminal_palette::faint((fg.r, fg.g, fg.b), background);
    crate::theme::color((r, g, b))
}

pub(crate) fn background(
    cell: &Cell,
    selected: bool,
    colors: &Colors,
    palette: &crate::terminal_palette::TerminalPalette,
) -> Color {
    if selected {
        crate::theme::color(palette.selection_background)
    } else if cell.flags.contains(Flags::INVERSE) {
        color(cell.fg, colors, palette)
    } else {
        color(cell.bg, colors, palette)
    }
}

fn block_cursor_text(cursor: Color, foreground: Color, background: Color) -> Color {
    if foreground == background {
        return cursor;
    }
    let luminance = |color: Color| {
        let linear = |channel: u8| {
            let channel = f64::from(channel) / 255.0;
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        let (red, green, blue) = color.to_rgb();
        0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
    };
    let cursor = luminance(cursor) + 0.05;
    let original = luminance(background) + 0.05;
    if cursor.max(original) / cursor.min(original) >= 4.5 {
        background
    } else if cursor / 0.05 >= 1.05 / cursor {
        Color::Black
    } else {
        Color::White
    }
}

/// `block_cursor_text` over plain RGB values, for the palette contrast tests.
#[cfg(test)]
pub(crate) fn block_cursor_text_rgb(
    cursor: crate::theme::Rgb,
    foreground: crate::theme::Rgb,
    background: crate::theme::Rgb,
) -> crate::theme::Rgb {
    block_cursor_text(
        crate::theme::color(cursor),
        crate::theme::color(foreground),
        crate::theme::color(background),
    )
    .to_rgb()
}

fn cursor_span(shape: CursorShape, flags: Flags) -> i32 {
    if matches!(
        shape,
        CursorShape::Block | CursorShape::HollowBlock | CursorShape::Underline
    ) && flags.contains(Flags::WIDE_CHAR)
    {
        2
    } else {
        1
    }
}

const CURSOR_BLINK_PHASE: std::time::Duration = std::time::Duration::from_millis(500);

#[derive(Default)]
pub(crate) struct CursorBlink {
    phase: Option<BlinkPhase>,
}

struct BlinkPhase {
    shape: CursorShape,
    /// Where the cursor was; a move restarts the blink with the cursor shown,
    /// so a cursor being moved (held arrow keys) is never caught in its off phase.
    point: alacritty_terminal::index::Point,
    deadline: std::time::Instant,
    visible: bool,
}

impl CursorBlink {
    pub(crate) fn update<T: EventListener>(
        &mut self,
        now: std::time::Instant,
        term: &Term<T>,
        focused: bool,
        viewport_pixels: (i32, i32),
        text: crate::terminal_geometry::TextSize,
    ) -> bool {
        let previously_visible = self.visible();
        if !focused || !term.cursor_style().blinking {
            self.phase = None;
            return !previously_visible;
        }
        let content = term.renderable_content();
        let cursor = content.cursor;
        let onscreen = point_to_viewport(content.display_offset, cursor.point).is_some_and(|p| {
            (p.column.0 as i32) * text.cell_width() < viewport_pixels.0
                && (p.line as i32) * text.cell_height() < viewport_pixels.1
        });
        if !onscreen || cursor.shape == CursorShape::Hidden {
            self.phase = None;
        } else {
            match &mut self.phase {
                Some(phase) if phase.shape == cursor.shape && phase.point == cursor.point => {
                    if now >= phase.deadline {
                        phase.visible = !phase.visible;
                        phase.deadline = now + CURSOR_BLINK_PHASE;
                    }
                }
                _ => {
                    self.phase = Some(BlinkPhase {
                        shape: cursor.shape,
                        point: cursor.point,
                        deadline: now + CURSOR_BLINK_PHASE,
                        visible: true,
                    });
                }
            }
        }
        self.visible() != previously_visible
    }

    pub(crate) fn visible(&self) -> bool {
        self.phase.as_ref().is_none_or(|phase| phase.visible)
    }

    pub(crate) fn deadline(&self) -> Option<std::time::Instant> {
        self.phase.as_ref().map(|phase| phase.deadline)
    }
}

fn cell_font(flags: Flags) -> Font {
    match (flags.contains(Flags::BOLD), flags.contains(Flags::ITALIC)) {
        (false, false) => Font::Courier,
        (true, false) => Font::CourierBold,
        (false, true) => Font::CourierItalic,
        (true, true) => Font::CourierBoldItalic,
    }
}

fn draw_light_box_line(character: char, x: i32, y: i32, width: i32, height: i32) -> bool {
    const LEFT: u8 = 1;
    const RIGHT: u8 = 2;
    const TOP: u8 = 4;
    const BOTTOM: u8 = 8;
    let edges = match character {
        '─' => LEFT | RIGHT,
        '│' => TOP | BOTTOM,
        '┌' => RIGHT | BOTTOM,
        '┐' => LEFT | BOTTOM,
        '└' => RIGHT | TOP,
        '┘' => LEFT | TOP,
        '├' => TOP | RIGHT | BOTTOM,
        '┤' => TOP | LEFT | BOTTOM,
        '┬' => LEFT | RIGHT | BOTTOM,
        '┴' => LEFT | RIGHT | TOP,
        '┼' => LEFT | RIGHT | TOP | BOTTOM,
        _ => return false,
    };
    let mid_x = width / 2;
    let mid_y = height / 2;
    if edges & (LEFT | RIGHT) != 0 {
        let start = if edges & LEFT != 0 { 0 } else { mid_x };
        let end = if edges & RIGHT != 0 { width } else { mid_x + 1 };
        draw::draw_rectf(x + start, y + mid_y, end - start, 1);
    }
    if edges & (TOP | BOTTOM) != 0 {
        let start = if edges & TOP != 0 { 0 } else { mid_y };
        let end = if edges & BOTTOM != 0 {
            height
        } else {
            mid_y + 1
        };
        draw::draw_rectf(x + mid_x, y + start, 1, end - start);
    }
    true
}

fn draw_underline(flags: Flags, origin: i32, x: i32, y: i32, width: i32) {
    // All patterns share the grid origin so runs stay continuous from cell
    // to cell, including wide glyphs. y is the ordinary underline baseline.
    let left = x - origin;
    if flags.contains(Flags::UNDERCURL) {
        let wave = [0, 1, 2, 2, 1, 0];
        for offset in 0..width {
            let height = wave[((left + offset) % 6) as usize];
            draw::draw_rectf(x + offset, y - 2 + height, 1, 1);
        }
    } else if flags.intersects(Flags::DOTTED_UNDERLINE | Flags::DASHED_UNDERLINE) {
        let (period, ink) = if flags.contains(Flags::DOTTED_UNDERLINE) {
            (3, 1)
        } else {
            (6, 4)
        };
        let right = left + width;
        for start in (left - left % period..right).step_by(period as usize) {
            let end = (start + ink).min(right);
            let start = start.max(left);
            if start < end {
                draw::draw_rectf(origin + start, y, end - start, 1);
            }
        }
    } else {
        draw::draw_rectf(x, y, width, 1);
        if flags.contains(Flags::DOUBLE_UNDERLINE) {
            draw::draw_rectf(x, y - 2, width, 1);
        }
    }
}

/// A small box with an arrow leaving its top-right corner, the mark of a
/// link that opens elsewhere. Drawn with lines inside one blank cell.
fn draw_external_link_mark(x: i32, y: i32, cell_width: i32, cell_height: i32) {
    let size = (cell_width - 2).clamp(5, 11).min(cell_height - 4);
    let left = x + (cell_width - size) / 2;
    let top = y + (cell_height - size) / 2;
    let right = left + size - 1;
    let bottom = top + size - 1;
    let third = size / 3;
    // The box, open at the top-right where the arrow leaves it.
    draw::draw_line(left, top + third, left, bottom);
    draw::draw_line(left, bottom, right - third, bottom);
    draw::draw_line(right - third, bottom, right - third, top + third + 1);
    draw::draw_line(left, top + third, left + third, top + third);
    // The arrow: a diagonal and its two barbs.
    draw::draw_line(left + third, bottom - third, right, top);
    draw::draw_line(right, top, right - third, top);
    draw::draw_line(right, top, right, top + third);
}

/// The grid is traversed without copying scrollback. Drawing each occupied
/// cell is intentionally simple; it still needs measurement and optimization.
pub fn grid<T: EventListener>(
    term: &Term<T>,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    text: crate::terminal_geometry::TextSize,
    selected: bool,
) {
    grid_impl(
        term,
        x,
        y,
        width,
        height,
        text,
        selected,
        &crate::terminal_links::Overlay::NONE,
        false,
    );
}

/// `grid` plus the link affordance for recognized references: bold, underline
/// and the link colour on every span, and a filled highlight with a small
/// external-link mark on the hovered one. The overlay changes only how the
/// cells are painted; the grid, selection and copied text are untouched.
pub fn grid_with_links<T: EventListener>(
    term: &Term<T>,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    text: crate::terminal_geometry::TextSize,
    selected: bool,
    links: &crate::terminal_links::Overlay<'_>,
) {
    let _paint = crate::bench::PaintTimer::start();
    grid_impl(
        term,
        x,
        y,
        width,
        height,
        text,
        selected,
        links,
        crate::render_fast::available(),
    );
}

/// `grid_with_links` with the painter chosen: `fast` composes rows in one
/// buffer from cached glyph masks (`render_fast`), otherwise every glyph is a
/// separate text draw. Both produce the same pixels.
#[allow(clippy::too_many_arguments)]
pub(crate) fn grid_impl<T: EventListener>(
    term: &Term<T>,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    text: crate::terminal_geometry::TextSize,
    selected: bool,
    links: &crate::terminal_links::Overlay<'_>,
    fast: bool,
) {
    grid_rows(term, x, y, width, height, text, selected, links, fast, None);
}

/// Visit just the rows that need per-cell drawing, in display order. Walking
/// display_iter twice and rejecting individual cells still visits the entire
/// grid for a blink, or even when the row buffer paints everything.
fn per_cell_rows<'a, T: EventListener>(
    term: &'a Term<T>,
    columns: i32,
    include: impl Fn(i32) -> bool + 'a,
) -> impl Iterator<Item = (i32, alacritty_terminal::grid::Indexed<&'a Cell>)> + 'a {
    let grid = term.grid();
    let offset = grid.display_offset() as i32;
    (0..term.screen_lines() as i32)
        .filter(move |&row| include(row))
        .flat_map(move |row| {
            let line = Line(row - offset);
            let cells = &grid[line];
            (0..columns).map(move |column| {
                let column = Column(column as usize);
                let cell = alacritty_terminal::grid::Indexed {
                    point: Point::new(line, column),
                    cell: &cells[column],
                };
                (row, cell)
            })
        })
}

/// `grid_impl` limited to the viewport rows `rows` marks (None: all of them).
/// A limited paint first fills each of its row bands with the default
/// background, which is what a full paint shows under the cells (the pane
/// fill, or the changed default background over it), and then paints those
/// rows exactly as a full paint does; the partial-repaint fixture holds the
/// two to the same pixels.
#[allow(clippy::too_many_arguments)]
pub(crate) fn grid_rows<T: EventListener>(
    term: &Term<T>,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    text: crate::terminal_geometry::TextSize,
    selected: bool,
    links: &crate::terminal_links::Overlay<'_>,
    fast: bool,
    rows: Option<&[bool]>,
) {
    let cell_width = text.cell_width();
    let cell_height = text.cell_height();
    let paint_row = |row: i32| {
        rows.is_none_or(|rows| usize::try_from(row).is_ok_and(|row| rows.get(row).copied().unwrap_or(false)))
    };
    crate::terminal_palette::sync_slots();
    let palette = &crate::terminal_palette::current();
    let content = term.renderable_content();
    let (content_colors, content_selection) = (content.colors, content.selection);
    let cursor = content.cursor;
    let cursor_color = color(
        TerminalColor::Named(NamedColor::Cursor),
        content.colors,
        palette,
    );
    let cursor_rect = if selected && cursor.shape != CursorShape::Hidden {
        point_to_viewport(content.display_offset, cursor.point).map(|point| {
            let flags = term.grid()[cursor.point.line][cursor.point.column].flags;
            let px = x + cursor.point.column.0 as i32 * cell_width;
            let py = y + point.line as i32 * cell_height;
            let cursor_width = cell_width * cursor_span(cursor.shape, flags);
            (px, py, cursor_width)
        })
    } else {
        None
    };
    let block_cursor = cursor_rect.is_some() && cursor.shape == CursorShape::Block;
    // Rows the row buffer paints. The hovered link row (rounded highlight) and
    // a block cursor spilling past the last visible column keep the per-cell
    // painter.
    let visible_columns = (0..term.columns())
        .take_while(|column| x + *column as i32 * cell_width < x + width)
        .count() as i32;
    let row_width = visible_columns * cell_width;
    let hovers = crate::terminal_links::hover_segments(links, term.columns());
    let hover_rows: Vec<i32> = hovers
        .iter()
        .map(|hover| hover.line + content.display_offset as i32)
        .collect();
    let fast_row = |row: i32| {
        fast && paint_row(row) && !hover_rows.contains(&row)
            && !cursor_rect.is_some_and(|(px, py, span)| {
                block_cursor && py == y + row * cell_height && px + span > x + row_width
            })
    };
    draw::push_clip(x, y, width, height);
    draw::set_font(Font::Courier, text.points());
    // Paint backgrounds before glyphs, so the trailing cell of a wide glyph
    // cannot erase the right half of the glyph when its background is colored.
    let default_background = color(
        TerminalColor::Named(NamedColor::Background),
        content.colors,
        palette,
    );
    // The PTY grid can be smaller than its pixel viewport during resize or
    // because cell dimensions do not divide it evenly.
    if rows.is_some() {
        draw::set_draw_color(default_background);
        for row in 0..term.screen_lines() as i32 {
            let top = y + row * cell_height;
            if top >= y + height {
                break;
            }
            if paint_row(row) {
                draw::draw_rectf(x, top, width, cell_height);
            }
        }
    } else if default_background != crate::theme::color(palette.background) {
        draw::set_draw_color(default_background);
        draw::draw_rectf(x, y, width, height);
    }
    let mut run: Option<(i32, i32, i32, Color)> = None;
    let paint_run = |(left, right, y, color)| {
        draw::set_draw_color(color);
        draw::draw_rectf(left, y, right - left, cell_height);
    };
    let slow_cells = || {
        per_cell_rows(term, visible_columns, |row| {
            row * cell_height < height && paint_row(row) && !fast_row(row)
        })
    };
    for (row, cell) in slow_cells() {
        let px = x + cell.point.column.0 as i32 * cell_width;
        let py = y + row * cell_height;
        let in_selection = content.selection.as_ref().is_some_and(|selection| {
            selection.contains_cell(&cell, content.cursor.point, CursorShape::Hidden)
        });
        let bg = background(&cell, in_selection, content.colors, palette);
        if bg == default_background {
            continue;
        }
        let right = px + cell_width;
        if let Some((_, end, previous_y, previous_bg)) = run.as_mut() {
            if *end == px && *previous_y == py && *previous_bg == bg {
                *end = right;
                continue;
            }
        }
        if let Some(previous) = run.replace((px, right, py, bg)) {
            paint_run(previous);
        }
    }
    if let Some(run) = run {
        paint_run(run);
    }
    for hover in hovers.iter().copied() {
        // Behind the glyphs, under the block cursor (which is painted next).
        let row = hover.line + content.display_offset as i32;
        if row >= 0 && paint_row(row) {
            let left = x + hover.start as i32 * cell_width;
            let top = y + row * cell_height;
            let fill = crate::terminal_links::highlight_fill(palette.background, palette.link);
            draw::set_draw_color(crate::theme::color(fill));
            draw::draw_rounded_rectf(
                left,
                top + 1,
                (hover.end - hover.start) as i32 * cell_width,
                (cell_height - 2).max(1),
                3,
            );
        }
    }
    if let Some((px, py, cursor_width)) = cursor_rect.filter(|_| block_cursor) {
        let row = (py - y) / cell_height;
        if !fast_row(row) && paint_row(row) {
            draw::set_draw_color(cursor_color);
            draw::draw_rectf(px, py, cursor_width, cell_height);
        }
    }
    let link_color = crate::theme::color(palette.link);
    let full_screen_program = term.mode().intersects(
        alacritty_terminal::term::TermMode::MOUSE_MODE
            | alacritty_terminal::term::TermMode::ALT_SCREEN,
    );
    let legible = |link: Color, background: Color| {
        crate::terminal_palette::contrast(link.to_rgb(), background.to_rgb()) >= 4.5
    };
    let mut next_span = 0usize;
    let mut grapheme = String::new();
    let mut font = Font::Courier;
    for (row, cell) in slow_cells() {
        let px = x + cell.point.column.0 as i32 * cell_width;
        let py = y + row * cell_height;
        if cell.c.is_control()
            || cell.flags.intersects(
                Flags::HIDDEN | Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER,
            )
        {
            continue;
        }
        let decorated = cell
            .flags
            .intersects(Flags::ALL_UNDERLINES | Flags::STRIKEOUT);
        if cell.c == ' ' && !decorated {
            continue;
        }
        let in_selection = content.selection.as_ref().is_some_and(|selection| {
            selection.contains_cell(&cell, content.cursor.point, CursorShape::Hidden)
        });
        let mut fg = foreground(&cell, in_selection, content.colors, palette);
        let bg = background(&cell, in_selection, content.colors, palette);
        // Quartz can leave antialiasing pixels even when text and its
        // backing rectangle use the same RGB value.
        if fg == bg {
            continue;
        }
        let on_block_cursor = block_cursor && cell.point == cursor.point;
        // Spans arrive in display order, as the cells do: advance past those
        // already behind this cell instead of searching.
        while links.spans.get(next_span).is_some_and(|span| {
            span.line < cell.point.line.0
                || (span.line == cell.point.line.0 && span.end <= cell.point.column.0)
        }) {
            next_span += 1;
        }
        let linked = links.spans.get(next_span).is_some_and(|span| {
            crate::terminal_links::covers(span, cell.point.line.0, cell.point.column.0)
        });
        if linked && !in_selection && !on_block_cursor && !cell.flags.contains(Flags::INVERSE) {
            // Text in the program's default colour takes the link colour. A
            // colour the program chose stays its own in a shell; a full-screen
            // program colours nearly everything, so there the link colour
            // replaces it wherever it stays legible on the cell's own
            // background.
            if cell.fg == TerminalColor::Named(NamedColor::Foreground)
                || (full_screen_program && legible(link_color, bg))
            {
                fg = link_color;
            }
        }
        let flags = if linked {
            cell.flags | Flags::BOLD
        } else {
            cell.flags
        };
        if on_block_cursor {
            fg = block_cursor_text(cursor_color, fg, bg);
        }
        let span = if cell.flags.contains(Flags::WIDE_CHAR) {
            2
        } else {
            1
        };
        let glyph_width = cell_width * span;
        draw::set_draw_color(fg);
        let box_line = matches!(cell.c, '─'..='┼')
            && !cell
                .flags
                .intersects(Flags::BOLD | Flags::ITALIC | Flags::WIDE_CHAR)
            && cell.zerowidth().is_none()
            && draw_light_box_line(cell.c, px, py, glyph_width, cell_height);
        if cell.c != ' ' && !box_line {
            grapheme.clear();
            grapheme.push(cell.c);
            if let Some(extra) = cell.zerowidth() {
                grapheme.extend(extra.iter());
            }
            let next_font = cell_font(flags);
            if next_font != font {
                draw::set_font(next_font, text.points());
                font = next_font;
            }
            draw::draw_text2(
                &grapheme,
                px,
                py,
                glyph_width,
                cell_height,
                Align::Left | Align::Inside | Align::Clip,
            );
        }
        if cell.flags.intersects(Flags::ALL_UNDERLINES) {
            if let Some(underline) = cell.underline_color() {
                if !in_selection && !on_block_cursor {
                    draw::set_draw_color(color(underline, content.colors, palette));
                }
            }
            draw_underline(cell.flags, x, px, py + cell_height - 2, glyph_width);
        } else if linked {
            // The affordance underline: a plain line in the glyph colour.
            draw_underline(Flags::UNDERLINE, x, px, py + cell_height - 2, glyph_width);
        }
        if cell.flags.contains(Flags::STRIKEOUT) {
            draw::set_draw_color(fg);
            draw::draw_rectf(px, py + cell_height / 2, glyph_width, 1);
        }
    }
    if fast {
        fast_rows(
            term,
            &FastContext {
                x,
                y,
                width,
                height,
                text,
                palette,
                links,
                cursor,
                cursor_color,
                cursor_rect,
                block_cursor,
                default_background,
                link_color,
                full_screen_program,
                visible_columns,
                colors: content_colors,
                selection: content_selection,
                display_offset: content.display_offset,
            },
            &fast_row,
        );
    }
    if font != Font::Courier {
        draw::set_font(Font::Courier, text.points());
    }
    // The external-link mark follows the last row of a wrapped reference.
    if let Some(hover) = hovers.last().copied() {
        let row = hover.line + content.display_offset as i32;
        let blank_after = hover.end < term.columns()
            && row >= 0
            && term.grid()[Point::new(Line(hover.line), Column(hover.end))].c == ' ';
        let left = x + hover.end as i32 * cell_width;
        if blank_after && left + cell_width <= x + width && paint_row(row) {
            draw::set_draw_color(link_color);
            draw_external_link_mark(left, y + row * cell_height, cell_width, cell_height);
        }
    }
    if let Some((px, py, cursor_width)) =
        cursor_rect.filter(|(_, py, _)| !block_cursor && paint_row((py - y) / cell_height))
    {
        draw::set_draw_color(cursor_color);
        match cursor.shape {
            CursorShape::Underline => draw::draw_line(
                px,
                py + cell_height - 2,
                px + cursor_width - 1,
                py + cell_height - 2,
            ),
            CursorShape::Beam => draw::draw_line(px, py, px, py + cell_height - 1),
            CursorShape::HollowBlock => draw::draw_rect(px, py, cursor_width, cell_height),
            CursorShape::Hidden | CursorShape::Block => {}
        }
    }
    draw::pop_clip();
}

struct FastContext<'a, 'b> {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    text: crate::terminal_geometry::TextSize,
    palette: &'a crate::terminal_palette::TerminalPalette,
    links: &'a crate::terminal_links::Overlay<'b>,
    cursor: alacritty_terminal::term::RenderableCursor,
    cursor_color: Color,
    cursor_rect: Option<(i32, i32, i32)>,
    block_cursor: bool,
    default_background: Color,
    link_color: Color,
    full_screen_program: bool,
    visible_columns: i32,
    colors: &'a Colors,
    selection: Option<alacritty_terminal::selection::SelectionRange>,
    display_offset: usize,
}

/// What still has to be drawn over a composed row, in per-cell order.
enum RowOverlay {
    BoxLine { color: Color, character: char, x: i32, width: i32 },
    Text { color: Color, text: String, font: Font, x: i32, width: i32 },
    Underline { color: Color, flags: Flags, x: i32, width: i32 },
    Strike { color: Color, x: i32, width: i32 },
}

/// The rows `fast_row` accepts, composed in one buffer each; see `render_fast`.
/// This mirrors the background pass and glyph pass of `grid_impl` cell for
/// cell: any change to their colour or skip rules belongs in both, and the
/// offscreen fast-paint fixture holds them to the same pixels.
fn fast_rows<T: EventListener>(
    term: &Term<T>,
    c: &FastContext<'_, '_>,
    fast_row: &dyn Fn(i32) -> bool,
) {
    let cell_width = c.text.cell_width();
    let cell_height = c.text.cell_height();
    let rgb = |color: Color| color.to_rgb();
    let offset = c.display_offset as i32;
    let row_width = c.visible_columns * cell_width;
    let mut overlays: Vec<(i32, RowOverlay)> = Vec::new();
    let legible = |link: Color, background: Color| {
        crate::terminal_palette::contrast(link.to_rgb(), background.to_rgb()) >= 4.5
    };
    // Link spans and rows are both in display order, even across skipped rows.
    let mut next_span = 0usize;
    let mut grapheme_tail = String::new();
    for row in 0..term.screen_lines() as i32 {
        let py = c.y + row * cell_height;
        if py >= c.y + c.height {
            break;
        }
        if !fast_row(row) {
            continue;
        }
        let line = Line(row - offset);
        let mut buffer = crate::render_fast::Row::take(
            c.x,
            py,
            row_width,
            cell_height,
            rgb(c.default_background),
        );
        let cell_at = |column: i32| {
            let cell = &term.grid()[line][Column(column as usize)];
            alacritty_terminal::grid::Indexed {
                point: Point::new(line, Column(column as usize)),
                cell,
            }
        };
        let selected = |cell: &alacritty_terminal::grid::Indexed<&Cell>| {
            c.selection.as_ref().is_some_and(|selection| {
                selection.contains_cell(cell, c.cursor.point, CursorShape::Hidden)
            })
        };
        for column in 0..c.visible_columns {
            let cell = cell_at(column);
            let bg = background(&cell, selected(&cell), c.colors, c.palette);
            if bg != c.default_background {
                buffer.fill(column * cell_width, (column + 1) * cell_width, rgb(bg));
            }
        }
        if let Some((px, cursor_y, cursor_width)) = c.cursor_rect.filter(|_| c.block_cursor) {
            if cursor_y == py {
                buffer.fill(px - c.x, px - c.x + cursor_width, rgb(c.cursor_color));
            }
        }
        for column in 0..c.visible_columns {
            let cell = cell_at(column);
            if cell.c.is_control()
                || cell.flags.intersects(
                    Flags::HIDDEN | Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER,
                )
            {
                continue;
            }
            let decorated = cell
                .flags
                .intersects(Flags::ALL_UNDERLINES | Flags::STRIKEOUT);
            if cell.c == ' ' && !decorated {
                continue;
            }
            let in_selection = selected(&cell);
            let mut fg = foreground(&cell, in_selection, c.colors, c.palette);
            let bg = background(&cell, in_selection, c.colors, c.palette);
            if fg == bg {
                continue;
            }
            let on_block_cursor = c.block_cursor && cell.point == c.cursor.point;
            while c.links.spans.get(next_span).is_some_and(|span| {
                span.line < cell.point.line.0
                    || (span.line == cell.point.line.0 && span.end <= cell.point.column.0)
            }) {
                next_span += 1;
            }
            let linked = c.links.spans.get(next_span).is_some_and(|span| {
                crate::terminal_links::covers(span, cell.point.line.0, cell.point.column.0)
            });
            if linked && !in_selection && !on_block_cursor && !cell.flags.contains(Flags::INVERSE) {
                if cell.fg == TerminalColor::Named(NamedColor::Foreground)
                    || (c.full_screen_program && legible(c.link_color, bg))
                {
                    fg = c.link_color;
                }
            }
            let flags = if linked {
                cell.flags | Flags::BOLD
            } else {
                cell.flags
            };
            if on_block_cursor {
                fg = block_cursor_text(c.cursor_color, fg, bg);
            }
            let span = if cell.flags.contains(Flags::WIDE_CHAR) { 2 } else { 1 };
            let glyph_width = cell_width * span;
            let left = column * cell_width;
            let box_line = matches!(cell.c, '─'..='┼')
                && !cell
                    .flags
                    .intersects(Flags::BOLD | Flags::ITALIC | Flags::WIDE_CHAR)
                && cell.zerowidth().is_none()
                && light_box_line_supported(cell.c);
            if box_line {
                overlays.push((py, RowOverlay::BoxLine {
                    color: fg,
                    character: cell.c,
                    x: left,
                    width: glyph_width,
                }));
            } else if cell.c != ' ' {
                grapheme_tail.clear();
                if let Some(extra) = cell.zerowidth() {
                    grapheme_tail.extend(extra.iter());
                }
                let font = cell_font(flags);
                if !buffer.glyph(
                    left,
                    glyph_width,
                    cell.c,
                    &grapheme_tail,
                    font,
                    flags.contains(Flags::BOLD),
                    flags.contains(Flags::ITALIC),
                    c.text.points(),
                    rgb(fg),
                ) {
                    let mut text = String::new();
                    text.push(cell.c);
                    text.push_str(&grapheme_tail);
                    overlays.push((py, RowOverlay::Text {
                        color: fg,
                        text,
                        font,
                        x: left,
                        width: glyph_width,
                    }));
                }
            }
            if cell.flags.intersects(Flags::ALL_UNDERLINES) {
                let mut color_now = fg;
                if let Some(underline) = cell.underline_color() {
                    if !in_selection && !on_block_cursor {
                        color_now = color(underline, c.colors, c.palette);
                    }
                }
                overlays.push((py, RowOverlay::Underline {
                    color: color_now,
                    flags: cell.flags,
                    x: left,
                    width: glyph_width,
                }));
            } else if linked {
                overlays.push((py, RowOverlay::Underline {
                    color: fg,
                    flags: Flags::UNDERLINE,
                    x: left,
                    width: glyph_width,
                }));
            }
            if cell.flags.contains(Flags::STRIKEOUT) {
                overlays.push((py, RowOverlay::Strike {
                    color: fg,
                    x: left,
                    width: glyph_width,
                }));
            }
        }
        buffer.finish();
    }
    // Rows reach the surface in runs; what is drawn over a row comes after.
    crate::render_fast::flush();
    for (py, overlay) in overlays.drain(..) {
        match overlay {
            RowOverlay::BoxLine {
                color,
                character,
                x,
                width,
            } => {
                draw::set_draw_color(color);
                draw_light_box_line(character, c.x + x, py, width, cell_height);
            }
            RowOverlay::Text {
                color,
                text,
                font,
                x,
                width,
            } => {
                draw::set_draw_color(color);
                draw::set_font(font, c.text.points());
                draw::draw_text2(
                    &text,
                    c.x + x,
                    py,
                    width,
                    cell_height,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }
            RowOverlay::Underline {
                color,
                flags,
                x,
                width,
            } => {
                draw::set_draw_color(color);
                draw_underline(flags, c.x, c.x + x, py + cell_height - 2, width);
            }
            RowOverlay::Strike { color, x, width } => {
                draw::set_draw_color(color);
                draw::draw_rectf(c.x + x, py + cell_height / 2, width, 1);
            }
        }
    }
    draw::set_font(Font::Courier, c.text.points());
}

fn light_box_line_supported(character: char) -> bool {
    matches!(
        character,
        '─' | '│' | '┌' | '┐' | '└' | '┘' | '├' | '┤' | '┬' | '┴' | '┼'
    )
}

/// The row-buffer painter (`render_fast`) must produce the very pixels of the
/// per-cell painter. Every case below is painted both ways into offscreen
/// surfaces and compared byte for byte; a difference fails the fixture with the
/// case name and the first differing pixel. Cases cover text styles, colour
/// kinds, wide and combining text, box lines, decorations, links with and
/// without hover, a selection, block cursors (on a wide cell, in the last
/// column), a changed default background, a partial last column, scrollback
/// and many glyphs.
pub(crate) fn offscreen_fast_paint_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use crate::hit_test::LinkSpan;
    use crate::terminal_links::Overlay;
    use alacritty_terminal::{
        index::Side,
        selection::{Selection, SelectionType},
    };
    use fltk::prelude::ImageExt;
    use std::time::Instant;

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let (cw, ch) = (text.cell_width(), text.cell_height());
    let (columns, lines) = (64usize, 16usize);
    let mut stream = String::new();
    stream.push_str("Plain ASCII: !\"#$%&'()*+,-./0123456789:;<=>?@ ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_` abcdefghijklmnopqrstuvwxyz{|}~\r\n");
    stream.push_str("\x1b[1mbold\x1b[0m \x1b[3mitalic\x1b[0m \x1b[1;3mboth\x1b[0m \x1b[2mfaint\x1b[0m \x1b[7minverse\x1b[0m \x1b[8mhidden\x1b[0m \x1b[9mstrike\x1b[0m\r\n");
    stream.push_str("\x1b[4munder\x1b[21mdouble\x1b[4:3mcurl\x1b[4:4mdots\x1b[4:5mdash\x1b[0m \x1b[4;58;2;255;0;0mredline\x1b[0m\r\n");
    stream.push_str("\x1b[31mred\x1b[32mgreen\x1b[38;5;208morange\x1b[38;2;12;200;99mtruecolor\x1b[0m \x1b[48;5;21m blue bg \x1b[48;2;200;30;90;38;2;250;250;250m rose \x1b[0m\r\n");
    stream.push_str("\u{65e5}\u{672c}\u{8a9e}\u{6f22}\u{5b57} \u{d55c}\u{ad6d}\u{c5b4} e\u{301}a\u{308}n\u{303} \u{1f600}\u{1f680} \u{ff71}\u{ff72}\r\n");
    stream.push_str("\u{250c}\u{2500}\u{252c}\u{2500}\u{2510} \u{2502}\u{251c}\u{253c}\u{2524}\u{2502} \u{2514}\u{2534}\u{2518} \u{2554}\u{2550}\u{2557} \x1b[1m\u{2502}\u{2500}\x1b[0m\r\n");
    stream.push_str("see ADR-001 and SPEC-0012, ADR-7 \x1b[31mADR-002\x1b[0m \x1b[7mADR-003\x1b[0m end\r\n");
    stream.push_str("@sym &amp @@ && edge\x1b[1;38;5;196;48;5;17m @& \x1b[0m\r\n");
    for i in 0..6 {
        stream.push_str(&format!("\x1b[38;5;{}m{:02} {}\x1b[0m\r\n", 40 + i * 20, i, "the quick brown fox jumps over the lazy dog 0123456789"));
    }
    stream.push_str("last row \x1b[4mwith underline\x1b[0m and cursor");

    let make = |extra: &str| {
        let size = crate::TermSize::new(columns, lines);
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &size,
            crate::EventSink::default(),
        );
        crate::session_processor().advance(&mut term, stream.as_bytes());
        crate::session_processor().advance(&mut term, extra.as_bytes());
        term
    };
    let spans = [
        LinkSpan { line: 6, start: 4, end: 11 },
        LinkSpan { line: 6, start: 16, end: 24 },
        LinkSpan { line: 6, start: 29, end: 36 },
        LinkSpan { line: 6, start: 37, end: 44 },
    ];
    let hover = Some(LinkSpan { line: 6, start: 16, end: 24 });

    struct Case {
        name: &'static str,
        term: Term<crate::EventSink>,
        selected: bool,
        width: i32,
        links: bool,
        hover: bool,
        select: bool,
    }
    let case = |name, term, selected, width, links, hover, select| Case {
        name,
        term,
        selected,
        width,
        links,
        hover,
        select,
    };
    let full = columns as i32 * cw;
    let mut cases = vec![
        case("plain, unfocused", make(""), false, full, false, false, false),
        case("block cursor mid-row", make("\x1b[3;7H"), true, full, false, false, false),
        case("block cursor on a wide cell", make("\x1b[5;1H"), true, full, false, false, false),
        case("block cursor in the last column", make("\x1b[2;64H"), true, full, false, false, false),
        case("beam cursor", make("\x1b[6 q\x1b[4;3H"), true, full, false, false, false),
        case("underline cursor", make("\x1b[4 q\x1b[4;3H"), true, full, false, false, false),
        case("links", make(""), false, full, true, false, false),
        case("links with hover", make(""), false, full, true, true, false),
        case("links and block cursor", make("\x1b[7;6H"), true, full, true, false, false),
        case("selection", make(""), false, full, false, false, true),
        case("selection and block cursor", make("\x1b[2;10H"), true, full, false, false, true),
        case("partial last column", make(""), true, full - 5, true, false, false),
        case("narrow viewport", make(""), true, 20 * cw + 3, true, false, false),
        case("changed default background", make("\x1b]11;#1f355a\x07"), true, full, true, false, false),
    ];
    // Scrolled into history.
    let mut scrolled = make("");
    for i in 0..40 {
        crate::session_processor().advance(&mut scrolled, format!("\r\nhistory {i} ADR-{i:03} \x1b[1mbold\x1b[0m").as_bytes());
    }
    scrolled.scroll_display(alacritty_terminal::grid::Scroll::Delta(7));
    cases.push(case("scrolled history", scrolled, true, full, false, false, false));

    let height = lines as i32 * ch;
    let mut total_pixels = 0usize;
    let (mut slow, mut quick) = (Vec::new(), Vec::new());
    for case in &mut cases {
        if case.select {
            let mut selection = Selection::new(
                SelectionType::Simple,
                Point::new(Line(1), Column(3)),
                Side::Left,
            );
            selection.update(Point::new(Line(4), Column(20)), Side::Right);
            case.term.selection = Some(selection);
        }
        let overlay = Overlay {
            spans: if case.links { &spans } else { &[] },
            hover: if case.hover { hover } else { None },
        };
        let paint = |fast: bool| -> Result<(Vec<u8>, std::time::Duration), Box<dyn std::error::Error>> {
            let mut surface = draw::Offscreen::new(full, height)
                .ok_or("Could not allocate offscreen fast-paint fixture")?;
            let mut best = std::time::Duration::MAX;
            for _ in 0..3 {
                surface.begin();
                draw::set_draw_color(crate::theme::color(
                    crate::terminal_palette::current().background,
                ));
                draw::draw_rectf(0, 0, full, height);
                let start = Instant::now();
                grid_impl(&case.term, 0, 0, case.width, height, text, case.selected, &overlay, fast);
                best = best.min(start.elapsed());
                surface.end();
            }
            let image = draw::capture_offscreen(&mut surface, full, height)?;
            Ok((image.to_rgb_data(), best))
        };
        let (reference, slow_time) = paint(false)?;
        let (candidate, quick_time) = paint(true)?;
        assert_eq!(reference.len(), candidate.len());
        if let Some(at) = reference.iter().zip(&candidate).position(|(a, b)| a != b) {
            let pixel = at / 3;
            panic!(
                "fast paint differs from the per-cell painter in case {:?} at pixel ({}, {}) (column {}, row {}): {:?} against {:?}",
                case.name,
                pixel as i32 % full,
                pixel as i32 / full,
                pixel as i32 % full / cw,
                pixel as i32 / full / ch,
                &reference[pixel * 3..pixel * 3 + 3],
                &candidate[pixel * 3..pixel * 3 + 3]
            );
        }
        total_pixels += reference.len() / 3;
        slow.push(slow_time);
        quick.push(quick_time);
        crate::terminal_palette::sync_slots();
    }
    slow.sort_unstable();
    quick.sort_unstable();
    println!(
        "Offscreen fast paint identical to the per-cell painter: {} cases, {} pixels; best paint of a {}x{} grid, median per case: per-cell {:?}, row buffer {:?}",
        cases.len(),
        total_pixels,
        columns,
        lines,
        slow[slow.len() / 2],
        quick[quick.len() / 2]
    );
    println!(
        "Rows painted straight through Cairo: {}",
        crate::render_fast::BLITS.load(std::sync::atomic::Ordering::Relaxed)
    );
    crate::grid_damage::offscreen_partial_paint_fixture()
}

pub(crate) fn offscreen_font_style_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use fltk::prelude::ImageExt;

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let columns = 22;
    let rows = 4;
    let width = columns * text.cell_width();
    let height = rows * text.cell_height();
    let capture = |style, accent| {
        let size = crate::TermSize::new(columns as usize, rows as usize);
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &size,
            crate::EventSink::default(),
        );
        let bytes = format!("P {style}Wje4 界 e{accent}\x1b[0m Q\r\nRegular after reset");
        crate::session_processor().advance(&mut term, bytes.as_bytes());
        let mut surface = draw::Offscreen::new(width, height)
            .ok_or("Could not allocate offscreen terminal style fixture")?;
        surface.begin();
        draw::set_draw_color(crate::theme::color(
            crate::terminal_palette::current().background,
        ));
        draw::draw_rectf(0, 0, width, height);
        let advances = [
            Font::Courier,
            Font::CourierBold,
            Font::CourierItalic,
            Font::CourierBoldItalic,
        ]
        .map(|font| {
            draw::set_font(font, text.points());
            draw::width("M")
        });
        assert!(advances
            .iter()
            .all(|advance| (*advance - advances[0]).abs() < 0.1));
        grid(&term, 0, 0, width, height, text, false);
        surface.end();
        let image = draw::capture_offscreen(&mut surface, width, height)?;
        Ok::<_, Box<dyn std::error::Error>>(image.to_rgb_data())
    };
    let plain = capture("", "\u{301}")?;
    let styles = ["\x1b[1m", "\x1b[3m", "\x1b[1;3m"];
    let styled = [
        capture(styles[0], "\u{301}")?,
        capture(styles[1], "\u{301}")?,
        capture(styles[2], "\u{301}")?,
    ];
    let pixel_width = width as usize;
    let cell_width = text.cell_width() as usize;
    let cell_height = text.cell_height() as usize;
    let changed = styled.each_ref().map(|pixels| {
        assert_eq!(pixels.len(), plain.len());
        let mut changed = 0;
        for (index, (left, right)) in pixels
            .chunks_exact(3)
            .zip(plain.chunks_exact(3))
            .enumerate()
        {
            if left != right {
                let column = index % pixel_width / cell_width;
                let row = index / pixel_width / cell_height;
                assert_eq!(row, 0, "plain row changed after SGR reset");
                assert!((2..11).contains(&column), "styled glyph crossed its cells");
                changed += 1;
            }
        }
        let contains_ink = |columns: std::ops::Range<usize>| {
            pixels.chunks_exact(3).enumerate().any(|(index, pixel)| {
                index / pixel_width < cell_height
                    && columns.contains(&(index % pixel_width / cell_width))
                    && pixel != &plain[..3]
            })
        };
        assert!(contains_ink(7..9), "wide glyph vanished");
        assert!(contains_ink(10..11), "combined glyph vanished");
        changed
    });
    assert!(
        changed.iter().all(|count| *count > 0),
        "ANSI styles must change their glyphs"
    );
    assert!(styled[0] != styled[1] && styled[1] != styled[2] && styled[0] != styled[2]);
    for (style, pixels) in styles.into_iter().zip(&styled) {
        let base_only = capture(style, "")?;
        let mut mark_visible = false;
        for (index, (left, right)) in pixels
            .chunks_exact(3)
            .zip(base_only.chunks_exact(3))
            .enumerate()
        {
            if left != right {
                assert_eq!(index / pixel_width / cell_height, 0);
                assert_eq!(index % pixel_width / cell_width, 10);
                mark_visible = true;
            }
        }
        assert!(mark_visible, "styled zero-width accent was lost");
    }
    println!("Offscreen styled glyph differences (bold, italic, combined): {changed:?}");
    offscreen_decoration_fixture()?;
    offscreen_faint_fixture()?;
    offscreen_underline_color_fixture()?;
    offscreen_underline_pattern_fixture()?;
    offscreen_equal_color_fixture()?;
    offscreen_cursor_blink_fixture()?;
    offscreen_background_runs_fixture()?;
    offscreen_background_canvas_fixture()?;
    offscreen_box_lines_fixture()?;
    offscreen_link_affordance_fixture()?;
    offscreen_fast_paint_fixture()?;
    Ok(())
}

/// Recognized references are drawn bold, underlined and in the link colour; the
/// hovered one gets a filled highlight and an external-link mark; nothing else
/// on the screen changes by a single pixel, in either palette, and a selection
/// still wins over the link colour.
fn offscreen_link_affordance_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use crate::terminal_links::{highlight_fill, Overlay};
    use alacritty_terminal::index::Side;
    use alacritty_terminal::selection::{Selection, SelectionType};
    use fltk::prelude::ImageExt;

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let cw = text.cell_width() as usize;
    let ch = text.cell_height() as usize;
    let (columns, lines) = (24usize, 6usize);
    let (width, height) = (columns * cw, lines * ch);
    // The click path's rule for ADR and SPEC identifiers: a kind, a hyphen,
    // and a name that starts with a letter or digit.
    let accepts = |token: &str| {
        token.split_once('-').is_some_and(|(kind, name)| {
            (kind.eq_ignore_ascii_case("adr") || kind.eq_ignore_ascii_case("spec"))
                && name
                    .bytes()
                    .next()
                    .is_some_and(|byte| byte.is_ascii_alphanumeric())
        })
    };
    let original = crate::terminal_palette::mode();
    for mode in [
        crate::terminal_palette::Mode::Dark,
        crate::terminal_palette::Mode::Light,
    ] {
        crate::terminal_palette::set_mode(mode);
        let palette = crate::terminal_palette::current();
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &crate::TermSize::new(columns, lines),
            crate::EventSink::default(),
        );
        // Row 0 is the first terminal row, which never proves a hard start:
        // the references live on later rows, as after any command.
        crate::session_processor().advance(
            &mut term,
            b"$\r\n ADR-001 plain\r\n SPEC-0012 x ADR-\r\n xADR-001y\r\n$ ",
        );
        let spans = crate::hit_test::reference_spans(&term, accepts);
        assert_eq!(
            spans.len(),
            2,
            "{mode:?}: ADR-001 and SPEC-0012 only: {spans:?}"
        );
        let capture = |term: &Term<crate::EventSink>, links: &Overlay<'_>| {
            let mut surface = draw::Offscreen::new(width as i32, height as i32)
                .ok_or("Could not allocate offscreen link fixture")?;
            surface.begin();
            draw::set_draw_color(crate::theme::color(palette.background));
            draw::draw_rectf(0, 0, width as i32, height as i32);
            grid_with_links(term, 0, 0, width as i32, height as i32, text, false, links);
            surface.end();
            let image = draw::capture_offscreen(&mut surface, width as i32, height as i32)?;
            Ok::<_, Box<dyn std::error::Error>>(image.to_rgb_data())
        };
        let plain = capture(&term, &Overlay::NONE)?;
        let linked = capture(
            &term,
            &Overlay {
                spans: &spans,
                hover: None,
            },
        )?;
        let hovered = capture(
            &term,
            &Overlay {
                spans: &spans,
                hover: Some(spans[0]),
            },
        )?;
        let at = |pixels: &[u8], x: usize, y: usize| {
            let start = 3 * (y * width + x);
            [pixels[start], pixels[start + 1], pixels[start + 2]]
        };
        let in_span = |x: usize, y: usize| {
            spans.iter().any(|span| {
                let row = span.line as usize;
                (span.start * cw..span.end * cw).contains(&x)
                    && (row * ch..(row + 1) * ch).contains(&y)
            })
        };
        // Everything outside a recognized span is identical, pixel for pixel.
        let mut changed_inside = 0usize;
        for y in 0..height {
            for x in 0..width {
                if plain[3 * (y * width + x)..3 * (y * width + x) + 3]
                    != linked[3 * (y * width + x)..3 * (y * width + x) + 3]
                {
                    assert!(
                        in_span(x, y),
                        "{mode:?}: pixel ({x},{y}) changed outside a span"
                    );
                    changed_inside += 1;
                }
            }
        }
        assert!(
            changed_inside > 0,
            "{mode:?}: spans must change their own cells"
        );
        // The underline runs the full width of each span in the link colour.
        let link = [palette.link.0, palette.link.1, palette.link.2];
        for span in &spans {
            let y = span.line as usize * ch + ch - 2;
            assert!(
                (span.start * cw..span.end * cw).all(|x| at(&linked, x, y) == link),
                "{mode:?}: underline missing under {span:?}"
            );
        }
        // Text that merely resembles a reference gets nothing (the test above
        // proves the pixels outside spans are untouched; check the near miss).
        assert!(
            (0..width).all(|x| at(&linked, x, 3 * ch + ch - 2) == at(&plain, x, 3 * ch + ch - 2)),
            "{mode:?}: xADR-001y was styled"
        );
        // Hover: the filled highlight appears behind the first span only, and
        // the external-link mark in the blank cell after it.
        let fill = highlight_fill(palette.background, palette.link);
        let fill = [fill.0, fill.1, fill.2];
        let first = spans[0];
        // The rounded edge is antialiased, so judge the fill by the pixels
        // inside the span: most of its area is the highlight colour.
        let row = first.line as usize;
        let area = (first.end - first.start) * cw * ch;
        let count_fill = |pixels: &[u8]| {
            (first.start * cw..first.end * cw)
                .flat_map(|x| (row * ch..(row + 1) * ch).map(move |y| (x, y)))
                .filter(|&(x, y)| at(pixels, x, y) == fill)
                .count()
        };
        let (before, after) = (count_fill(&linked), count_fill(&hovered));
        // Glyph ink and its antialiased halo take part of each cell.
        // A couple of antialiased glyph pixels can land on the fill colour by
        // chance without hover; they are noise next to the highlight itself.
        assert!(
            before * 50 < after && after * 5 > area,
            "{mode:?}: highlight fill covers {after} of {area} pixels (was {before} without hover)"
        );
        for y in 0..height {
            for x in 0..width {
                let a = &linked[3 * (y * width + x)..3 * (y * width + x) + 3];
                let b = &hovered[3 * (y * width + x)..3 * (y * width + x) + 3];
                if a != b {
                    let row = first.line as usize;
                    let near = (first.start * cw..(first.end + 1) * cw).contains(&x)
                        && (row * ch..(row + 1) * ch).contains(&y);
                    assert!(
                        near,
                        "{mode:?}: hover changed pixel ({x},{y}) away from its span"
                    );
                }
            }
        }
        let mark_cell = first.end * cw..(first.end + 1) * cw;
        assert!(
            mark_cell.clone().any(|x| {
                (first.line as usize * ch..(first.line as usize + 1) * ch)
                    .any(|y| at(&hovered, x, y) == link)
            }),
            "{mode:?}: external-link mark missing"
        );
        // A selection over the reference wins over the link colour.
        let mut selected = Term::new(
            alacritty_terminal::term::Config::default(),
            &crate::TermSize::new(columns, lines),
            crate::EventSink::default(),
        );
        crate::session_processor().advance(
            &mut selected,
            b"$\r\n ADR-001 plain\r\n SPEC-0012 x ADR-\r\n xADR-001y\r\n$ ",
        );
        let mut selection = Selection::new(
            SelectionType::Simple,
            Point::new(Line(1), Column(0)),
            Side::Left,
        );
        selection.update(Point::new(Line(1), Column(9)), Side::Right);
        selected.selection = Some(selection);
        let under_selection = capture(
            &selected,
            &Overlay {
                spans: &spans,
                hover: None,
            },
        )?;
        let selection_text = [
            palette.selection_text.0,
            palette.selection_text.1,
            palette.selection_text.2,
        ];
        let y = ch + ch - 2;
        assert!(
            (spans[0].start * cw..spans[0].end * cw)
                .all(|x| at(&under_selection, x, y) == selection_text),
            "{mode:?}: selection must win over the link colour"
        );
        // A full-screen program that owns the mouse (alternate screen, mouse
        // tracking on, a frame drawn by cursor positioning) is marked the same
        // way: underline in the link colour on each recognized span, and not a
        // pixel changed anywhere else.
        let mut tui = Term::new(
            alacritty_terminal::term::Config::default(),
            &crate::TermSize::new(columns, lines),
            crate::EventSink::default(),
        );
        crate::session_processor().advance(
            &mut tui,
            "\x1b[?1049h\x1b[?1000h\x1b[?1006h\x1b[2J\x1b[2;1H\x1b[34m\u{2502}\x1b[0m \x1b[1;36mADR-001\x1b[0m \u{2502} x\x1b[3;1H**\x1b[32mSPEC-0012\x1b[0m** ADR-\x1b[4;1H\u{2502}xADR-001y\u{2502}\x1b[6;3H"
                .as_bytes(),
        );
        assert!(tui
            .mode()
            .intersects(alacritty_terminal::term::TermMode::MOUSE_MODE));
        let tui_spans = crate::hit_test::reference_spans(&tui, accepts);
        let rows: Vec<_> = tui_spans.iter().map(|s| (s.line, s.start, s.end)).collect();
        assert_eq!(
            rows,
            vec![(1, 2, 9), (2, 2, 11)],
            "{mode:?}: ADR-001 and SPEC-0012 only: {tui_spans:?}"
        );
        let tui_plain = capture(&tui, &Overlay::NONE)?;
        let tui_linked = capture(
            &tui,
            &Overlay {
                spans: &tui_spans,
                hover: None,
            },
        )?;
        let in_tui_span = |x: usize, y: usize| {
            tui_spans.iter().any(|span| {
                let row = span.line as usize;
                (span.start * cw..span.end * cw).contains(&x)
                    && (row * ch..(row + 1) * ch).contains(&y)
            })
        };
        let mut tui_changed = 0usize;
        for y in 0..height {
            for x in 0..width {
                let i = 3 * (y * width + x);
                if tui_plain[i..i + 3] != tui_linked[i..i + 3] {
                    assert!(
                        in_tui_span(x, y),
                        "{mode:?}: TUI pixel ({x},{y}) changed outside a span"
                    );
                    tui_changed += 1;
                }
            }
        }
        assert!(tui_changed > 0, "{mode:?}: the TUI spans must be styled");
        for span in &tui_spans {
            let y = span.line as usize * ch + ch - 2;
            assert!(
                (span.start * cw..span.end * cw).all(|x| at(&tui_linked, x, y) == link),
                "{mode:?}: underline missing under TUI span {span:?}"
            );
        }
        // The shapes opencode prints: bold orange identifiers between box
        // borders, ranges, parentheses, list lines and a slash form. Marked
        // exactly where the recognizer accepts, over the program's own colours.
        let mut shapes = Term::new(
            alacritty_terminal::term::Config::default(),
            &crate::TermSize::new(60, 8),
            crate::EventSink::default(),
        );
        crate::session_processor().advance(
            &mut shapes,
            "\x1b[?1049h\x1b[?1000h\x1b[?1006h\x1b[2J\x1b[2;1H\x1b[2m\u{2502}\x1b[0m \x1b[1;38;5;208mSPEC-0034\x1b[0m \x1b[2m\u{2502}\x1b[0m bridge \x1b[2m\u{2502}\x1b[0m\x1b[3;1H(\x1b[1;38;5;208mSPEC-0023\x1b[0m through ADR-0024)\x1b[4;1H1. \x1b[1;38;5;208mSPEC-0040\x1b[0m \u{2014} growth (x)\x1b[5;1H(Increment 2 behind \x1b[1;38;5;208mSPEC-0004/0008\x1b[0m)\x1b[8;3H"
                .as_bytes(),
        );
        let shape_spans = crate::hit_test::reference_spans(&shapes, accepts);
        let shape_cols: Vec<_> = shape_spans.iter().map(|s| (s.line, s.start, s.end)).collect();
        assert_eq!(
            shape_cols,
            vec![(1, 2, 11), (2, 1, 10), (2, 19, 27), (3, 3, 12), (4, 20, 29)],
            "{mode:?}: opencode shapes: {shape_spans:?}"
        );
        let shape_width = 60 * cw;
        let shape_height = 8 * ch;
        let shoot = |links: &Overlay<'_>| {
            let mut surface = draw::Offscreen::new(shape_width as i32, shape_height as i32)
                .ok_or("Could not allocate offscreen shape fixture")?;
            surface.begin();
            draw::set_draw_color(crate::theme::color(palette.background));
            draw::draw_rectf(0, 0, shape_width as i32, shape_height as i32);
            grid_with_links(&shapes, 0, 0, shape_width as i32, shape_height as i32, text, false, links);
            surface.end();
            let image = draw::capture_offscreen(&mut surface, shape_width as i32, shape_height as i32)?;
            Ok::<_, Box<dyn std::error::Error>>(image.to_rgb_data())
        };
        let shapes_plain = shoot(&Overlay::NONE)?;
        let shapes_linked = shoot(&Overlay { spans: &shape_spans, hover: None })?;
        for y in 0..shape_height {
            for x in 0..shape_width {
                let i = 3 * (y * shape_width + x);
                if shapes_plain[i..i + 3] != shapes_linked[i..i + 3] {
                    assert!(
                        shape_spans.iter().any(|span| {
                            (span.start * cw..span.end * cw).contains(&x)
                                && (span.line as usize * ch..(span.line as usize + 1) * ch)
                                    .contains(&y)
                        }),
                        "{mode:?}: shape pixel ({x},{y}) changed outside a span"
                    );
                }
            }
        }
        for span in &shape_spans {
            let y = span.line as usize * ch + ch - 2;
            let px = |x: usize| {
                let i = 3 * (y * shape_width + x);
                [shapes_linked[i], shapes_linked[i + 1], shapes_linked[i + 2]]
            };
            assert!(
                (span.start * cw..span.end * cw).all(|x| px(x) == link),
                "{mode:?}: underline missing under {span:?}"
            );
        }
        // The near miss between box bars gets nothing.
        assert!(
            (0..width).all(|x| at(&tui_linked, x, 3 * ch + ch - 2) == at(&tui_plain, x, 3 * ch + ch - 2)),
            "{mode:?}: the TUI near miss was styled"
        );
        println!(
            "Offscreen link affordance {mode:?}: {changed_inside} pixels changed inside {} spans, none outside; TUI {tui_changed} inside {} spans",
            spans.len(),
            tui_spans.len()
        );
    }
    crate::terminal_palette::set_mode(original);
    offscreen_link_cost_fixture(accepts)?;
    Ok(())
}

/// What the affordance costs on a full 200x50 screen with a reference on every
/// row: one scan when the screen changes, a comparison when it does not, and the
/// extra paint work. Printed, with only a loose bound asserted.
fn offscreen_link_cost_fixture(
    accepts: impl Fn(&str) -> bool + Copy,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::time::{Duration, Instant};
    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let (columns, lines) = (200usize, 50usize);
    let (width, height) = (
        (columns as i32) * text.cell_width(),
        (lines as i32) * text.cell_height(),
    );
    let mut term = Term::new(
        alacritty_terminal::term::Config::default(),
        &crate::TermSize::new(columns, lines),
        crate::EventSink::default(),
    );
    let mut screen = String::from("$\r\n");
    for row in 0..lines - 3 {
        screen.push_str(&format!(
            " ADR-{row:03} some text SPEC-{row:04} and more words to fill the row xxxxxxxxxxxxxxxxxxxx\r\n"
        ));
    }
    screen.push_str("$ ");
    crate::session_processor().advance(&mut term, screen.as_bytes());
    let median = |mut samples: Vec<Duration>| {
        samples.sort();
        samples[samples.len() / 2]
    };
    let scan = median(
        (0..16)
            .map(|_| {
                let start = Instant::now();
                std::hint::black_box(crate::hit_test::reference_spans(&term, accepts));
                start.elapsed()
            })
            .collect(),
    );
    let mut cache = crate::terminal_links::LinkCache::default();
    let count = cache.spans(&term, 1, accepts).len();
    let cached = median(
        (0..64)
            .map(|_| {
                let start = Instant::now();
                std::hint::black_box(cache.spans(&term, 1, accepts).len());
                start.elapsed()
            })
            .collect(),
    );
    let spans = crate::hit_test::reference_spans(&term, accepts);
    let paint = |links: &crate::terminal_links::Overlay<'_>| -> Result<Duration, Box<dyn std::error::Error>> {
        let mut surface = draw::Offscreen::new(width, height)
            .ok_or("Could not allocate offscreen link cost fixture")?;
        let mut samples = Vec::new();
        for _ in 0..16 {
            surface.begin();
            let start = Instant::now();
            grid_with_links(&term, 0, 0, width, height, text, false, links);
            samples.push(start.elapsed());
            surface.end();
        }
        Ok(median(samples))
    };
    let plain = paint(&crate::terminal_links::Overlay::NONE)?;
    let linked = paint(&crate::terminal_links::Overlay {
        spans: &spans,
        hover: Some(spans[0]),
    })?;
    println!(
        "Offscreen link affordance cost (200x50, {count} spans): scan {scan:?}, cached lookup {cached:?}, paint without {plain:?}, paint with {linked:?}"
    );
    // Loose bounds, not a benchmark: an unchanged screen must not rescan, and
    // the affordance must not make a paint several times dearer.
    assert!(cached * 20 < scan.max(Duration::from_micros(200)));
    assert!(linked < plain * 4 + Duration::from_millis(5));
    Ok(())
}

fn offscreen_decoration_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use fltk::prelude::ImageExt;

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let cw = text.cell_width() as usize;
    let ch = text.cell_height() as usize;
    let width = 12 * cw;
    let height = 4 * ch;
    let mut term = Term::new(
        alacritty_terminal::term::Config::default(),
        &crate::TermSize::new(12, 4),
        crate::EventSink::default(),
    );
    let sequence = concat!(
        " x\x1b[4m  界\x1b[0m x\r\n",
        " x\x1b[4:2m  界\x1b[0m x\r\n",
        " x\x1b[9m  界\x1b[0m x\r\n",
        " x\x1b[8;4;9m  界\x1b[0m x",
    );
    crate::session_processor().advance(&mut term, sequence.as_bytes());
    let mut surface = draw::Offscreen::new(width as i32, height as i32)
        .ok_or("Could not allocate offscreen terminal decoration fixture")?;
    surface.begin();
    let bg = crate::terminal_palette::current().background;
    draw::set_draw_color(crate::theme::color(bg));
    draw::draw_rectf(0, 0, width as i32, height as i32);
    grid(&term, 0, 0, width as i32, height as i32, text, false);
    surface.end();
    let image = draw::capture_offscreen(&mut surface, width as i32, height as i32)?;
    let pixels = image.to_rgb_data();
    let ink = |x: usize, y: usize| {
        let start = 3 * (y * width + x);
        pixels[start..start + 3] != pixels[..3]
    };
    let rules = (0..4)
        .map(|row| {
            (0..ch)
                .filter(|&y| (2 * cw..6 * cw).all(|x| ink(x, row * ch + y)))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    println!("Offscreen ANSI decoration rule rows: {rules:?}");
    assert_eq!(
        rules,
        [vec![ch - 2], vec![ch - 4, ch - 2], vec![ch / 2], vec![]]
    );
    for row in 0..4 {
        assert!((0..ch).all(|y| !ink(6 * cw, row * ch + y)));
    }
    assert!((0..ch).all(|y| (2 * cw..6 * cw).all(|x| !ink(x, 3 * ch + y))));
    Ok(())
}

fn offscreen_underline_pattern_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use fltk::prelude::ImageExt;

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let cw = text.cell_width() as usize;
    let ch = text.cell_height() as usize;
    let width = 8 * cw;
    let height = 4 * ch;
    let mut term = Term::new(
        alacritty_terminal::term::Config::default(),
        &crate::TermSize::new(8, 4),
        crate::EventSink::default(),
    );
    let sequence = concat!(
        " \x1b[4:3;58:2::240:30:110m  界\x1b[0m \r\n",
        " \x1b[4:4;58:2::240:30:110m  界\x1b[0m \r\n",
        " \x1b[4:5;58:2::240:30:110m  界\x1b[0m \r\n",
        " \x1b[4:3;58:2::240:30:110;8m  界\x1b[0m ",
    );
    crate::session_processor().advance(&mut term, sequence.as_bytes());
    let mut surface = draw::Offscreen::new(width as i32, height as i32)
        .ok_or("Could not allocate offscreen terminal underline pattern fixture")?;
    surface.begin();
    draw::set_draw_color(crate::theme::color(
        crate::terminal_palette::current().background,
    ));
    draw::draw_rectf(0, 0, width as i32, height as i32);
    grid(&term, 0, 0, width as i32, height as i32, text, false);
    surface.end();
    let image = draw::capture_offscreen(&mut surface, width as i32, height as i32)?;
    let pixels = image.to_rgb_data();
    let ink = |x: usize, y: usize| {
        let start = 3 * (y * width + x);
        pixels[start..start + 3] == [240, 30, 110]
    };
    let counts = (0..4)
        .map(|row| {
            (0..ch)
                .map(|y| (cw..5 * cw).filter(|&x| ink(x, row * ch + y)).count())
                .filter(|&count| count > 0)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    println!("Offscreen colored underline pattern counts: {counts:?}");
    for row in 0..4 {
        for x in 0..width {
            for y in 0..ch {
                let pattern = match row {
                    0 => y == ch - 4 + [0, 1, 2, 2, 1, 0][x % 6],
                    1 => y == ch - 2 && x % 3 == 0,
                    2 => y == ch - 2 && x % 6 < 4,
                    _ => false,
                };
                assert_eq!(
                    ink(x, row * ch + y),
                    (cw..5 * cw).contains(&x) && pattern,
                    "row {row}, x {x}, local y {y}",
                );
            }
        }
    }
    Ok(())
}

fn offscreen_underline_color_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use fltk::prelude::ImageExt;

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let cw = text.cell_width() as usize;
    let ch = text.cell_height() as usize;
    let width = 8 * cw;
    let height = 4 * ch;
    let mut term = Term::new(
        alacritty_terminal::term::Config::default(),
        &crate::TermSize::new(8, 4),
        crate::EventSink::default(),
    );
    let sequence = concat!(
        "\x1b[4;9;58:2::240:30:110mA 界\x1b[59m B\r\n",
        "\x1b[58:2::240:30:110;8mA 界 B\r\n",
        "\x1b[28;38:2::20:40:60;48:2::20:40:60mA 界 B\r\n",
        "\x1b[0;4;58:5:4mA",
    );
    crate::session_processor().advance(&mut term, sequence.as_bytes());
    let mut surface = draw::Offscreen::new(width as i32, height as i32)
        .ok_or("Could not allocate offscreen terminal underline color fixture")?;
    surface.begin();
    let palette = &crate::terminal_palette::current();
    draw::set_draw_color(crate::theme::color(palette.background));
    draw::draw_rectf(0, 0, width as i32, height as i32);
    grid(&term, 0, 0, width as i32, height as i32, text, false);
    surface.end();
    let image = draw::capture_offscreen(&mut surface, width as i32, height as i32)?;
    let pixels = image.to_rgb_data();
    let rgb = |x: usize, y: usize| {
        let start = 3 * (y * width + x);
        &pixels[start..start + 3]
    };
    let custom = [240, 30, 110];
    let (r, g, b) = palette.foreground;
    let default = [r, g, b];
    let (r, g, b) = palette.ansi[4];
    let indexed = [r, g, b];
    println!(
        "Offscreen SGR 58, SGR 59 and indexed underline: {:?}, {:?}, {:?}",
        rgb(cw, ch - 2),
        rgb(4 * cw, ch - 2),
        rgb(0, 4 * ch - 2)
    );
    assert!((0..4 * cw).all(|x| rgb(x, ch - 2) == custom));
    assert!((4 * cw..6 * cw).all(|x| rgb(x, ch - 2) == default));
    assert!((0..4 * cw).all(|x| rgb(x, ch / 2) != custom));
    assert!((0..6 * cw).all(|x| (ch..2 * ch).all(|y| rgb(x, y) != custom)));
    // Antialiasing can round same-color glyphs by a channel step. The
    // decoration itself must match the painted background exactly.
    let concealed_background = rgb(0, 2 * ch);
    assert!((0..6 * cw).all(|x| rgb(x, 3 * ch - 2) == concealed_background));
    assert!((0..cw).all(|x| rgb(x, 4 * ch - 2) == indexed));
    Ok(())
}

fn offscreen_equal_color_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use fltk::prelude::ImageExt;

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let width = 8 * text.cell_width();
    let height = 4 * text.cell_height();
    let capture = |glyphs, cursor| {
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &crate::TermSize::new(8, 4),
            crate::EventSink::default(),
        );
        let sequence =
            format!("\x1b[38:2::20:40:60;48:2::20:40:60m{glyphs}\r\n\x1b[7;1;3m{glyphs}\x1b[H");
        crate::session_processor().advance(&mut term, sequence.as_bytes());
        let mut surface = draw::Offscreen::new(width, height)
            .ok_or("Could not allocate offscreen terminal concealment fixture")?;
        surface.begin();
        draw::set_draw_color(crate::theme::color(
            crate::terminal_palette::current().background,
        ));
        draw::draw_rectf(0, 0, width, height);
        grid(&term, 0, 0, width, height, text, cursor);
        surface.end();
        let image = draw::capture_offscreen(&mut surface, width, height)?;
        Ok::<_, Box<dyn std::error::Error>>(image.to_rgb_data())
    };
    let mut differences = [0; 2];
    for (index, cursor) in [false, true].into_iter().enumerate() {
        let glyphs = capture("MW界e\u{301}", cursor)?;
        let blanks = capture("     ", cursor)?;
        differences[index] = glyphs
            .chunks_exact(3)
            .zip(blanks.chunks_exact(3))
            .filter(|(glyph, blank)| glyph != blank)
            .count();
    }
    println!("Offscreen equal-color glyph pixels (plain, block cursor): {differences:?}");
    assert_eq!(differences, [0, 0]);
    Ok(())
}

fn offscreen_cursor_blink_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use fltk::prelude::ImageExt;
    use std::time::{Duration, Instant};

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let width = 8 * text.cell_width();
    let height = 4 * text.cell_height();
    let mut term = Term::new(
        alacritty_terminal::term::Config::default(),
        &crate::TermSize::new(8, 4),
        crate::EventSink::default(),
    );
    let mut parser = crate::session_processor();
    parser.advance(&mut term, b"visible text\r\n\x1b[5 q");
    assert!(term.cursor_style().blinking);
    assert_eq!(term.cursor_style().shape, CursorShape::Beam);
    let capture = |blink: &mut CursorBlink, term: &Term<_>, time, focused| {
        blink.update(time, term, focused, (width, height), text);
        let mut surface = draw::Offscreen::new(width, height)
            .ok_or("Could not allocate offscreen terminal cursor blink fixture")?;
        surface.begin();
        draw::set_draw_color(crate::theme::color(
            crate::terminal_palette::current().background,
        ));
        draw::draw_rectf(0, 0, width, height);
        grid(term, 0, 0, width, height, text, focused && blink.visible());
        surface.end();
        let image = draw::capture_offscreen(&mut surface, width, height)?;
        Ok::<_, Box<dyn std::error::Error>>(image.to_rgb_data())
    };
    let mut blink = CursorBlink::default();
    let start = Instant::now();
    let unfocused = capture(&mut blink, &term, start, false)?;
    assert_eq!(blink.deadline(), None);
    let focused = capture(&mut blink, &term, start, true)?;
    assert!(focused != unfocused, "beam should be visible");
    let phase = start + Duration::from_millis(500);
    assert_eq!(blink.deadline(), Some(phase));
    let off = capture(&mut blink, &term, phase, true)?;
    println!(
        "Offscreen requested cursor blink reaches hidden phase: {}",
        off == unfocused
    );
    assert!(off == unfocused, "blink should hide only the cursor");
    assert!(capture(&mut blink, &term, phase + Duration::from_millis(500), true)? == focused);
    assert!(capture(&mut blink, &term, phase, false)? == unfocused);
    assert_eq!(blink.deadline(), None);
    assert!(capture(&mut blink, &term, phase, true)? == focused);
    blink.update(phase, &term, true, (0, height), text);
    assert_eq!(blink.deadline(), None);
    parser.advance(&mut term, b"\x1b[?25l");
    assert!(capture(&mut blink, &term, phase, true)? == unfocused);
    assert_eq!(blink.deadline(), None);
    parser.advance(&mut term, b"\x1b[?25h\x1b[6 q");
    assert!(!term.cursor_style().blinking);
    assert!(capture(&mut blink, &term, phase + Duration::from_secs(30), true)? == focused);
    assert_eq!(blink.deadline(), None);
    Ok(())
}

fn offscreen_faint_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use fltk::prelude::ImageExt;

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let cw = text.cell_width() as usize;
    let ch = text.cell_height() as usize;
    let width = 8 * cw;
    let height = 4 * ch;
    let mut term = Term::new(
        alacritty_terminal::term::Config::default(),
        &crate::TermSize::new(8, 4),
        crate::EventSink::default(),
    );
    let sequence = "MW界\r\n\x1b[2mMW界\r\n\x1b[22mMW界\r\n\x1b[2;8mMW界";
    crate::session_processor().advance(&mut term, sequence.as_bytes());
    let mut surface = draw::Offscreen::new(width as i32, height as i32)
        .ok_or("Could not allocate offscreen terminal faint fixture")?;
    surface.begin();
    let bg = crate::terminal_palette::current().background;
    draw::set_draw_color(crate::theme::color(bg));
    draw::draw_rectf(0, 0, width as i32, height as i32);
    grid(&term, 0, 0, width as i32, height as i32, text, false);
    surface.end();
    let image = draw::capture_offscreen(&mut surface, width as i32, height as i32)?;
    let pixels = image.to_rgb_data();
    let row_bytes = 3 * width * ch;
    let rows = pixels.chunks_exact(row_bytes).collect::<Vec<_>>();
    assert_eq!(rows[0], rows[2], "literal text changed after SGR 22");
    let bg: [u8; 3] = pixels[..3].try_into()?;
    let contrast = |row: &[u8]| {
        row.chunks_exact(3)
            .map(|px| {
                (0..3)
                    .map(|i| usize::from(px[i].abs_diff(bg[i])))
                    .sum::<usize>()
            })
            .sum::<usize>()
    };
    let plain = contrast(rows[0]);
    let faint = contrast(rows[1]);
    println!("Offscreen glyph contrast (plain, faint): {plain}, {faint}");
    assert!(
        faint > 0 && faint < plain,
        "faint text retains lower contrast"
    );
    assert_eq!(
        contrast(rows[3]),
        0,
        "concealed faint text must remain hidden"
    );
    let palette = &crate::terminal_palette::current();
    let colors = term.colors();
    let explicit = |r, g, b| TerminalColor::Spec(Rgb { r, g, b });
    let mut cell = Cell::default();
    cell.flags = Flags::DIM | Flags::INVERSE;
    cell.fg = explicit(100, 50, 0);
    cell.bg = explicit(103, 53, 3);
    assert_eq!(
        background(&cell, false, colors, palette).to_rgb(),
        (100, 50, 0)
    );
    assert_eq!(
        foreground(&cell, false, colors, palette).to_rgb(),
        (102, 52, 2)
    );
    assert_eq!(
        foreground(&cell, true, colors, palette),
        crate::theme::color(palette.selection_text)
    );
    cell.bg = explicit(101, 51, 1);
    assert_eq!(
        foreground(&cell, false, colors, palette).to_rgb(),
        (101, 51, 1)
    );
    cell.bg = cell.fg;
    assert_eq!(
        foreground(&cell, false, colors, palette),
        background(&cell, false, colors, palette)
    );
    Ok(())
}

fn offscreen_box_lines_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use fltk::prelude::ImageExt;

    for points in [12, 14, 16, 18, 20] {
        let text = crate::terminal_geometry::TextSize::from_points(points).unwrap();
        let cw = text.cell_width() as usize;
        let ch = text.cell_height() as usize;
        let width = 8 * cw;
        let height = 6 * ch;
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &crate::TermSize::new(8, 6),
            crate::EventSink::default(),
        );
        let sequence = "┌─┬─┐\r\n│ │ │\r\n├─┼─┤\r\n│ │ │\r\n└─┴─┘";
        crate::session_processor().advance(&mut term, sequence.as_bytes());
        let mut surface = draw::Offscreen::new(width as i32, height as i32)
            .ok_or("Could not allocate offscreen terminal box-line fixture")?;
        surface.begin();
        draw::set_draw_color(crate::theme::color(
            crate::terminal_palette::current().background,
        ));
        draw::draw_rectf(0, 0, width as i32, height as i32);
        grid(&term, 0, 0, width as i32, height as i32, text, false);
        surface.end();
        let image = draw::capture_offscreen(&mut surface, width as i32, height as i32)?;
        let pixels = image.to_rgb_data();
        let ink = |x: usize, y: usize| {
            let start = 3 * (y * width + x);
            pixels[start..start + 3] != pixels[..3]
        };
        let horizontal = [0, 2, 4].map(|row| {
            (row * ch..(row + 1) * ch)
                .map(|y| (cw..4 * cw).filter(|&x| !ink(x, y)).count())
                .min()
                .unwrap()
        });
        let vertical = [0, 2, 4].map(|column| {
            (column * cw..(column + 1) * cw)
                .map(|x| (ch..4 * ch).filter(|&y| !ink(x, y)).count())
                .min()
                .unwrap()
        });
        println!("Offscreen box-line internal seams at {points}pt (horizontal, vertical): {horizontal:?}, {vertical:?}");
        assert_eq!(horizontal, [0; 3]);
        assert_eq!(vertical, [0; 3]);
        for y in 0..height {
            for x in 0..width {
                let horizontal = [0, 2, 4].contains(&(y / ch))
                    && y % ch == ch / 2
                    && (cw / 2..=4 * cw + cw / 2).contains(&x);
                let vertical = [0, 2, 4].contains(&(x / cw))
                    && x % cw == cw / 2
                    && (ch / 2..=4 * ch + ch / 2).contains(&y);
                assert_eq!(ink(x, y), horizontal || vertical, "box line x {x}, y {y}");
            }
        }
    }
    Ok(())
}

fn offscreen_background_canvas_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use fltk::prelude::ImageExt;

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let cw = text.cell_width();
    let ch = text.cell_height();
    let width = 8 * cw + 7;
    let height = 4 * ch + 7;
    let mut term = Term::new(
        alacritty_terminal::term::Config::default(),
        &crate::TermSize::new(8, 4),
        crate::EventSink::default(),
    );
    let palette = &crate::terminal_palette::current();
    let (r, g, b) = palette.background;
    let theme = [r, g, b];
    let mut parser = crate::session_processor();
    parser.advance(
        &mut term,
        format!("\x1b]11;#204060\x07\x1b[48:2::{r}:{g}:{b}m \x1b[0m").as_bytes(),
    );
    let capture = |term: &Term<_>| {
        let mut surface = draw::Offscreen::new(width + 4, height + 4)
            .ok_or("Could not allocate offscreen terminal canvas fixture")?;
        surface.begin();
        draw::set_draw_color(crate::theme::color(palette.background));
        draw::draw_rectf(0, 0, width + 4, height + 4);
        grid(term, 2, 2, width, height, text, false);
        surface.end();
        let image = draw::capture_offscreen(&mut surface, width + 4, height + 4)?;
        let pixels = image.to_rgb_data();
        Ok::<_, Box<dyn std::error::Error>>(
            [
                (2, 2),
                (cw + 2, 2),
                (width + 1, height + 1),
                (width + 2, height + 2),
            ]
            .map(|(x, y)| {
                let start = 3 * (y * (width + 4) + x) as usize;
                [pixels[start], pixels[start + 1], pixels[start + 2]]
            }),
        )
    };
    let override_color = [32, 64, 96];
    let during = capture(&term)?;
    println!("Offscreen OSC 11 canvas pixels (cell override, grid, gutter, outside): {during:?}");
    assert_eq!(during, [theme, override_color, override_color, theme]);
    parser.advance(&mut term, b"\x1b]111\x07");
    assert_eq!(capture(&term)?, [theme; 4]);
    Ok(())
}

fn offscreen_background_runs_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use alacritty_terminal::{
        index::{Column, Line, Point, Side},
        selection::{Selection, SelectionType},
    };
    use fltk::prelude::ImageExt;
    use std::{
        hash::{DefaultHasher, Hash, Hasher},
        time::Instant,
    };

    let text = crate::terminal_geometry::TextSize::DEFAULT;
    let size = crate::TermSize::new(72, 22);
    let cw = text.cell_width();
    let ch = text.cell_height();
    let width = 72 * cw + 6;
    let height = 22 * ch + 6;
    let mut samples = Vec::new();
    for mode in ["plain", "panels", "alternating"] {
        let mut panes = (0..4)
            .map(|pane| {
                let mut term = Term::new(
                    alacritty_terminal::term::Config::default(),
                    &size,
                    crate::EventSink::default(),
                );
                let mut stream = String::new();
                if mode == "panels" && pane == 0 {
                    stream.push_str("\x1b]11;#1f355a\x07");
                }
                for row in 0..22 {
                    match mode {
                        "plain" => stream.push_str(" Plain prompt · 界 e\u{301} "),
                        "panels" => {
                            stream.push_str("\x1b[48:2::100:20:30m M界e\u{301} ");
                            stream.push_str(&" ".repeat(24));
                            stream.push_str("\x1b[0m default ");
                            stream.push_str("\x1b[7;34m inverse ");
                            stream.push_str(&" ".repeat(14));
                            stream.push_str("\x1b[0m");
                        }
                        _ => {
                            for i in 0..35 {
                                stream.push_str(if (i + row) % 2 == 0 {
                                    "\x1b[44m \x1b[0m "
                                } else {
                                    "\x1b[0m \x1b[44m "
                                });
                            }
                            stream.push_str("\x1b[0m");
                        }
                    }
                    if row < 21 {
                        stream.push_str("\r\n");
                    }
                }
                stream.push_str("\x1b[2;4H");
                crate::session_processor().advance(&mut term, stream.as_bytes());
                if pane == 1 || pane == 3 {
                    let mut selection = Selection::new(
                        SelectionType::Simple,
                        Point::new(Line(1), Column(3)),
                        Side::Left,
                    );
                    selection.update(Point::new(Line(2), Column(13)), Side::Right);
                    term.selection = Some(selection);
                }
                let surface = draw::Offscreen::new(width, height)
                    .ok_or("Could not allocate offscreen terminal paint fixture")?;
                Ok::<_, Box<dyn std::error::Error>>((term, surface))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let paint = |index, term: &Term<_>, surface: &draw::Offscreen| {
            surface.begin();
            draw::set_draw_color(crate::theme::color(
                crate::terminal_palette::current().background,
            ));
            draw::draw_rectf(0, 0, width, height);
            grid(
                term,
                3,
                3,
                width - 6 - index * 2,
                height - 6 - index * 2,
                text,
                index == 1,
            );
            surface.end();
        };
        let mut fingerprint = DefaultHasher::new();
        for (index, (term, surface)) in panes.iter_mut().enumerate() {
            paint(index as i32, term, surface);
            draw::capture_offscreen(surface, width, height)?
                .to_rgb_data()
                .hash(&mut fingerprint);
        }
        let mut timings = Vec::new();
        for _ in 0..5 {
            let now = Instant::now();
            for _ in 0..8 {
                for (index, (term, surface)) in panes.iter().enumerate() {
                    paint(index as i32, term, surface);
                }
            }
            timings.push(now.elapsed());
        }
        timings.sort_unstable();
        samples.push((mode, fingerprint.finish(), timings[2]));
    }
    println!(
        "Offscreen terminal background paint (case, fingerprint, median of 32 paints): {samples:?}"
    );
    Ok(())
}

pub(crate) fn sync_paint_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use crate::{terminal_geometry, Session};
    use fltk::prelude::ImageExt;
    use std::{sync::mpsc, time::Instant};

    let text = terminal_geometry::TextSize::DEFAULT;
    let size = terminal_geometry::TerminalSize::new(36, 12);
    let width = i32::from(size.cols) * text.cell_width();
    let height = i32::from(size.rows) * text.cell_height();
    let frame = |line: &str| format!("\x1b[H{}", line.repeat(11));
    let initial = frame("\x1b[1;34mInitial frame 界 e\u{301} 1234\x1b[0m\r\n");
    let update = frame("\x1b[7;4mNew frame 界 e\u{301} 5678\x1b[0m\r\n");
    let draw_frame = |surface: &draw::Offscreen, session: &Session| {
        surface.begin();
        draw::set_draw_color(crate::theme::color(
            crate::terminal_palette::current().background,
        ));
        draw::draw_rectf(0, 0, width, height);
        grid(&session.term, 0, 0, width, height, text, true);
        surface.end();
    };

    let run = |draw_all| -> Result<_, Box<dyn std::error::Error>> {
        let panes = (0..4)
            .map(|_| {
                let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
                command.arg("15");
                let mut session =
                    Session::open_command_in(command, &std::env::temp_dir(), true, size)?;
                let (send, output) = mpsc::sync_channel(1);
                session.output = Some(output);
                let surface = draw::Offscreen::new(width, height)
                    .ok_or("Could not allocate offscreen terminal fixture")?;
                Ok::<_, Box<dyn std::error::Error>>((session, send, surface))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut panes = panes;
        let started = Instant::now();
        let mut paints = 0;
        for i in 0..26 {
            let bytes = match i {
                0 => format!("{initial}\x1b[?2026h"),
                25 => "\x1b[?2026l".into(),
                _ => format!("\x1b[?2026h{update}"),
            };
            for (session, send, surface) in &mut panes {
                send.send(bytes.as_bytes().to_vec())?;
                let changed = session.receive_at(started);
                if draw_all || changed {
                    draw_frame(surface, session);
                    paints += 1;
                }
            }
        }
        let elapsed = started.elapsed();
        for (session, _, _) in &panes {
            assert!(session.rows().join("").contains("New frame"));
        }
        let images = panes
            .iter_mut()
            .map(|(_, _, surface)| {
                draw::capture_offscreen(surface, width, height).map(|image| image.to_rgb_data())
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok((paints, elapsed, images))
    };
    let (control, control_time, control_images) = run(true)?;
    let (candidate, candidate_time, candidate_images) = run(false)?;
    assert_eq!((control, candidate), (104, 8));
    assert!(
        control_images == candidate_images,
        "final grid pixels changed"
    );
    println!(
        "Four offscreen terminals: full repaint {control} paints in {control_time:?}; by output changes {candidate} paints in {candidate_time:?}"
    );

    let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
    command.arg("15");
    let mut session = Session::open_command(command)?;
    let (send, output) = mpsc::sync_channel(1);
    session.output = Some(output);
    let before_timeout = Instant::now();
    send.send(b"\x1b[?2026h".to_vec())?;
    assert!(session.receive_at(before_timeout));
    let revision = session.terminal_revision;
    send.send(b"BUFFERED".to_vec())?;
    assert!(!session.receive_at(before_timeout));
    assert_ne!(session.terminal_revision, revision);
    assert!(!session.rows().join("").contains("BUFFERED"));

    send.send(b"\x1b[?2026lVISIBLE\x1b[?2026hLATER".to_vec())?;
    assert!(
        session.receive_at(before_timeout),
        "end and restart must repaint"
    );
    assert!(session.rows().join("").contains("BUFFEREDVISIBLE"));
    assert!(!session.rows().join("").contains("LATER"));
    let timeout = session.parser.sync_timeout().sync_timeout().unwrap();
    assert!(session.receive_at(timeout), "timeout replay must repaint");
    assert!(session.rows().join("").contains("BUFFEREDVISIBLELATER"));

    send.send(b"\r\n\x1b[?2026hOVERFLOW_REPLAY".to_vec())?;
    assert!(session.receive_at(before_timeout));
    assert!(!session.rows().join("").contains("OVERFLOW_REPLAY"));
    // Force VTE's pinned 2 MiB synchronization overflow in a single fixture
    // receive. Production PTY reads remain 8 KiB.
    send.send(vec![b'\r'; 2 * 1024 * 1024])?;
    assert!(
        session.receive_at(before_timeout),
        "forced synchronization overflow must repaint"
    );
    assert!(session.rows().join("").contains("OVERFLOW_REPLAY"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alacritty_terminal::{
        event::VoidListener,
        term::{test::TermSize, Config},
        vte::ansi::{Processor, Rgb},
    };

    #[test]
    fn per_cell_pass_matches_display_order_for_clipped_rows_in_history() {
        let mut term = Term::new(Config::default(), &TermSize::new(8, 4), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"zero\r\none\r\ntwo\r\nthree\r\nfour\r\nfive");
        term.scroll_display(alacritty_terminal::grid::Scroll::Delta(2));
        let content = term.renderable_content();
        let offset = content.display_offset;
        assert!(offset > 0);
        let expected: Vec<_> = content.display_iter.filter_map(|cell| {
            let row = point_to_viewport(offset, cell.point)?.line as i32;
            (matches!(row, 0 | 2) && cell.point.column.0 < 5)
                .then_some((row, cell.point, cell.c))
        }).collect();
        let actual: Vec<_> = per_cell_rows(&term, 5, |row| matches!(row, 0 | 2))
            .map(|(row, cell)| (row, cell.point, cell.c))
            .collect();
        assert_eq!(actual.len(), 10);
        assert_eq!(actual, expected);
        assert_eq!(per_cell_rows(&term, 8, |_| false).count(), 0);
    }

    #[test]
    fn a_moving_cursor_is_never_caught_in_the_blink_off_phase() {
        use std::time::{Duration, Instant};
        let text = crate::terminal_geometry::TextSize::DEFAULT;
        let view = (80 * text.cell_width(), 24 * text.cell_height());
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"hello\x1b[1 q");
        let mut blink = CursorBlink::default();
        let start = Instant::now();
        blink.update(start, &term, true, view, text);
        let off = start + CURSOR_BLINK_PHASE;
        blink.update(off, &term, true, view, text);
        assert!(!blink.visible(), "the blink reaches its off phase");
        parser.advance(&mut term, b"\x1b[D");
        assert!(blink.update(off, &term, true, view, text), "a move shows the cursor again");
        assert!(blink.visible());
        assert_eq!(blink.deadline(), Some(off + CURSOR_BLINK_PHASE));
        assert!(Duration::ZERO < CURSOR_BLINK_PHASE);
    }

    #[test]
    fn cursor_shapes_cover_wide_cells_except_the_beam() {
        for shape in [
            CursorShape::Block,
            CursorShape::HollowBlock,
            CursorShape::Underline,
        ] {
            assert_eq!(cursor_span(shape, Flags::empty()), 1);
            assert_eq!(cursor_span(shape, Flags::WIDE_CHAR), 2);
        }
        assert_eq!(cursor_span(CursorShape::Beam, Flags::WIDE_CHAR), 1);
    }

    #[test]
    fn block_cursor_preserves_concealment_and_uses_contrasting_text() {
        let dark = Color::from_rgb(12, 12, 12);
        let light = Color::from_rgb(245, 245, 245);
        let near_light = Color::from_rgb(238, 238, 238);
        assert_eq!(block_cursor_text(light, dark, dark), light);
        assert_eq!(block_cursor_text(light, light, dark), dark);
        assert_eq!(block_cursor_text(light, dark, near_light), Color::Black);
        let green = Color::from_rgb(0, 216, 0);
        let dim_green = Color::from_rgb(0, 96, 0);
        assert_eq!(block_cursor_text(green, dark, Color::White), Color::Black);
        assert_eq!(block_cursor_text(green, dark, dark), green);
        assert_eq!(
            block_cursor_text(dim_green, light, Color::Black),
            Color::White
        );
    }

    #[test]
    fn osc_cursor_color_and_reset_follow_terminal_palette() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        let cursor = TerminalColor::Named(NamedColor::Cursor);

        parser.advance(&mut term, b"\x1b]12;#123456\x07");
        for palette in [
            &crate::terminal_palette::DARK,
            &crate::terminal_palette::LIGHT,
        ] {
            assert_eq!(
                color(cursor, term.colors(), palette),
                Color::from_rgb(18, 52, 86)
            );
        }
        parser.advance(&mut term, b"\x1b]112\x07");
        for palette in [
            &crate::terminal_palette::DARK,
            &crate::terminal_palette::LIGHT,
        ] {
            assert_eq!(
                color(cursor, term.colors(), palette),
                crate::theme::color(palette.cursor)
            );
        }
    }

    #[test]
    fn palette_changes_defaults_without_overriding_terminal_colors() {
        let mut overrides = Colors::default();
        let background = TerminalColor::Named(NamedColor::Background);
        for palette in [
            &crate::terminal_palette::DARK,
            &crate::terminal_palette::LIGHT,
        ] {
            assert_eq!(
                color(background, &overrides, palette),
                crate::theme::color(palette.background)
            );
            assert_eq!(
                color(TerminalColor::Indexed(202), &overrides, palette),
                Color::from_rgb(255, 95, 0)
            );
            assert_eq!(
                color(
                    TerminalColor::Spec(Rgb {
                        r: 12,
                        g: 34,
                        b: 56
                    }),
                    &overrides,
                    palette
                ),
                Color::from_rgb(12, 34, 56)
            );
        }

        let override_rgb = Rgb {
            r: 78,
            g: 90,
            b: 123,
        };
        overrides[NamedColor::Background] = Some(override_rgb);
        overrides[NamedColor::Cursor] = Some(override_rgb);
        overrides[NamedColor::Red] = Some(override_rgb);
        for input in [
            background,
            TerminalColor::Named(NamedColor::Cursor),
            TerminalColor::Named(NamedColor::Red),
            TerminalColor::Indexed(1),
        ] {
            assert_eq!(
                color(input, &overrides, &crate::terminal_palette::LIGHT),
                Color::from_rgb(78, 90, 123)
            );
        }
    }
}
