//! Colors shared by the controls and the window behind them.
use gpui::{App, Global, Hsla};
use gpui_component::Theme;

#[derive(Clone, Copy, Default)]
pub struct Palette {
    /// Optional sRGB accent. None preserves neutral surfaces.
    pub accent: Option<(u8, u8, u8)>,
    /// Applied last on every palette change, including Flat/Glass transitions.
    pub customize: Option<fn(&mut Theme)>,
}

impl Global for Palette {}

impl Palette {
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    /// Window fill, distinct from the editor background. Aura strength ranges from 0 to 1.
    pub fn panel(self, dark: bool, aura: f32) -> Hsla {
        if !dark {
            return self.tint([241, 242, 244], 0.035);
        }
        self.tint([27; 3], 0.024)
            .blend(self.tint([12; 3], 0.024).opacity(aura.clamp(0., 1.)))
    }

    fn tint(self, base: [u8; 3], weight: f32) -> Hsla {
        let Some((r, g, b)) = self.accent else {
            return gpui::rgb(u32::from_be_bytes([0, base[0], base[1], base[2]])).into();
        };
        let channel =
            |a: u8, b: u8| (f32::from(a) * (1. - weight) + f32::from(b) * weight).round() as u8;
        gpui::Hsla::from(gpui::rgb(u32::from_be_bytes([
            0,
            channel(base[0], r),
            channel(base[1], g),
            channel(base[2], b),
        ])))
    }

    pub(super) fn configure(self, theme: &mut Theme, glass: bool) {
        let dark = theme.is_dark();
        let mix = |base, weight| self.tint(base, weight);
        let gray = |night, day| mix([if dark { night } else { day }; 3], 0.);
        let panel = [if dark { 27 } else { 248 }; 3];

        theme.scrollbar_mode = gpui_component::scroll::ScrollbarMode::Always;
        theme.window_radius = gpui::px(crate::controls::surface::WINDOW_RADIUS);
        theme.popover = mix(panel, if dark { 0.020 } else { 0.052 });
        theme.foreground = gray(230, 80);
        theme.popover_foreground = theme.foreground;
        theme.border = gray(60, 190);
        theme.focus_ring = dark;
        if dark && glass {
            theme.input = gpui::rgba(0xffffff2c).into();
            theme.button = gpui::rgba(0xffffff0e).into();
            theme.button_hover = gpui::rgba(0xffffff24).into();
            theme.button_active = gpui::rgba(0xffffff38).into();
            theme.button_foreground = gpui::rgb(0xe6e6e6).into();
            theme.title_bar = gpui::rgba(0x03030370).into();
            theme.background = mix([12, 12, 12], 0.024);
            theme.foreground = gpui::rgb(0xe6e6e6).into();
            theme.popover_foreground = theme.foreground;
            theme.popover = crate::Glass::popover_color();
        } else if dark {
            theme.background = mix([18; 3], 0.024);
            theme.input = theme.border;
            theme.button = gpui::rgb(0x323232).into();
            theme.button_hover = gpui::rgb(0x3f3f3f).into();
            theme.button_active = gpui::rgb(0x4c4c4c).into();
            theme.button_foreground = theme.foreground;
            theme.title_bar = theme.popover;
        } else {
            theme.background = mix([255; 3], 0.012);
            theme.input = theme.border;
            theme.ring = mix([70, 112, 164], 0.30);
            theme.button = mix([225, 228, 232], 0.035);
            theme.button_hover = mix([213, 219, 226], 0.065);
            theme.button_active = mix([194, 202, 212], 0.10);
            theme.button_foreground = gpui::rgb(0x30353b).into();
        }
        if glass && !dark {
            theme.button = gpui::rgba(0xdce3ee18).into();
            theme.button_hover = gpui::rgba(0xa8bfda54).into();
            theme.button_active = gpui::rgba(0x7599c66b).into();
            theme.popover = crate::Glass::light_popover_color();
        }
        if glass {
            // Native switches and checkmarks share the enabled fill. Keep the
            // thumb and glyph opaque so they remain legible over Aura.
            theme.primary =
                mix(if dark { [26, 136, 190] } else { [12, 101, 180] }, 0.20).opacity(0.90);
            theme.primary_foreground = gpui::rgb(0xffffff).into();
            // The lens supplies the rim.
            theme.switch = theme.button;
            theme.switch_thumb = gpui::rgb(0xf9fcff).into();
        }
        theme.selection = mix(if dark { [0, 92, 128] } else { [144, 209, 255] }, 0.55);

        if let Some(customize) = self.customize {
            customize(theme);
        }
    }
}
