use gpui::{prelude::*, px};

pub use crate::Glass;

pub fn glass_enabled(cx: &gpui::App) -> bool {
    crate::theme::VitraTheme::current(cx).glass_enabled()
}

// GPUI owns layout, stacking, clipping, event routing and focus. Insert a
// non-interactive paint command between the lower layers and the content.
pub trait GlassExt: ParentElement + Sized {
    fn glass(self, material: Glass) -> Self {
        self.child(layer(material))
    }
}
impl GlassExt for gpui::Div {}

// Component Button paints its built-in label before any extra children.
// Keep the effect underneath the entire native control, including its icon.
pub const WINDOW_RADIUS: f32 = 8.;
pub const BUTTON_RADIUS: f32 = 6.;
pub const BUTTON_STROKE: f32 = 0.85;
// Textarea supplies this inset internally, independent of the app font scale.
pub const FIELD_SIZE: gpui_component::Size = gpui_component::Size::Small;
pub const FIELD_FONT: f32 = 13.;
pub fn control(
    button: gpui_component::button::Button,
    glass: bool,
    kind: Option<Glass>,
) -> gpui::Div {
    control_surface(styled_button(button, glass), glass, kind).flex_none()
}

pub(super) fn styled_button(
    button: gpui_component::button::Button,
    glass: bool,
) -> gpui_component::button::Button {
    button.when(glass, |b| {
        b.rounded(px(BUTTON_RADIUS)).border(px(BUTTON_STROKE))
    })
}

pub(super) fn control_surface(
    content: impl IntoElement,
    glass: bool,
    kind: Option<Glass>,
) -> gpui::Div {
    gpui::div()
        .relative()
        .flex()
        // Disabled controls keep the native muted stroke without cursor lighting.
        .when_some(kind.filter(|_| glass), |d, k| d.glass(k))
        .child(content)
}

pub fn layer(material: Glass) -> gpui::Canvas<()> {
    glass_layer(
        material,
        match material {
            Glass::Control | Glass::Primary => BUTTON_RADIUS,
            Glass::Field | Glass::CardFrost => 0.,
            _ => WINDOW_RADIUS,
        },
    )
}

// Use the editor underlay even for disabled fields. The native button
// retains focus, hover, press and disabled text states.
pub(super) fn field_button(
    button: gpui_component::button::Button,
    enabled: bool,
    progress: Option<impl IntoElement>,
    cx: &gpui::App,
) -> gpui::Div {
    use gpui_component::{ActiveTheme, button::ButtonVariants};
    let theme = cx.theme();
    let surface = gpui::div().relative().flex();
    if glass_enabled(cx) {
        return surface
            .child(field_with_progress(progress))
            .child(button.ghost().rounded(px(0.)));
    }
    let button = button.rounded(px(2.)).border_1();
    let background = if enabled && !theme.is_dark() {
        gpui::rgb(0xffffff).into()
    } else {
        theme.background
    };
    if let Some(fill) = progress {
        surface
            .child(
                gpui::div()
                    .absolute()
                    .inset_0()
                    .rounded(px(2.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(background)
                    .child(fill),
            )
            .child(button.border_color(theme.transparent).bg(theme.transparent))
    } else {
        surface.child(button.border_color(theme.border).bg(background))
    }
}

pub(super) fn field_action(
    button: gpui_component::button::Button,
    glass: bool,
    enabled: bool,
    trigger: impl FnOnce(gpui_component::button::Button) -> gpui::AnyElement,
) -> gpui::Div {
    let radius = 2.0;
    gpui::div()
        .relative()
        .flex()
        .when(glass && enabled, |d| {
            d.child(glass_layer(Glass::Control, radius))
        })
        .child(trigger(
            button
                .rounded(px(radius))
                .when(glass, |b| b.border(px(BUTTON_STROKE))),
        ))
}

fn glass_layer(material: Glass, corner: f32) -> gpui::Canvas<()> {
    crate::effects::glass_surface(material, move |height| match material {
        Glass::Title => 0.,
        Glass::Play => height * 0.5,
        _ => corner,
    })
}

// Loading locks the action without applying the disabled palette.
// A running action that can still be cancelled remains interactive instead.
pub(super) fn task_button(
    button: gpui_component::button::Button,
    running: bool,
    enabled: bool,
    dark: bool,
) -> gpui_component::button::Button {
    use gpui_component::Disableable;
    button
        .disabled(!running && !enabled)
        .loading(running)
        .when(running && dark, |b| {
            b.bg(gpui::rgba(0xffffff29))
                .border_color(gpui::rgba(0xffffff70))
                .text_color(gpui::rgb(0xffffff))
        })
}

// The panel is a paint-only sibling below the editor. Its stroke cannot
// change the editor's padding or the flex measurements of its parent.
pub fn field_panel() -> gpui::Div {
    field_with_progress(None::<gpui::Div>)
}

// Measure progress inside the field border, independently of the button's
// label padding and the editor's scroll position. Text paints above this layer.
pub fn field_with_progress(progress: Option<impl IntoElement>) -> gpui::Div {
    gpui::div().absolute().inset_0().glass(Glass::Field).child(
        gpui::div()
            .absolute()
            .inset_0()
            // Glass::Field paints the stroke. Reserve the same inset for progress.
            .border_1()
            .border_color(gpui::transparent_black())
            .children(progress),
    )
}

pub fn field_surface(content: impl IntoElement, glass: bool) -> gpui::Div {
    gpui::div()
        .relative()
        .size_full()
        .when(glass, |d| d.child(field_panel()))
        .child(content)
}

/// Style an existing editor without replacing its state, prefix or event handlers.
/// The caller supplies the panel when using a transparent field.
pub fn field_input(
    editor: gpui_component::input::Input,
    scale: f32,
    transparent: bool,
) -> gpui_component::input::Input {
    editor
        .size_full()
        .appearance(!transparent)
        .rounded(px(0.))
        .text_size(px(FIELD_FONT * scale))
        .px(FIELD_SIZE.input_px())
        .py_0()
}
