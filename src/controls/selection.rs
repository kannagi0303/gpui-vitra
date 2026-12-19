//! GPUI Component 1.0 medium controls. Glass uses the same Base primitives
//! so the lens can live inside each indicator, below the mark and label.
use crate::{Glass, effects::round_glass, glass, theme::VitraTheme};
use gpui::{
    App, ElementId, MouseButton, SharedString, StyleRefinement, Window, div, prelude::*, px,
    relative,
};
use gpui_base::{
    Checkbox as BaseCheckbox, CheckboxIndicator, CheckboxState, LayoutDirection,
    LogicalStyledExt as _, Switch, SwitchThumb, SwitchTrack, spring,
};
use gpui_component::{
    ActiveTheme, IconName, IconNamed, Size, StyleSized as _, StyledExt as _, ThemeStyled as _,
    text::Text,
};

enum Kind {
    Toggle,
    Checkbox,
}

type Change = Box<dyn Fn(bool, &mut Window, &mut App)>;

struct Selection {
    kind: Kind,
    id: ElementId,
    label: SharedString,
    checked: bool,
    change: Change,
    style: StyleRefinement,
}

// Expose distinct control types with the same controlled-value API.
macro_rules! selection_control {
    ($name:ident) => {
        #[derive(IntoElement)]
        pub struct $name(Selection);

        impl $name {
            pub fn new(id: impl Into<ElementId>) -> Self {
                Self(Selection {
                    kind: Kind::$name,
                    id: id.into(),
                    label: SharedString::default(),
                    checked: false,
                    change: Box::new(|_, _, _| {}),
                    style: Default::default(),
                })
            }

            pub fn label(mut self, label: impl Into<SharedString>) -> Self {
                self.0.label = label.into();
                self
            }

            pub fn checked(mut self, checked: bool) -> Self {
                self.0.checked = checked;
                self
            }

            /// Update the caller's model and supply the new value on the next render.
            pub fn on_change(
                mut self,
                change: impl Fn(bool, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.change = Box::new(change);
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.0.style
            }
        }

        impl RenderOnce for $name {
            fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.render(window, cx)
            }
        }
    };
}

selection_control!(Toggle);
selection_control!(Checkbox);

impl Selection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            kind,
            id,
            label,
            checked,
            change,
            style,
        } = self;
        let vitra = VitraTheme::current(cx);
        let spec = vitra.selection;
        if !vitra.glass_enabled() {
            return match kind {
                Kind::Toggle => gpui_component::switch::Switch::new(id)
                    .checked(checked)
                    .label(label)
                    .refine_style(&style)
                    .on_change(move |value, window, cx| change(*value, window, cx))
                    .into_any_element(),
                Kind::Checkbox => gpui_component::checkbox::Checkbox::new(id)
                    .checked(checked)
                    .label(label)
                    .refine_style(&style)
                    .on_change(move |value, window, cx| change(*value, window, cx))
                    .into_any_element(),
            };
        }
        let focus = window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ring = focus.is_focused(window) && window.last_input_was_keyboard();
        let theme = cx.theme();
        let tint = theme.primary.opacity(spec.checked_opacity.clamp(0., 1.));
        match kind {
            Kind::Toggle => {
                // Same medium track, thumb and spring keys as Component Switch.
                let height = spec.track_height.max(px(3.));
                let width = spec.track_width.max(height);
                let inset = spec.thumb_inset.clamp(px(1.), (height - px(1.)) * 0.5);
                let thumb = height - inset * 2;
                let radius = if theme.radius >= px(4.) {
                    height
                } else {
                    theme.radius
                };
                let travel = spring(
                    (id.clone(), "thumb"),
                    if checked {
                        width - thumb - inset * 2
                    } else {
                        px(0.)
                    },
                    theme.motion_tokens().spring_move.with_travel(true),
                    window,
                    cx,
                );
                let theme = cx.theme();
                let track = SwitchTrack::new((id.clone(), "track"))
                    .checked(checked)
                    .relative()
                    .w(width)
                    .h(height)
                    .flex_shrink_0()
                    .rounded(radius)
                    .flex_row_dir(cx)
                    .items_center()
                    .border_1()
                    .border_color(theme.transparent)
                    .p(inset - px(1.))
                    .bg(if checked { tint } else { theme.switch })
                    .child(glass(Glass::Control, radius.into()))
                    .when(ring, |t| t.focus_ring_style(window, cx))
                    .child(
                        SwitchThumb::new(checked)
                            .relative()
                            .rounded(radius)
                            .size(thumb)
                            .inset_s(travel, cx)
                            .bg(theme.switch_thumb.opacity(spec.thumb_opacity.clamp(0., 1.)))
                            .child(round_glass(Glass::Play)),
                    );
                div()
                    .refine_style(&style)
                    .child(
                        Switch::new(id)
                            .checked(checked)
                            .accessibility_label(label.clone())
                            .tab_stop(true)
                            .track_focus(&focus)
                            .on_change(move |next, _, window, cx| change(next, window, cx))
                            .h_flex()
                            .gap_2()
                            .items_start()
                            .when(LayoutDirection::global(cx).is_rtl(), |r| {
                                r.flex_row_reverse()
                            })
                            .child(track)
                            .child(
                                div()
                                    .min_w_0()
                                    .line_height(height)
                                    .input_text_size(Size::Medium)
                                    .child(Text::from(label)),
                            ),
                    )
                    .into_any_element()
            }
            Kind::Checkbox => {
                let state = if checked {
                    CheckboxState::Checked
                } else {
                    CheckboxState::Unchecked
                };
                let opacity = spring(
                    (id.clone(), "mark"),
                    if checked { 1. } else { 0. },
                    theme.motion_tokens().spring_control,
                    window,
                    cx,
                );
                let theme = cx.theme();
                let radius = theme.radius.min(spec.checkbox_max_radius.max(px(0.)));
                let indicator = CheckboxIndicator::new()
                    .state(state)
                    .relative()
                    .size_4()
                    .flex_shrink_0()
                    .rounded(radius)
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(if checked { tint } else { theme.button })
                    .child(glass(Glass::Control, radius.into()))
                    .child(
                        gpui::svg()
                            .path(gpui_component::resolve_icon_path(
                                IconName::Check.path(),
                                cx,
                            ))
                            .size_3()
                            .text_color(theme.primary_foreground)
                            .opacity(opacity),
                    );
                BaseCheckbox::new(id)
                    .state(state)
                    .accessibility_label(label.clone())
                    .tab_stop(true)
                    .track_focus(&focus)
                    .on_change(move |next, _, window, cx| {
                        window.prevent_default();
                        change(next == CheckboxState::Checked, window, cx);
                    })
                    .h_flex()
                    .flex_row_dir(cx)
                    .gap_2()
                    .items_start()
                    .line_height(relative(1.))
                    .text_color(theme.foreground)
                    .input_text_size(Size::Medium)
                    .rounded(theme.radius * 0.5)
                    .when(ring, |r| r.focus_ring_style(window, cx))
                    .refine_style(&style)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .h(gpui::rems(0.875 * 1.25))
                            .flex_none()
                            .child(indicator),
                    )
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .line_height(relative(1.25))
                            .child(Text::from(label)),
                    )
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .into_any_element()
            }
        }
    }
}
