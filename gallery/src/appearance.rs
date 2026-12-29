use super::*;
use gpui::{BoxShadow, Hsla};
use gpui_vitra::component::input::Input;

pub(super) struct WindowStyle {
    pub fill: Hsla,
    pub ink: Hsla,
    pub soft: Hsla,
    pub title: Hsla,
    pub border: Hsla,
    pub shadow: Vec<BoxShadow>,
}

impl Desktop {
    fn sample_soft_for(&self, dark: bool, glass: bool) -> Hsla {
        let colors = match (glass, self.preset) {
            (true, 3) => [0x402953, 0xebddff],
            (true, 1) => [0x172e47, 0xedf6ff],
            _ => [0x344761, 0xdce5f4],
        };
        rgb(colors[dark as usize]).into()
    }
    pub(crate) fn sample_soft(&self, cx: &App) -> Hsla {
        self.sample_soft_for(
            cx.theme().is_dark(),
            VitraTheme::current(cx).glass_enabled(),
        )
    }
    pub(super) fn accent_rgb(&self) -> u32 {
        self.accent
    }
    pub(super) fn window_style(&self, dark: bool, glass: bool) -> WindowStyle {
        let base: u32 = if dark { 0x070f20 } else { 0xdeebff };
        let hue: u32 = [0x739ad0, 0x78dfef, 0xbfdbff, 0x79499f][self.preset];
        let mix = if glass { self.tint / 100. } else { 0. };
        let channel = |shift: u32| {
            let a = ((base >> shift) & 255) as f32;
            let b = ((hue >> shift) & 255) as f32;
            (a + (b - a) * mix).round() as u32
        };
        let pane = (channel(16) << 16) | (channel(8) << 8) | channel(0);
        let crystal = glass && self.preset == 1;
        let dusk = glass && self.preset == 3;
        let pair = |night, day| if dark { night } else { day };
        let ink = if dusk {
            pair(0xfffaff, 0x241935)
        } else {
            pair(0xf5f7ff, 0x13263e)
        };
        let soft = self.sample_soft_for(dark, glass);
        let edge = if dusk {
            pair(0xf1ddff47, 0x3c22503d)
        } else if crystal {
            pair(0xeffaff6b, 0x23385359)
        } else {
            pair(0xffffff29, 0x28467829)
        };
        let shadow = |dy, blur, color| {
            BoxShadow::new(px(0.), px(dy), rgba(color).into()).blur_radius(px(blur))
        };
        WindowStyle {
            fill: Hsla::from(rgb(pane)).opacity(if glass { self.fill / 100. } else { 1. }),
            ink: rgb(ink).into(),
            soft,
            border: rgba(edge).into(),
            title: rgba(if dusk {
                pair(0x21153961, 0xffffff99)
            } else {
                pair(0x111c3445, 0xffffff70)
            })
            .into(),
            shadow: if !glass {
                vec![shadow(7., 18., 0x06132a26)]
            } else if crystal {
                vec![shadow(8., 24., 0x05173340), shadow(1., 4., 0x07152938)]
            } else {
                vec![shadow(18., 54., 0x04112744), shadow(3., 10., 0x04112722)]
            },
        }
    }
}

impl Gallery {
    pub(super) fn ensure_glass(&mut self, cx: &mut Context<Self>) {
        if !VitraTheme::current(cx).glass_enabled() {
            self.desk.cancel_transition();
            self.apply_switch(Target::Surface, cx);
            self.desk.motion.cancel();
        }
    }
    pub(crate) fn choose_preset(&mut self, i: usize, cx: &mut Context<Self>) {
        self.desk.cancel_transition();
        self.desk.preset(i);
        self.ensure_glass(cx);
        self.tip(format!(
            "{} · {}",
            tr(PRESETS[i]),
            tr("Applied to all windows. Drag one over the colored bars.")
        ));
        cx.notify();
    }
    pub(super) fn apply_color(&mut self, cx: &mut Context<Self>) {
        let Some(input) = &self.desk.custom else {
            return;
        };
        let value = input.read(cx).value();
        let s = value.trim().strip_prefix('#').unwrap_or(value.trim());
        if s.len() == 6
            && s.bytes().all(|b| b.is_ascii_hexdigit())
            && let Ok(color) = u32::from_str_radix(s, 16)
        {
            self.switch(Target::Accent(color), cx);
        } else {
            self.desk.invalid_color = true;
            cx.notify()
        }
    }
    pub(super) fn palette_panel(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let d = &self.desk;
        d.launcher
            .panel(
                panel(cx),
                d.size.0 - 14. - (d.size.0 - 28.).clamp(1., 306.) * 0.5,
                62.,
                14.,
                cx,
            )
            .w(px((d.size.0 - 28.).clamp(1., 306.)))
            .max_h(px((d.size.1 - 72.).max(1.)))
            .p_4()
            .rounded(px(17.))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap_3()
            .id("colors")
            .occlude()
            .overflow_y_scroll()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(tr("Accent color")),
            )
            .child(
                line()
                    .gap_2()
                    .children(COLORS.iter().enumerate().map(|(i, &(_, color))| {
                        div()
                            .id(("swatch", i))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .size(px(40.))
                            .bg(rgb(color))
                            .hover(|v| v.border_2().border_color(gpui::white()))
                            .cursor_pointer()
                            .when(color == d.accent, |v| {
                                v.border_2()
                                    .border_color(gpui::white())
                                    .child(div().size(px(12.)).rounded_full().bg(gpui::white()))
                            })
                            .on_click(
                                cx.listener(move |g, _, _, cx| g.switch(Target::Accent(color), cx)),
                            )
                    })),
            )
            .child(tr("Custom color"))
            .child(
                line()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(d.custom.as_ref().unwrap())),
                    )
                    .child(tool("apply-color", tr("Apply"), cx, Self::apply_color)),
            )
            .when(d.invalid_color, |b| {
                b.child(div().text_sm().child(tr("Enter #RRGGBB")))
            })
            .child(d.motion.rim(17., -1., cx))
    }
}
