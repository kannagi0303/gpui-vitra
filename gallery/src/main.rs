// GPUI derives emit absolute ::gpui paths. This is a local alias, not another dependency.
extern crate gpui_vitra as gpui;
use gpui::{Bounds, WindowBounds, WindowOptions, size};
use gpui_vitra::component::{Theme, ThemeMode};
use gpui_vitra::prelude::*;
use std::time::{Duration, Instant};

fn main() -> Result<(), String> {
    Vitra::run(|cx| {
        Theme::change(ThemeMode::Dark, None, cx);
        let bounds = Bounds::centered(None, size(px(780.), px(480.)), cx);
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
                window.set_window_title("GPUI Vitra");
                let view = cx.new(|_| Gallery::default());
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

struct Gallery {
    aura: AuraLight,
    start: Instant,
    glass_on: bool,
    aura_on: bool,
    timer_pending: bool,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            aura: AuraLight::default(),
            start: Instant::now(),
            glass_on: true,
            aura_on: true,
            timer_pending: false,
        }
    }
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
        let glass_toggle = Button::new("glass")
            .label(if self.glass_on {
                "Glass  On"
            } else {
                "Glass  Off"
            })
            .when(self.glass_on, |button| button.primary())
            .on_click(cx.listener(|this, _, _, cx| {
                this.glass_on = !this.glass_on;
                cx.notify();
            }));
        let aura_toggle = Button::new("aura")
            .label(if self.aura_on {
                "Aura  On"
            } else {
                "Aura  Off"
            })
            .when(self.aura_on, |button| button.primary())
            .on_click(cx.listener(|this, _, _, cx| {
                this.aura_on = !this.aura_on;
                cx.notify();
            }));
        let chart = Chart;
        let lens = div()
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
                    .when(self.glass_on, |pane| pane.child(glass(Glass::Player, 26.))),
            );
        div()
            .relative()
            .size_full()
            .bg(rgb(0x10131c))
            .text_color(rgb(0xf7f8fc))
            .when(self.aura_on, |view| view.child(self.aura.ambient(seconds)))
            .child(
                div()
                    .relative()
                    .size_full()
                    .p_8()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(div().flex_1().text_2xl().child("GPUI Vitra"))
                            .child(glass_toggle)
                            .child(aura_toggle),
                    )
                    .child(div().relative().flex_1().min_h_0().child(chart).child(lens))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .text_sm()
                            .text_color(rgb(0xc0c9dc))
                            .child("Glass refraction  /  Aura Light")
                            .child("Windows   ·   Direct3D 11"),
                    ),
            )
    }
}

#[derive(IntoElement)]
struct Chart;
impl gpui::RenderOnce for Chart {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        // Ordinary GPUI elements behind the lens expose real scene refraction.
        div()
            .flex()
            .items_center()
            .justify_between()
            .size_full()
            .children((0..43).map(|i| {
                let color = [0x6de5db, 0x8cbdff, 0xb4a2ff, 0xfba1ca, 0xffc08c][i / 9];
                div()
                    .w(px(4.))
                    .h(gpui::relative(0.82 + 0.16 * (i as f32 * 0.43).sin()))
                    .rounded_full()
                    .bg(rgb(color))
            }))
    }
}
