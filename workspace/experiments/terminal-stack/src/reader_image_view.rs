//! Native presentation of pixels already checked by the Reader's image loader.

use crate::theme;
use fltk::{
    app,
    button::Button,
    draw,
    enums::{Align, ColorDepth, Event, Key},
    frame::Frame,
    group::Flex,
    image::RgbImage,
    prelude::*,
};
use std::{cell::RefCell, rc::Rc};

pub(crate) struct View {
    pub(crate) panel: Flex,
    pub(crate) canvas: Frame,
    pub(crate) title: Frame,
    pub(crate) status: Frame,
    pub(crate) close: Button,
    pub(crate) reload: Button,
    pixels: Rc<RefCell<Option<RgbImage>>>,
    filename: String,
}

impl View {
    pub(crate) fn new() -> Self {
        let palette = theme::selected();
        let mut panel = Flex::default().column();
        panel.set_pad(4);
        let mut header = Flex::default().row();
        let mut title = Frame::default();
        palette.style_frame(&mut title, theme::Role::Sidebar, 14);
        title.set_align(Align::Inside | Align::Left | Align::Clip);
        let mut reload = Button::default().with_label("Reload image");
        palette.style_button(&mut reload);
        header.fixed(&reload, 103);
        let mut close = Button::default().with_label("Back to document");
        palette.style_button(&mut close);
        header.fixed(&close, 132);
        header.end();

        let mut canvas = Frame::default();
        let mut status = Frame::default();
        palette.style_frame(&mut status, theme::Role::Sidebar, 12);
        status.set_align(Align::Inside | Align::Left | Align::Clip);
        panel.fixed(&header, 32);
        panel.fixed(&status, 26);
        panel.end();
        panel.hide();

        let pixels: Rc<RefCell<Option<RgbImage>>> = Rc::new(RefCell::new(None));
        let displayed = Rc::clone(&pixels);
        canvas.draw(move |frame| {
            let (x, y, w, h) = (frame.x(), frame.y(), frame.w(), frame.h());
            if w <= 0 || h <= 0 {
                return;
            }
            draw::set_draw_color(theme::Role::Window.color());
            draw::draw_rectf(x, y, w, h);
            let mut displayed = displayed.borrow_mut();
            if let Some(image) = displayed.as_mut() {
                if let Some((iw, ih)) = fitted_image(image.data_w(), image.data_h(), w, h) {
                    if image.w() != iw || image.h() != ih {
                        image.scale(iw, ih, false, true);
                    }
                    draw::push_clip(x, y, w, h);
                    image.draw(x + (w - iw) / 2, y + (h - ih) / 2, iw, ih);
                    draw::pop_clip();
                }
            }
        });
        Self {
            panel,
            canvas,
            title,
            status,
            close,
            reload,
            pixels,
            filename: String::new(),
        }
    }

    pub(crate) fn bind(&mut self, dismiss: impl Fn() + 'static, reload: impl Fn() + 'static) {
        let dismiss: Rc<dyn Fn()> = Rc::new(dismiss);
        let press = Rc::clone(&dismiss);
        self.close.set_callback(move |_| press());
        self.reload.set_callback(move |_| reload());
        for button in [&mut self.close, &mut self.reload] {
            let dismiss = Rc::clone(&dismiss);
            button.handle(move |_, event| {
                if event == Event::KeyDown && app::event_key() == Key::Escape {
                    dismiss();
                    return true;
                }
                false
            });
        }
    }

    pub(crate) fn loading(&mut self) {
        self.set_status("Loading image…");
        self.reload.deactivate();
        self.pixels.borrow_mut().take();
        self.canvas.redraw();
    }

    pub(crate) fn begin(&mut self, title: &str, filename: String) {
        self.filename = filename;
        self.title.set_label(title);
        self.title.set_tooltip(title);
        self.loading();
        self.panel.show();
        let _ = self.close.take_focus();
        self.canvas.redraw();
    }

    pub(crate) fn set_status(&mut self, status: &str) {
        let status = format!("{} · {status}", self.filename);
        self.status.set_label(&status);
        self.status.set_tooltip(&status);
    }

    pub(crate) fn show_pixels(
        &mut self,
        data: &[u8],
        width: i32,
        height: i32,
        depth: ColorDepth,
    ) -> Result<(), fltk::prelude::FltkError> {
        let image = RgbImage::new(data, width, height, depth)?;
        *self.pixels.borrow_mut() = Some(image);
        self.reload.activate();
        self.set_status(&format!("{width} × {height} · PNG snapshot"));
        self.canvas.redraw();
        Ok(())
    }

    pub(crate) fn fail(&mut self, error: &str) {
        self.pixels.borrow_mut().take();
        self.reload.activate();
        self.set_status(error);
        self.canvas.redraw();
    }

    pub(crate) fn has_pixels(&self) -> bool {
        self.pixels.borrow().is_some()
    }

    pub(crate) fn dismiss(&mut self) {
        self.pixels.borrow_mut().take();
        self.panel.hide();
    }
}

fn fitted_image(iw: i32, ih: i32, width: i32, height: i32) -> Option<(i32, i32)> {
    if iw <= 0 || ih <= 0 || width <= 0 || height <= 0 {
        return None;
    }
    let factor = (f64::from(width) / f64::from(iw))
        .min(f64::from(height) / f64::from(ih))
        .min(1.0);
    Some((
        ((f64::from(iw) * factor).floor() as i32).max(1),
        ((f64::from(ih) * factor).floor() as i32).max(1),
    ))
}
