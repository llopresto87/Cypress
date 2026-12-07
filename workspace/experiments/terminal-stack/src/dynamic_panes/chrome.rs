//! Toolbar and footer construction.
//!
//! Moved out of `run()` in `dynamic_panes.rs` without behaviour change: widget
//! creation order, sizes, labels, tooltips and callbacks are the original ones.
//! The builders create their widgets in the group that is current when they are
//! called and hand them back, so `run()` keeps its variable names.
use super::*;

pub(super) struct Toolbar {
    pub(super) toolbar: Flex,
    pub(super) new_console: Button,
    pub(super) horizontal: Button,
    pub(super) vertical: Button,
    pub(super) zoom: Button,
    pub(super) next: Button,
    pub(super) arrange_button: Button,
    pub(super) open_reference: Option<Button>,
    pub(super) inspector_toggle: Option<Button>,
    pub(super) status: Frame,
}

/// Build the toolbar row inside the current group.
pub(super) fn build_toolbar(
    palette: &theme::Palette,
    focus: &Rc<Focus>,
    send: app::Sender<Action>,
    arrangement_enabled: bool,
    reader_enabled: bool,
    inspector_enabled: bool,
) -> Toolbar {
    let focus = focus.clone();
    let mut toolbar = Flex::default().row();
    toolbar.set_frame(FrameType::FlatBox);
    toolbar.set_color(theme::Role::Header.color());
    toolbar.set_margin(CHROME_INSET);
    toolbar.set_pad(CHROME_GAP);
    let mut new_console = Button::default().with_label("New console");
    let mut horizontal = Button::default().with_label("Split horizontal");
    let mut vertical = Button::default().with_label("Split vertical");
    let mut zoom = Button::default().with_label("Zoom");
    let mut next = Button::default().with_label("Next console");
    let mut arrange_button = Button::default().with_label("Arrange");
    palette.style_button(&mut arrange_button);
    arrange_button.set_tooltip("Arrange panes · Control+Shift+F6");
    toolbar.fixed(&arrange_button, ARRANGE_BUTTON_WIDTH);
    arrange_button.deactivate();
    if !arrangement_enabled {
        arrange_button.hide();
    }
    let open_reference = reader_enabled.then(|| {
        let mut button = Button::default().with_label("Terminal references");
        palette.style_button(&mut button);
        toolbar.fixed(&button, REFERENCE_BUTTON_WIDTH);
        button.set_shortcut(Shortcut::Ctrl | Shortcut::Shift | Key::F8);
        let watch_focus = focus.clone();
        button.handle(move |_, event| {
            if matches!(event, Event::Focus | Event::Unfocus) {
                watch_focus.observe_window();
            }
            false
        });
        let focus = focus.clone();
        button.set_callback(move |_| {
            if let Some(stamp) = focus.selected.get().and_then(|id| focus.gate_reader(id)) {
                send.send(Action::Reader(
                    stamp,
                    None,
                    None,
                    reader::Event::FindReferences,
                ));
            }
        });
        button.deactivate();
        button
    });
    let inspector_toggle = inspector_enabled.then(|| {
        let mut button = Button::default().with_label("Inspector");
        palette.style_button(&mut button);
        toolbar.fixed(&button, INSPECTOR_BUTTON_WIDTH);
        button.set_shortcut(Shortcut::Ctrl | Shortcut::Shift | Key::F9);
        button.set_tooltip("Control+Shift+F9");
        let focus = focus.clone();
        button.set_callback(move |_| {
            if let Some(id) = focus.selected.get() {
                if let Some(stamp) = focus.gate_reader(id) {
                    send.send(Action::Inspector(
                        Some(stamp),
                        None,
                        inspector::Event::Toggle,
                    ));
                }
            } else if focus.observe_window() && focus.launch.get().is_none() {
                send.send(Action::Inspector(None, None, inspector::Event::Toggle));
            }
        });
        button
    });
    let mut status = Frame::default().with_label("Choose New console");
    palette.style_frame(&mut status, theme::Role::Header, 12);
    status.set_align(Align::Inside | Align::Left | Align::Clip);
    for (button, width) in [
        &mut new_console,
        &mut horizontal,
        &mut vertical,
        &mut zoom,
        &mut next,
    ]
    .into_iter()
    .zip(WORKSPACE_TOOLBAR_WIDTHS)
    {
        palette.style_button(button);
        toolbar.fixed(
            button,
            if inspector_enabled && reader_enabled {
                width
            } else {
                107
            },
        );
    }
    palette.style_primary_button(&mut new_console);
    for (button, command, tooltip) in [
        (&mut new_console, PaneCommand::New, "Control+Shift+N"),
        (
            &mut horizontal,
            PaneCommand::Split(Axis::Horizontal),
            "Control+Shift+H",
        ),
        (
            &mut vertical,
            PaneCommand::Split(Axis::Vertical),
            "Control+Shift+V",
        ),
        (&mut zoom, PaneCommand::Zoom, "Control+Shift+Z"),
        (
            &mut next,
            PaneCommand::SelectOrder(Order::Later),
            "Control+Shift+Page Down",
        ),
    ] {
        command.bind(button, &focus, send);
        button.set_tooltip(tooltip);
    }
    PaneCommand::ToggleArrange.bind(&mut arrange_button, &focus, send);
    toolbar.end();
    Toolbar {
        toolbar,
        new_console,
        horizontal,
        vertical,
        zoom,
        next,
        arrange_button,
        open_reference,
        inspector_toggle,
        status,
    }
}

pub(super) struct Footer {
    pub(super) lifecycle: Flex,
    pub(super) theme_toggle: Button,
    pub(super) text_smaller: Button,
    pub(super) terminal_points: Frame,
    pub(super) text_larger: Button,
    pub(super) scrollback_menu: fltk::menu::MenuButton,
    pub(super) confirmation_serial: Rc<Cell<u64>>,
    pub(super) clear_target: Rc<RefCell<Option<Rc<ConsoleControlRequest>>>>,
    pub(super) resize_retry_target: Rc<RefCell<Option<Rc<ConsoleControlRequest>>>>,
    pub(super) return_live_target: Rc<RefCell<Option<Rc<ConsoleControlRequest>>>>,
    pub(super) footer_status: Frame,
    pub(super) text_size: TextSize,
    pub(super) review_screen: Button,
    pub(super) start_console: Button,
    pub(super) stop_console: Button,
    pub(super) stop_target: Rc<RefCell<Option<Rc<ConsoleControlRequest>>>>,
    pub(super) confirmation_target: Rc<RefCell<Option<Rc<ConsoleControlRequest>>>>,
    pub(super) pending_clear_history: Option<PendingClearHistory>,
    pub(super) close_console: Button,
}

/// Build the lifecycle and appearance footer row inside the current group.
pub(super) fn build_footer(
    palette: &theme::Palette,
    focus: &Rc<Focus>,
    send: app::Sender<Action>,
    _registered_mode: bool,
    scrollback_fixture: bool,
    scrollback_limit: scrollback::Limit,
) -> Footer {
    let focus = focus.clone();
    let mut lifecycle = Flex::default().row();
    lifecycle.set_frame(FrameType::FlatBox);
    lifecycle.set_color(theme::Role::Header.color());
    lifecycle.set_margins(CHROME_INSET, 3, CHROME_INSET, 3);
    lifecycle.set_pad(CHROME_GAP);
    let mut theme_toggle = Button::default();
    let mut text_smaller = Button::default().with_label("A−");
    let mut terminal_points = Frame::default();
    let mut text_larger = Button::default().with_label("A+");
    let mut scrollback_menu = fltk::menu::MenuButton::default();
    let confirmation_serial = Rc::new(Cell::new(0_u64));
    let clear_target = Rc::new(RefCell::new(None::<Rc<ConsoleControlRequest>>));
    let resize_retry_target = Rc::new(RefCell::new(None::<Rc<ConsoleControlRequest>>));
    let return_live_target = Rc::new(RefCell::new(None::<Rc<ConsoleControlRequest>>));
    scrollback::style(&mut scrollback_menu);
    scrollback::configure(&mut scrollback_menu, scrollback_limit);
    lifecycle.fixed(&scrollback_menu, 142);
    let menu_focus = focus.clone();
    let menu_clear_target = clear_target.clone();
    let menu_resize_target = resize_retry_target.clone();
    let menu_live_target = return_live_target.clone();
    scrollback_menu.set_callback(move |menu| {
        if let Some(limit) = scrollback::selected(menu) {
            if menu_focus.observe_window() && menu_focus.launch.get().is_none() {
                send.send(Action::Appearance(
                    AppearanceAction::Scrollback(limit),
                    menu_focus.ownership.begin_navigation_action(),
                ));
            }
        } else {
            let target = if scrollback::clear_item_selected(menu) {
                &menu_clear_target
            } else if scrollback::retry_resize_selected(menu) {
                &menu_resize_target
            } else if scrollback::return_live_selected(menu) {
                &menu_live_target
            } else {
                return;
            };
            if let Some(request) = target.borrow().as_ref() {
                if menu_focus.owns(request.stamp) {
                    menu_focus.ownership.begin_navigation_action();
                    send.send(Action::ApplyConsoleControl(request.kind, request.serial));
                }
            }
        }
    });
    // The scrollback LIMIT is chosen in the Settings panel. The menu stays as a
    // hidden holder of the limit and of the pane header's "more" menu targets,
    // except in the scrollback fixtures that exercise it directly.
    if !scrollback_fixture {
        scrollback_menu.hide();
    }
    let mut footer_status = Frame::default();
    palette.style_frame(&mut footer_status, theme::Role::Header, 11);
    footer_status.set_align(Align::Inside | Align::Left | Align::Wrap | Align::Clip);
    palette.style_frame(&mut terminal_points, theme::Role::Header, 12);
    lifecycle.fixed(&terminal_points, 48);
    for (control, width, description, appearance) in [
        (
            &mut theme_toggle,
            96,
            "Switch between Dark and Light themes (Ctrl+Shift+F10 focuses this control)",
            AppearanceAction::ToggleTheme,
        ),
        (
            &mut text_smaller,
            36,
            "Decrease terminal text size",
            AppearanceAction::StepText(-1),
        ),
        (
            &mut text_larger,
            36,
            "Increase terminal text size",
            AppearanceAction::StepText(1),
        ),
    ] {
        palette.style_button(control);
        lifecycle.fixed(control, width);
        control.set_tooltip(description);
        let focus = focus.clone();
        control.set_callback(move |_| {
            if focus.observe_window() && focus.launch.get().is_none() {
                send.send(Action::Appearance(
                    appearance,
                    focus.ownership.begin_navigation_action(),
                ));
            }
        });
        // Theme and text size live in the Settings panel now. These buttons stay
        // as hidden holders of the state the appearance actions read, and the
        // top bar's theme button still presses the theme one.
        control.hide();
    }
    terminal_points.hide();
    let text_size = TextSize::DEFAULT;
    update_appearance_footer(
        &mut theme_toggle,
        &mut text_smaller,
        &mut terminal_points,
        &mut text_larger,
        text_size,
    );
    let mut review_screen = Button::default().with_label("Review terminal screen");
    palette.style_button(&mut review_screen);
    lifecycle.fixed(&review_screen, 156);
    review_screen.hide();
    let review_focus = focus.clone();
    review_screen.set_callback(move |_| {
        if let Some(console) = review_focus.selected.get() {
            review_focus.request_review(console);
        }
    });
    let mut start_console = Button::default().with_label("Start console");
    palette.style_primary_button(&mut start_console);
    lifecycle.fixed(&start_console, 114);
    let start_focus = focus.clone();
    start_console.set_callback(move |_| {
        if let Some(console) = start_focus
            .selected
            .get()
            .filter(|_| start_focus.observe_window())
        {
            send.send(Action::StartExisting(FocusStamp {
                console,
                ownership_epoch: start_focus.ownership.epoch(),
            }));
        }
    });
    start_console.hide();
    let mut stop_console = Button::default().with_label("Stop terminal");
    palette.style_button(&mut stop_console);
    stop_console.set_tooltip("End the terminal session and keep its pane");
    lifecycle.fixed(&stop_console, 114);
    stop_console.hide();
    let stop_target = Rc::new(RefCell::new(None::<Rc<ConsoleControlRequest>>));
    let stop_button_target = stop_target.clone();
    let stop_focus = focus.clone();
    stop_console.set_callback(move |_| {
        if let Some(request) = stop_button_target.borrow().clone() {
            if stop_focus.owns(request.stamp) {
                stop_focus.ownership.begin_navigation_action();
                send.send(Action::ApplyConsoleControl(
                    ConsoleControl::Stop,
                    request.serial,
                ));
            }
        }
    });
    let confirmation_target = Rc::new(RefCell::new(None::<Rc<ConsoleControlRequest>>));
    let pending_clear_history = None::<PendingClearHistory>;
    let mut close_console = Button::default().with_label("Close console");
    palette.style_button(&mut close_console);
    lifecycle.fixed(&close_console, 114);
    PaneCommand::Close.bind(&mut close_console, &focus, send);
    close_console.set_tooltip("Control+Shift+W");
    // Close lives in each pane header (and its "more" menu); this footer button
    // stays hidden so existing wiring that names it keeps working.
    close_console.hide();
    lifecycle.end();
    lifecycle.hide();
    Footer {
        lifecycle,
        theme_toggle,
        text_smaller,
        terminal_points,
        text_larger,
        scrollback_menu,
        confirmation_serial,
        clear_target,
        resize_retry_target,
        return_live_target,
        footer_status,
        text_size,
        review_screen,
        start_console,
        stop_console,
        stop_target,
        confirmation_target,
        pending_clear_history,
        close_console,
    }
}
