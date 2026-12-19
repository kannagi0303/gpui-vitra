use crate::Glass;
use gpui::{IntoElement, Styled, canvas};
use gpui_component::ActiveTheme;
use vitra_glass::aura::{AuraLayer, ambient_uniforms};

/// Paint as the first child inside a relative container, before its foreground.
pub fn glass(material: Glass, radius: f32) -> impl IntoElement {
    glass_surface(material, move |_| radius)
}

pub(crate) fn round_glass(material: Glass) -> impl IntoElement {
    glass_surface(material, |height| height * 0.5)
}

pub(crate) fn glass_surface(
    material: Glass,
    radius: impl Fn(f32) -> f32 + 'static,
) -> gpui::Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            material.paint_themed(
                bounds,
                radius(bounds.size.height.into()),
                window,
                !cx.theme().is_dark(),
            );
        },
    )
    .absolute()
    .inset_0()
}

/// Keep one slot per visible layer. The caller owns the animation clock.
#[derive(Default)]
pub struct AuraLight {
    slot: AuraLayer,
}

impl AuraLight {
    /// Ambient variant of the original music shader, using synthetic pulse data.
    pub fn ambient(&self, seconds: f32) -> impl IntoElement + use<> {
        let slot = self.slot.clone();
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                let size = bounds.size;
                let scale = window.scale_factor();
                let width = f32::from(size.width) * scale;
                let height = f32::from(size.height) * scale;
                if width < 2.0 || height < 2.0 {
                    return;
                }
                let data = ambient_uniforms(seconds, width, height, cx.theme().is_dark());
                slot.paint(bounds, data, window);
            },
        )
        .absolute()
        .inset_0()
    }
}
