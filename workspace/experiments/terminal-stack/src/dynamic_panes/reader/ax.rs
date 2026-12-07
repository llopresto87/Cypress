//! Bounded AccessKit projection of the current reader snapshot.

use super::{Event, Reader, Ticket};
use accesskit::{Action, ActionData, ActionRequest, Node, NodeId, Rect, Role};
use fltk::{app, prelude::*};
use fltk_accesskit::Accessible;

pub(in crate::dynamic_panes) const READER_ID_START: u64 = 1 << 62;
const NODE_COUNT: u64 = 26;
// Rounding a UTF-8 edge down can add up to three bytes to a later page.
const SECTION_STRIDE: i32 = 4093;

#[derive(Default)]
pub(super) struct TextSections {
    pub(super) revision: u64,
    pub(super) index: i32,
    pub(super) count: i32,
    pub(super) text: String,
}

impl TextSections {
    #[cfg(feature = "plant-link-check")]
    pub(super) fn section_at(display: &super::ReaderSurface, position: i32) -> i32 {
        section_index_at(display.text.length(), position, |offset| {
            display.text.byte_at(offset)
        })
    }

    fn is_current(&self, revision: u64) -> bool {
        self.revision == revision
    }

    pub(super) fn set(&mut self, display: &super::ReaderSurface, index: i32) -> i32 {
        self.revision = self.revision.saturating_add(1);
        let length = display.text.length();
        self.count = if length == 0 {
            0
        } else {
            (length - 1) / SECTION_STRIDE + 1
        };
        self.index = index.clamp(0, self.count.saturating_sub(1).max(0));
        let (start, end) = section_range(length, self.index, |offset| display.text.byte_at(offset));
        self.text = section_text(start, end, |offset| display.text.byte_at(offset));
        start
    }

    fn id(&self, slot: u64) -> Option<NodeId> {
        (self.revision < (u64::MAX - READER_ID_START) / NODE_COUNT)
            .then(|| NodeId(READER_ID_START + self.revision * NODE_COUNT + slot))
    }
}

fn section_text(start: i32, end: i32, byte: impl Fn(i32) -> u8) -> String {
    let bytes = (start..end).map(byte).collect();
    String::from_utf8(bytes).unwrap_or_else(|_| "Reader text is unavailable.".to_owned())
}

fn section_range(length: i32, index: i32, byte: impl Fn(i32) -> u8) -> (i32, i32) {
    let edge = |mut offset: i32| {
        offset = offset.min(length);
        if offset < length {
            while offset > 0 && byte(offset) & 0xC0 == 0x80 {
                offset -= 1;
            }
        }
        offset
    };
    (
        edge(index * SECTION_STRIDE),
        edge((index + 1).saturating_mul(SECTION_STRIDE)),
    )
}

#[cfg(feature = "plant-link-check")]
fn section_index_at(length: i32, position: i32, byte: impl Fn(i32) -> u8) -> i32 {
    let last = length.saturating_sub(1).max(0);
    let position = position.clamp(0, last);
    let index = position / SECTION_STRIDE;
    let (_, next) = section_range(length, index, byte);
    index + i32::from(position >= next && next < length)
}

fn bounds(widget: &impl WidgetExt) -> Rect {
    Rect::new(
        widget.x().into(),
        widget.y().into(),
        f64::from(widget.x()) + f64::from(widget.w()),
        f64::from(widget.y()) + f64::from(widget.h()),
    )
}

fn focused(widget: &impl WidgetExt) -> bool {
    app::focus().is_some_and(|focus| focus.as_widget_ptr() == widget.as_widget_ptr())
}

impl Reader {
    pub(in crate::dynamic_panes) fn ax_append(
        &self,
        nodes: &mut Vec<(NodeId, Node)>,
        focus: &mut NodeId,
    ) -> Option<NodeId> {
        let sections = self.sections.as_ref()?;
        if !self.panel.visible_r() || !self.panel.active_r() || !self.is_open() {
            return None;
        }
        let group = sections.id(0)?;
        let mut children = Vec::new();
        let mut add = |slot, node, has_focus| {
            let id = sections.id(slot).expect("reader revision checked");
            if has_focus {
                *focus = id;
            }
            children.push(id);
            nodes.push((id, node));
        };

        #[cfg(feature = "plant-link-check")]
        if self.image.panel.visible_r() {
            let mut heading = Node::new(Role::Heading);
            heading.set_level(2);
            heading.set_label(self.image.title.label());
            heading.set_bounds(bounds(&self.image.title));
            add(1, heading, false);
            let mut status = Node::new(Role::Label);
            status.set_label(self.image.status.label());
            status.set_bounds(bounds(&self.image.status));
            add(2, status, false);
            if self.image.has_pixels() {
                let mut graphic = Node::new(Role::Image);
                graphic.set_label(self.image.title.label());
                graphic.set_description(self.image.status.label());
                graphic.set_bounds(bounds(&self.image.canvas));
                add(3, graphic, false);
            }
            let (_, button) = self.image.close.make_node(&[]);
            add(5, button, focused(&self.image.close));
            let (_, mut reload) = self.image.reload.make_node(&[]);
            if !self.image.reload.active_r() {
                reload.set_disabled();
                reload.remove_action(Action::Click);
                reload.remove_action(Action::Focus);
            }
            add(6, reload, focused(&self.image.reload));
            let mut document = Node::new(Role::Document);
            document.set_bounds(bounds(&self.image.panel));
            document.set_children(children);
            nodes.push((group, document));
            return Some(group);
        }

        let mut heading = Node::new(Role::Heading);
        heading.set_label(self.heading.as_str());
        heading.set_level(2);
        heading.set_bounds(bounds(&self.title));
        add(1, heading, false);
        let mut status = Node::new(Role::Label);
        let label = self.status.label();
        if let Some(detail) = self.status.tooltip().filter(|detail| detail != &label) {
            status.set_description(detail);
        }
        status.set_label(label);
        status.set_bounds(bounds(&self.status));
        add(2, status, false);

        let mut body = Node::new(Role::Label);
        body.set_description(if sections.count > 1 {
            format!(
                "Reader text, section {} of {}",
                sections.index + 1,
                sections.count
            )
        } else {
            "Reader text".into()
        });
        body.set_label(sections.text.as_str());
        body.set_read_only();
        body.set_bounds(bounds(&self.surface.display));
        body.add_action(Action::Focus);
        add(
            3,
            body,
            self.outline.is_none() && focused(&self.surface.display),
        );

        for (slot, button) in [
            (4, &self.source),
            (5, &self.close),
            (6, &self.previous_section),
            (7, &self.next_section),
            (10, &self.outline_button),
            (24, &self.outline_scope),
        ] {
            if !button.visible_r() {
                continue;
            }
            let (_, mut node) = button.make_node(&[]);
            if slot == 24 {
                node.set_label(format!("Outline view: {}", button.label()));
                if let Some(detail) = button.tooltip() {
                    node.set_description(detail);
                }
            }
            if slot == 6 && self.outline.is_none() {
                node.set_label("Previous text section");
            }
            if slot == 7 && self.outline.is_none() {
                node.set_label("Next text section");
            }
            if !button.active_r() {
                node.set_disabled();
                node.remove_action(Action::Click);
                node.remove_action(Action::Focus);
            }
            add(slot, node, button.active_r() && focused(button));
        }
        #[cfg(feature = "plant-link-check")]
        for (slot, button) in [(8, &self.next_link), (9, &self.open_link)] {
            if !button.visible_r() {
                continue;
            }
            let (_, mut node) = button.make_node(&[]);
            if slot == 9 && !self.chosen_link_label.is_empty() {
                node.set_label(format!("Open local link · {}", self.chosen_link_label));
            }
            if !button.active_r() {
                node.set_disabled();
                node.remove_action(Action::Click);
                node.remove_action(Action::Focus);
            }
            add(slot, node, button.active_r() && focused(button));
        }
        if self.outline_filter.visible_r() {
            let mut field = Node::new(Role::TextInput);
            field.set_label("Filter outline");
            field.set_value(self.outline_filter.value());
            field.set_bounds(bounds(&self.outline_filter));
            field.add_action(Action::Focus);
            field.add_action(Action::SetValue);
            add(19, field, focused(&self.outline_filter));
        }
        if self.source_window.get().is_some() {
            for (slot, button) in [
                (20, &self.previous_source),
                (21, &self.next_source),
                (23, &self.source_go),
            ] {
                let (_, mut node) = button.make_node(&[]);
                if !button.active_r() {
                    node.set_disabled();
                    node.remove_action(Action::Click);
                    node.remove_action(Action::Focus);
                }
                add(slot, node, button.active_r() && focused(button));
            }
            let mut field = Node::new(Role::TextInput);
            field.set_label("Source byte number");
            field.set_value(self.source_position.value());
            field.set_bounds(bounds(&self.source_position));
            field.add_action(Action::Focus);
            field.add_action(Action::SetValue);
            add(22, field, focused(&self.source_position));
        }
        if let Some(view) = &self.outline {
            let list_id = sections.id(25)?;
            let mut list = Node::new(Role::ListBox);
            list.set_label("Authored outline entries");
            list.set_bounds(bounds(&self.surface.display));
            list.add_action(Action::Focus);
            let mut options = Vec::new();
            let list_focused = focused(&self.surface.display);
            if list_focused {
                *focus = list_id;
            }
            for (slot, index) in view.range().enumerate() {
                let row_id = sections.id(11 + slot as u64)?;
                let mut row = Node::new(Role::ListBoxOption);
                row.set_label(
                    view.entry(index)
                        .expect("visible outline row")
                        .label
                        .as_str(),
                );
                row.set_selected(index == view.selected);
                row.add_action(Action::Click);
                if index == view.selected {
                    list.set_active_descendant(row_id);
                    if list_focused {
                        *focus = row_id;
                    }
                }
                options.push(row_id);
                nodes.push((row_id, row));
            }
            list.set_children(options);
            children.push(list_id);
            nodes.push((list_id, list));
        }
        let mut document = Node::new(Role::Document);
        document.set_bounds(bounds(&self.panel));
        document.set_children(children);
        nodes.push((group, document));
        Some(group)
    }

    pub(in crate::dynamic_panes) fn ax_revision_is(&self, revision: u64) -> bool {
        self.sections
            .as_ref()
            .is_some_and(|sections| sections.is_current(revision))
    }

    pub(in crate::dynamic_panes) fn ax_focus_body(&mut self) {
        if self.panel.visible_r() && self.panel.active_r() {
            #[cfg(feature = "plant-link-check")]
            if self.image.panel.visible_r() {
                let _ = self.image.close.take_focus();
                return;
            }
            let _ = self.surface.display.take_focus();
        }
    }

    pub(in crate::dynamic_panes) fn ax_action(
        &mut self,
        request: &ActionRequest,
    ) -> Option<(Ticket, u64, Event)> {
        let revision = self.sections.as_ref()?.revision;
        let ticket = self.shown.get()?;
        if !self.panel.visible_r() || !self.panel.active_r() || !self.is_open() {
            return None;
        }
        let sections = self.sections.as_ref()?;
        #[cfg(feature = "plant-link-check")]
        if self.image.panel.visible_r() {
            for (slot, button, event) in [
                (
                    5,
                    &mut self.image.close,
                    Event::CloseImage(self.image_revision.get()),
                ),
                (
                    6,
                    &mut self.image.reload,
                    Event::ReloadImage(self.image_revision.get()),
                ),
            ] {
                if sections.id(slot) != Some(request.target) || !button.active_r() {
                    continue;
                }
                match request.action {
                    Action::Click => return Some((ticket, revision, event)),
                    Action::Focus => {
                        let _ = button.take_focus();
                    }
                    _ => {}
                }
            }
            return None;
        }
        if request.action == Action::Focus
            && (sections.id(3) == Some(request.target)
                || (self.outline.is_some() && sections.id(25) == Some(request.target)))
        {
            self.ax_focus_body();
            return None;
        }
        #[cfg(feature = "plant-link-check")]
        for (slot, button, event) in [
            (8, &mut self.next_link, Event::NextLocalLink),
            (
                9,
                &mut self.open_link,
                Event::OpenSelectedLink(self.link_choice_revision.get()),
            ),
        ] {
            if sections.id(slot) != Some(request.target)
                || !button.visible_r()
                || !button.active_r()
            {
                continue;
            }
            match request.action {
                Action::Click => return Some((ticket, revision, event)),
                Action::Focus => {
                    let _ = button.take_focus();
                }
                _ => {}
            }
            return None;
        }
        if sections.id(19) == Some(request.target) && self.outline_filter.visible_r() {
            match (request.action, &request.data) {
                (Action::Focus, _) => {
                    let _ = self.outline_filter.take_focus();
                }
                (Action::SetValue, Some(ActionData::Value(query))) => {
                    return Some((
                        ticket,
                        revision,
                        Event::OutlineFilter(super::outline::bounded_filter(query).to_owned()),
                    ));
                }
                _ => {}
            }
            return None;
        }
        if let Some(window) = self.source_window.get() {
            if sections.id(22) == Some(request.target) {
                match (request.action, &request.data) {
                    (Action::Focus, _) => {
                        let _ = self.source_position.take_focus();
                    }
                    (Action::SetValue, Some(ActionData::Value(value))) => {
                        let bounded: String = value.chars().take(20).collect();
                        self.source_position.set_value(&bounded);
                    }
                    _ => {}
                }
                return None;
            }
            for (slot, button, event) in [
                (
                    20,
                    &mut self.previous_source,
                    Event::SourceMove(super::SourceMove::Previous, window),
                ),
                (
                    21,
                    &mut self.next_source,
                    Event::SourceMove(super::SourceMove::Next, window),
                ),
                (
                    23,
                    &mut self.source_go,
                    Event::SourceGo(
                        self.source_position.value().chars().take(20).collect(),
                        window,
                    ),
                ),
            ] {
                if sections.id(slot) != Some(request.target) || !button.active_r() {
                    continue;
                }
                match request.action {
                    Action::Click => return Some((ticket, revision, event)),
                    Action::Focus => {
                        let _ = button.take_focus();
                    }
                    _ => {}
                }
                return None;
            }
        }
        if request.action == Action::Click {
            if let Some(view) = &self.outline {
                if let Some((_, row)) = view
                    .range()
                    .enumerate()
                    .find(|(slot, _)| sections.id(11 + *slot as u64) == Some(request.target))
                {
                    return Some((ticket, revision, Event::OutlineOpen(row)));
                }
            }
        }
        for (slot, button, event) in [
            (4, &mut self.source, Event::ToggleSource),
            (5, &mut self.close, Event::Close),
            (6, &mut self.previous_section, Event::TextSection(-1)),
            (7, &mut self.next_section, Event::TextSection(1)),
            (10, &mut self.outline_button, Event::ToggleOutline),
            (24, &mut self.outline_scope, Event::OutlineScope),
        ] {
            if sections.id(slot) != Some(request.target)
                || !button.visible_r()
                || !button.active_r()
            {
                continue;
            }
            match request.action {
                Action::Click => return Some((ticket, revision, event)),
                Action::Focus => {
                    let _ = button.take_focus();
                }
                _ => {}
            }
            break;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_sections_are_contiguous_utf8_bounded_and_lossless() {
        let text = format!(
            "{}🔍{}界{}",
            "x".repeat(4092),
            "y".repeat(4088),
            "z".repeat(4101)
        );
        let len = text.len() as i32;
        let mut previous = 0;
        for index in 0..=(len - 1) / SECTION_STRIDE {
            let (start, end) = section_range(len, index, |offset| text.as_bytes()[offset as usize]);
            assert_eq!(previous, start);
            assert!(text.is_char_boundary(start as usize));
            assert!(text.is_char_boundary(end as usize));
            assert!(end - start <= 4096);
            assert_eq!(
                section_text(start, end, |offset| text.as_bytes()[offset as usize]),
                &text[start as usize..end as usize]
            );
            previous = end;
        }
        assert_eq!(previous, len);
    }

    #[cfg(feature = "plant-link-check")]
    #[test]
    fn jump_uses_rounded_utf8_section_boundaries() {
        let text = format!("{}🔍{}界rest", "x".repeat(4091), "y".repeat(4090));
        let length = text.len() as i32;
        let byte = |offset| text.as_bytes()[offset as usize];
        assert_eq!(section_index_at(length, 4090, byte), 0);
        assert_eq!(section_index_at(length, 4091, byte), 1);
        assert_eq!(section_index_at(length, 4094, byte), 1);
        assert_eq!(section_index_at(length, 8184, byte), 1);
        assert_eq!(section_index_at(length, 8185, byte), 2);
        assert_eq!(section_index_at(length, length, byte), 2);
    }

    #[test]
    fn a_new_publication_changes_every_reader_action_id() {
        let old = TextSections {
            revision: 1,
            ..TextSections::default()
        };
        let new = TextSections {
            revision: 2,
            ..TextSections::default()
        };
        for slot in 0..NODE_COUNT {
            let id = old.id(slot).unwrap();
            assert!(id.0 >= READER_ID_START);
            assert!((0..NODE_COUNT).all(|other| new.id(other) != Some(id)));
        }
    }

    #[test]
    fn two_actions_from_the_same_snapshot_cannot_both_change_sections() {
        let mut sections = TextSections {
            revision: 12,
            ..TextSections::default()
        };
        let old_requests = [sections.revision, sections.revision];
        let mut applied = 0;
        for revision in old_requests {
            if sections.is_current(revision) {
                applied += 1;
                sections.revision += 1;
            }
        }
        assert_eq!(applied, 1);
    }
}
