//! A controlled, single-choice popup. Callers own localization and selection.
use super::Button;
use crate::theme::metrics;
use gpui::{App, ElementId, SharedString, Window, prelude::*, px};
use gpui_component::menu::PopupMenuItem;

#[derive(IntoElement)]
pub struct Select {
    button: Button,
    scale: f32,
}

impl Select {
    pub fn new<T: Clone + PartialEq + 'static>(
        id: impl Into<ElementId>,
        current: T,
        items: impl IntoIterator<Item = (T, String)>,
        on_change: impl Fn(T, &mut Window, &mut App) + 'static,
    ) -> Self {
        let items: Vec<_> = items.into_iter().collect();
        let label = items
            .iter()
            .find(|(value, _)| *value == current)
            .map(|(_, label)| label.clone())
            .unwrap_or_default();
        let on_change = std::rc::Rc::new(on_change);
        let button = Button::new(id)
            .compact_surface()
            .label(label)
            .dropdown_caret(true)
            .dropdown_menu(move |mut menu, _, _| {
                for (value, label) in &items {
                    let change = on_change.clone();
                    let value = value.clone();
                    menu = menu.item(
                        PopupMenuItem::new(label.clone())
                            .checked(value == current)
                            .on_click(move |_, window, cx| change(value.clone(), window, cx)),
                    );
                }
                menu
            });
        Self { button, scale: 1. }
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.label(label);
        self
    }
    pub fn tooltip(mut self, hint: impl Into<SharedString>) -> Self {
        self.button = self.button.tooltip(hint);
        self
    }
}
impl RenderOnce for Select {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.button
            .scale(self.scale)
            .py_0()
            .h(px(metrics::ACTION_HEIGHT * self.scale))
            .px(px(8. * self.scale))
            .min_w(px(100. * self.scale))
            .max_w_full()
    }
}
