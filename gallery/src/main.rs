// GPUI derives emit absolute ::gpui paths. This is a local alias, not another dependency.
extern crate gpui_vitra as gpui;
mod desktop;
mod locale;
mod materials;
mod motion;
mod opening;
mod sound;
mod spec {
    include!(concat!(env!("OUT_DIR"), "/vitra.rs"));
}
mod samples;
use desktop::Desktop;
use locale::tr;

#[cfg(not(target_arch = "wasm32"))]
use gpui::{Bounds, WindowBounds, size};
use gpui::{Div, Entity, FontWeight, ScrollHandle, WindowOptions};
use gpui_vitra::component::{
    ActiveTheme, Selectable,
    input::InputState,
    scroll::ScrollableElement,
    slider::{SliderEvent, SliderState},
};
use gpui_vitra::component::{Theme, ThemeMode};
use gpui_vitra::controls::{Select, Toggle};
use gpui_vitra::prelude::*;
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(not(target_arch = "wasm32"))]
use gpui_vitra::Vitra as DesktopVitra;
#[cfg(target_arch = "wasm32")]
use web::run;
#[cfg(not(target_arch = "wasm32"))]
fn run(start: impl FnOnce(&mut App) + 'static) -> Result<(), String> {
    DesktopVitra::run(start)
}

fn main() -> Result<(), String> {
    run(|cx| {
        VitraTheme::current(cx).apply_with(ThemeMode::Dark, Palette::current(cx), cx);
        #[cfg(not(target_arch = "wasm32"))]
        let bounds = Bounds::centered(None, size(px(1180.), px(800.)), cx);
        #[cfg(not(target_arch = "wasm32"))]
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let open = cx.open_window(
            WindowOptions {
                #[cfg(not(target_arch = "wasm32"))]
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("Vitra");
                let view = cx.new(|cx| Gallery::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            },
        );
        cx.spawn(async move |cx| {
            #[cfg(target_arch = "wasm32")]
            let _ = &cx;
            if let Err(err) = open.await {
                eprintln!("Could not open Gallery: {err}");
                #[cfg(target_arch = "wasm32")]
                web::failed(&err.to_string());
                #[cfg(not(target_arch = "wasm32"))]
                cx.update(|cx| cx.quit());
            } else {
                #[cfg(target_arch = "wasm32")]
                web::ready();
                #[cfg(not(target_arch = "wasm32"))]
                cx.update(|cx| cx.activate(true));
            }
        })
        .detach();
    })
}

const INPUTS: [&str; 4] = ["Editable text", "Read only", "Disabled", "Vitra"];
struct Gallery {
    desk: Desktop,
    _keys: gpui::Subscription,
    aura_on: bool,
    timer_pending: bool,
    demo: samples::Demo,
    pinned: bool,
    active: bool,
    busy: bool,
    inputs: [Entity<InputState>; 4],
    input_defaults: [&'static str; 4],
    intensity: Entity<SliderState>,
    opacity: Entity<SliderState>,
    intensity_focus: gpui::FocusHandle,
    opacity_focus: gpui::FocusHandle,
    _events: [gpui::Subscription; 2],
    status: String,
    clicks: usize,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let [intensity, opacity] = [64., 72.].map(|value| {
            cx.new(|_| {
                SliderState::new()
                    .min(0.)
                    .max(100.)
                    .step(1.)
                    .default_value(value)
            })
        });
        let events = [&intensity, &opacity]
            .map(|slider| cx.subscribe(slider, |_, _, _: &SliderEvent, cx| cx.notify()));
        let desk = Desktop::new(window, cx);
        let input_defaults = INPUTS.map(tr);
        let inputs = input_defaults
            .map(|value| cx.new(|cx| InputState::new(window, cx).default_value(value.to_owned())));
        Self {
            desk,
            _keys: Self::keys(cx),
            aura_on: true,
            timer_pending: false,
            demo: Default::default(),
            pinned: true,
            active: true,
            busy: true,
            inputs,
            input_defaults,
            intensity,
            opacity,
            intensity_focus: cx.focus_handle(),
            opacity_focus: cx.focus_handle(),
            _events: events,
            status: String::new(),
            clicks: 0,
        }
    }

    fn localize_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (i, name) in INPUTS.iter().enumerate() {
            let next = tr(name);
            let old = self.input_defaults[i];
            if old == next {
                continue;
            }
            self.input_defaults[i] = next;
            let input = self.inputs[i].clone();
            if &*input.read(cx).value() != old {
                continue;
            }
            input.update(cx, |state, cx| state.set_value(next, window, cx));
        }
    }
    fn report(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.desk.hint_at = Instant::now();
        self.clicks += 1;
        self.status = format!("{}   ·   {}", self.clicks, message.into());
        cx.notify();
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
