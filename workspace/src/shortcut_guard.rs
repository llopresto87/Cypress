//! Fixture-only routing guard for reserved workspace shortcuts.
//! It intercepts recognized shortcuts before the workspace inputs.
use crate::{shortcut, Msg};
use iced::advanced::{
    layout, mouse, overlay, renderer,
    widget::{Operation, Tree},
    Clipboard, Layout, Shell, Widget,
};
use iced::{event, Element, Event, Length, Rectangle, Size, Theme, Vector};

pub(super) struct ShortcutGuard<'a> {
    content: Element<'a, Msg>,
    nav_keyboard: bool,
    sidebar_action: Msg,
    fixture_document_link: bool,
}
impl<'a> ShortcutGuard<'a> {
    pub(super) fn new(
        content: impl Into<Element<'a, Msg>>,
        nav_keyboard: bool,
        sidebar_action: Msg,
        fixture_document_link: bool,
    ) -> Self {
        Self {
            content: content.into(),
            nav_keyboard,
            sidebar_action,
            fixture_document_link,
        }
    }
}
impl<'a> Widget<Msg, Theme, iced::Renderer> for ShortcutGuard<'a> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }
    fn layout(
        &self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget()
            .layout(&mut tree.children[0], renderer, limits)
    }
    fn operate(
        &self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget()
            .operate(&mut tree.children[0], layout, renderer, operation)
    }
    fn on_event(
        &mut self,
        tree: &mut Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        viewport: &Rectangle,
    ) -> event::Status {
        if let Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) = &event {
            if self.fixture_document_link
                && modifiers.control()
                && modifiers.shift()
                && matches!(key.as_ref(), iced::keyboard::Key::Character("l" | "L"))
            {
                shell.publish(Msg::FollowFixtureDocumentLink);
                return event::Status::Captured;
            }
            if let Some(message) = shortcut(key.clone(), *modifiers, false, self.nav_keyboard) {
                let message = if matches!(message, Msg::Sidebar) {
                    self.sidebar_action.clone()
                } else {
                    message
                };
                shell.publish(message);
                return event::Status::Captured;
            }
        }
        self.content.as_widget_mut().on_event(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        )
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Msg, Theme, iced::Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], layout, renderer, translation)
    }
}
impl<'a> From<ShortcutGuard<'a>> for Element<'a, Msg> {
    fn from(guard: ShortcutGuard<'a>) -> Self {
        Self::new(guard)
    }
}
