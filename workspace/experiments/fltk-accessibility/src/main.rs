//! Focused UI-only FLTK accessibility experiment; no processes or project files.
use fltk::{
    app,
    button::Button,
    enums::{Color, Font},
    frame::Frame,
    group::Flex,
    input::Input,
    prelude::*,
    window::Window,
};
use fltk_accesskit::{builder, AccessibleApp};
fn main() {
    let app = app::App::default();
    let mut window = Window::default()
        .with_size(860, 540)
        .with_label("CYPRESS accessibility fixture");
    window.set_color(Color::from_rgb(28, 35, 35));
    let mut outer = Flex::default_fill().column();
    outer.set_margin(18);
    outer.set_pad(12);
    let mut header =
        Frame::default().with_label("CYPRESS  /  Accessibility experiment · simulated data");
    header.set_label_color(Color::White);
    header.set_label_size(16);
    let mut row = Flex::default().row();
    row.set_pad(12);
    let mut sidebar = Flex::default().column();
    sidebar.set_pad(6);
    let mut project = Frame::default().with_label("ACTIVE PLANT\nApplication · fixture");
    project.set_label_color(Color::White);
    project.set_label_size(14);
    let mut app_button = Button::default().with_label("Select Application");
    let mut backend_button = Button::default().with_label("Select Backend");
    let mut spec_button = Button::default().with_label("Specifications");
    let _query = Input::default().with_label("Find");
    sidebar.end();
    let mut reader = Frame::default().with_label("Select a simulated project or open a simulated specification.\nNo plant records or terminal processes are accessed.");
    reader.set_label_color(Color::White);
    reader.set_label_font(Font::Helvetica);
    reader.set_label_size(14);
    row.fixed(&sidebar, 220);
    row.end();
    outer.fixed(&header, 40);
    outer.end();
    window.end();
    window.make_resizable(true);
    let mut p = project.clone();
    app_button.set_callback(move |_| p.set_label("ACTIVE PLANT\nApplication · fixture"));
    let mut p = project.clone();
    let mut w = window.clone();
    backend_button.set_callback(move |_| {
        p.set_label("ACTIVE PLANT\nBackend · fixture");
        w.set_label("Backend selected · fixture");
    });
    spec_button.set_callback(move |_| reader.set_label("SPEC-0042 · fixture\nFunctional contract: selecting a console changes project context.\nEvidence: unavailable."));
    window.show();
    if std::env::var_os("CYPRESS_FLTK_FIXTURE_CAPTURE").is_some() {
        let mut captured = window.clone();
        app::add_timeout3(1.0, move |_| {
            use std::io::Write;
            if let Ok(image) = fltk::draw::capture_window(&mut captured) {
                if let Ok(mut file) = std::fs::File::create("/tmp/cypress-fltk-fixture.ppm") {
                    let _ = write!(file, "P6\n{} {}\n255\n", image.width(), image.height());
                    let _ = file.write_all(&image.to_rgb_data());
                }
            }
        });
    }
    let accessibility = builder(window).attach();
    app.run_with_accessibility(accessibility).unwrap();
}
