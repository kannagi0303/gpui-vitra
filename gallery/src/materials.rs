use gpui_vitra::component::ActiveTheme;
use gpui_vitra::controls::surface;
use gpui_vitra::prelude::*;
use gpui_vitra::{Div, FontWeight};

pub(super) use crate::spec::COLORS;

pub(super) fn mark() -> Div {
    div().flex().items_center().gap(px(2.)).children(
        COLORS
            .into_iter()
            .zip(crate::spec::MARK.map(f32::from))
            .map(|(color, h)| div().rounded_full().w(px(5.)).h(px(h)).bg(rgb(color))),
    )
}

pub(super) fn showcase(cx: &App) -> Div {
    let enabled = VitraTheme::current(cx).glass_enabled();
    let mut grid = div().flex().flex_wrap().gap_3();
    for (name, kind) in [
        ("Primary", Some(Glass::Primary)),
        ("Control", Some(Glass::Control)),
        ("Field", Some(Glass::Field)),
        ("Card", Some(Glass::Card)),
        ("Card frost", Some(Glass::CardFrost)),
        ("Inset", Some(Glass::Inset)),
        ("Panel", Some(Glass::Panel)),
        ("Popup", Some(Glass::Popup)),
        ("Title", Some(Glass::Title)),
        ("Play", Some(Glass::Play)),
        ("Player", Some(Glass::Player)),
        ("Reference", None),
    ] {
        let sample = div()
            .relative()
            .w(px(200.))
            .h(px(62.))
            .child(Chart(19))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .relative()
                            .h(px(48.))
                            .w(px(if matches!(kind, Some(Glass::Play)) {
                                48.
                            } else {
                                132.
                            }))
                            .when_some(kind.filter(|_| enabled), |d, kind| {
                                d.child(surface::layer(kind))
                            }),
                    ),
            );
        grid = grid.child(
            div().flex().flex_col().gap_1().child(sample).child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(crate::tr(name)),
            ),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(crate::tr(if enabled {
                    "Player lens"
                } else {
                    "Flat reference · Switch to Glass to see refraction"
                })),
        )
        .child(
            div()
                .relative()
                .h(px(108.))
                .w_full()
                .child(Chart(43))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .relative()
                                .w(gpui::relative(0.70))
                                .h(gpui::relative(0.54))
                                .when(enabled, |d| d.child(glass(Glass::Player, 26.))),
                        ),
                ),
        )
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(crate::tr("Material samples")),
        )
        .child(grid)
}

#[derive(IntoElement)]
struct Chart(usize);
impl gpui::RenderOnce for Chart {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        // Ordinary GPUI elements behind the lens expose real scene refraction.
        div()
            .flex()
            .items_center()
            .justify_between()
            .size_full()
            .children((0..self.0).map(|i| {
                let color = COLORS[i * COLORS.len() / self.0];
                div()
                    .w(px(3.))
                    .h(gpui::relative(0.82 + 0.16 * (i as f32 * 0.43).sin()))
                    .rounded_full()
                    .bg(rgb(color))
            }))
    }
}
