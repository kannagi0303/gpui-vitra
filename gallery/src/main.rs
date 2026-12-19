// GPUI derives emit absolute ::gpui paths. This is a local alias, not another dependency.
extern crate gpui_vitra as gpui;
mod materials;
mod samples;

use gpui::{Bounds, Div, Entity, FontWeight, ScrollHandle, WindowBounds, WindowOptions, size};
use gpui_vitra::component::{
    ActiveTheme, Selectable,
    input::InputState,
    scroll::ScrollableElement,
    slider::{SliderEvent, SliderState},
};
use gpui_vitra::component::{Theme, ThemeMode};
use gpui_vitra::controls::{Select, Toggle};
use gpui_vitra::prelude::*;
use std::time::{Duration, Instant};

fn main() -> Result<(), String> {
    Vitra::run(|cx| {
        VitraTheme::current(cx).apply_with(ThemeMode::Dark, Palette::current(cx), cx);
        let bounds = Bounds::centered(None, size(px(920.), px(700.)), cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let open = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("GPUI Vitra Gallery");
                let view = cx.new(|cx| Gallery::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            },
        );
        cx.spawn(async move |cx| {
            if let Err(err) = open.await {
                eprintln!("Could not open Gallery: {err}");
                cx.update(|cx| cx.quit());
            } else {
                cx.update(|cx| cx.activate(true));
            }
        })
        .detach();
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Buttons,
    Fields,
    Materials,
}

struct Gallery {
    page: Page,
    scroll: ScrollHandle,
    aura: AuraLight,
    start: Instant,
    aura_on: bool,
    timer_pending: bool,
    switches: [bool; 2],
    checks: [bool; 2],
    pinned: bool,
    active: bool,
    busy: bool,
    choice: usize,
    inputs: [Entity<InputState>; 3],
    slider: Entity<SliderState>,
    focus: gpui::FocusHandle,
    _events: gpui::Subscription,
    status: String,
    clicks: usize,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let slider = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(100.)
                .step(1.)
                .default_value(42.)
        });
        let events = cx.subscribe(&slider, |_, _, _: &SliderEvent, cx| cx.notify());
        let inputs = ["Editable text", "Read only", "Disabled"]
            .map(|value| cx.new(|cx| InputState::new(window, cx).default_value(value.to_owned())));
        Self {
            page: Page::Buttons,
            scroll: ScrollHandle::default(),
            aura: AuraLight::default(),
            start: Instant::now(),
            aura_on: false,
            timer_pending: false,
            switches: [false, true],
            checks: [false, true],
            pinned: true,
            active: true,
            busy: true,
            choice: 1,
            inputs,
            slider,
            focus: cx.focus_handle(),
            _events: events,
            status: "Hover, press or use Tab to inspect focus.".into(),
            clicks: 0,
        }
    }

    fn report(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.clicks += 1;
        self.status = format!("{}   ·   {}", self.clicks, message.into());
        cx.notify();
    }

    fn header(&self, cx: &mut Context<Self>) -> Div {
        let dark = cx.theme().is_dark();
        let vitra = VitraTheme::current(cx);
        let group = || {
            div()
                .flex()
                .items_center()
                .rounded_md()
                .p_1()
                .gap_1()
                .bg(cx.theme().foreground.opacity(0.055))
        };
        let chip = |name: &'static str, chosen: bool| {
            Button::new(name)
                .compact()
                .ghost()
                .label(name)
                .selected(chosen)
                .when(chosen, |b| b.bg(cx.theme().primary.opacity(0.17)))
        };
        let colors = group().children([("Light", false), ("Dark", true)].map(|(name, value)| {
            chip(name, value == dark).on_click(cx.listener(move |_, _, _, cx| {
                VitraTheme::current(cx).apply_with(
                    if value {
                        ThemeMode::Dark
                    } else {
                        ThemeMode::Light
                    },
                    Palette::current(cx),
                    cx,
                );
                cx.notify();
            }))
        }));
        let finish = group().children(
            [("Flat", SurfaceStyle::Flat), ("Glass", SurfaceStyle::Glass)].map(|(name, value)| {
                chip(name, value == vitra.surface).on_click(cx.listener(move |_, _, _, cx| {
                    VitraTheme {
                        surface: value,
                        ..VitraTheme::current(cx)
                    }
                    .apply(cx);
                    cx.notify();
                }))
            }),
        );
        let accent = Select::new(
            "palette-accent",
            Palette::current(cx).accent,
            [
                (None, "No accent"),
                (Some((74, 144, 226)), "Blue"),
                (Some((145, 111, 224)), "Purple"),
                (Some((220, 104, 158)), "Pink"),
                (Some((83, 164, 112)), "Green"),
                (Some((224, 136, 69)), "Orange"),
                (Some((120, 132, 150)), "Slate"),
            ]
            .map(|(color, label)| (color, label.to_owned())),
            |accent, _, cx| {
                let palette = Palette {
                    accent,
                    ..Palette::current(cx)
                };
                VitraTheme::current(cx).apply_with(Theme::global(cx).mode, palette, cx);
            },
        );
        let aura = Toggle::new("aura")
            .label("Aura Light")
            .checked(self.aura_on)
            .on_change(bind(cx, |this, value: bool, cx| {
                this.aura_on = value;
                cx.notify();
            }));
        let tabs = line().gap_2().children(
            [
                ("Buttons & selection", Page::Buttons),
                ("Fields & progress", Page::Fields),
                ("Materials", Page::Materials),
            ]
            .map(|(name, page)| {
                chip(name, self.page == page).on_click(cx.listener(move |this, _, _, cx| {
                    if this.page != page {
                        this.page = page;
                        this.scroll.set_offset(Default::default());
                        cx.notify();
                    }
                }))
            }),
        );
        div()
            .flex_none()
            .flex()
            .flex_col()
            .px_6()
            .pt_4()
            .pb_3()
            .gap_4()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                line()
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .items_center()
                            .gap_3()
                            .child(materials::mark())
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Vitra"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Gallery"),
                            ),
                    )
                    .child(colors)
                    .child(finish)
                    .child(accent)
                    .child(aura),
            )
            .child(tabs)
    }
}

fn bind<T: 'static, F>(
    cx: &Context<Gallery>,
    handler: F,
) -> impl Fn(T, &mut Window, &mut App) + 'static + use<T, F>
where
    F: Fn(&mut Gallery, T, &mut Context<Gallery>) + 'static,
{
    let view = cx.entity().downgrade();
    move |value, _, cx| {
        let _ = view.update(cx, |this, cx| handler(this, value, cx));
    }
}

fn line() -> Div {
    div().flex().flex_wrap().items_center().gap_3()
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let animate = self.aura_on && !cx.reduce_motion();
        if animate && window.is_visible() && !self.timer_pending {
            self.timer_pending = true;
            let timer = cx.background_executor().timer(Duration::from_millis(33));
            cx.spawn(async move |this, cx| {
                timer.await;
                let _ = this.update(cx, |this, cx| {
                    this.timer_pending = false;
                    if this.aura_on {
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        let seconds = if animate {
            self.start.elapsed().as_secs_f32()
        } else {
            0.
        };

        let header = self.header(cx);
        let body = match self.page {
            Page::Buttons => self.buttons(cx),
            Page::Fields => self.fields(cx),
            Page::Materials => materials::showcase(cx),
        };
        let theme = cx.theme();
        let platform = if cfg!(windows) {
            "D3D11"
        } else if cfg!(target_os = "macos") {
            "Metal"
        } else {
            "WGPU"
        };
        let viewport = div()
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(
                div()
                    .id("samples")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(body.px_6().pt_3().pb_6()),
            )
            .vertical_scrollbar(&self.scroll)
            .id("scrollbar");
        div()
            .relative()
            .size_full()
            .bg(Palette::current(cx).panel(theme.is_dark(), if self.aura_on { 1. } else { 0. }))
            .text_color(theme.foreground)
            .when(self.aura_on, |d| d.child(self.aura.ambient(seconds)))
            .child(
                div()
                    .relative()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(header)
                    .child(viewport)
                    .child(
                        line()
                            .flex_none()
                            .px_6()
                            .py_3()
                            .border_t_1()
                            .border_color(theme.border)
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child(div().flex_1().truncate().child(self.status.clone()))
                            .child(format!("{}   /   {platform}", std::env::consts::OS)),
                    ),
            )
    }
}
