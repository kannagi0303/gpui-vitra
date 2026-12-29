use super::*;
use gpui::Focusable;
use gpui::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, SharedString};
use gpui_vitra::controls::Button as Action;
#[path = "appearance.rs"]
mod appearance;
#[path = "geometry.rs"]
mod geometry;
#[path = "inspector.rs"]
mod inspector;
#[path = "launcher.rs"]
mod launcher;
#[path = "lifecycle.rs"]
mod lifecycle;
#[path = "toolbars.rs"]
mod toolbars;
use lifecycle::Target;
#[path = "optics.rs"]
mod optics;
use super::motion::Motion;
use optics::{Lens, pane};
const FRAME_RADIUS: f32 = 13.;
const INNER_RADIUS: f32 = FRAME_RADIUS - 1.; // Inside the 1px frame border.
const NAMES: [&str; 7] = [
    "Buttons",
    "Selection",
    "Fields",
    "Materials",
    "Windows",
    "Lens",
    "About",
];
const TIPS: [&str; 7] = [
    "Try a button, then switch between Glass and Flat.",
    "Toggle Aura Light to see the desktop glow change.",
    "Drag the slider to update the progress bar.",
    "Choose a material to change all open windows.",
    "Open another app and drag the title bars to overlap the windows.",
    "Drag over icons or text. Double-click the lens to edit it.",
    "Open the project on GitHub or read the MIT License.",
];
const PRESETS: [&str; 4] = ["Panel", "Crystal", "Frost", "Dusk"];
const FX: [&str; 9] = [
    "Glass Wave",
    "Liquid Morph",
    "Organic Dissolve",
    "Radial Reveal",
    "Light Sweep",
    "Ink Spread",
    "Pixel Dissolve",
    "Aurora",
    "Soft Fade",
];
const PLAY: [&str; 4] = ["Full Screen", "Simultaneous", "Cascade", "Ripple"];
const COLORS: [(&str, u32); 10] = [
    ("Blue", 0x3477eb),
    ("Violet", 0x804edc),
    ("Rose", 0xb83979),
    ("Orange", 0xb04d1b),
    ("Teal", 0x08786d),
    ("Sky", 0x0085b5),
    ("Indigo", 0x5154c4),
    ("Red", 0xc03140),
    ("Green", 0x32814b),
    ("Slate", 0x596b84),
];
#[derive(Default)]
struct Frame {
    pos: Option<(f32, f32)>,
    max: bool,
    size: Option<(f32, f32)>,
    scroll: ScrollHandle,
    closing: Option<usize>,
    opening: opening::Opening,
}
pub(super) struct Desktop {
    frames: [Frame; 7],
    stack: Vec<usize>,
    focus: [gpui::FocusHandle; 7],
    focus_next: bool,
    launcher: launcher::Launcher,
    inspector: Option<inspector::Inspector>,
    hover: [opening::Hover; 7],
    resize: Option<geometry::Resize>,
    pub(super) sound: bool,
    drag: Option<(usize, f32, f32)>,
    size: (f32, f32),
    lab_height: f32,
    measured_lab: std::rc::Rc<std::cell::Cell<f32>>,
    adjusting: Option<(bool, usize, f32, f32)>,
    pub(super) lang: usize,
    accent: u32,
    custom: Option<Entity<InputState>>,
    invalid_color: bool,
    chart: bool,
    optic_sections: [bool; 4],
    lens_serial: usize,
    aura_status: Option<Instant>,
    welcome_exit: Option<Instant>,
    drag_hint: bool,
    preset: usize,
    settings: bool,
    pending: Option<Target>,
    generation: u64,
    last_target: Target,
    swatches: bool,
    hints: bool,
    pub hint_at: Instant,
    welcome: bool,
    lenses: Vec<Lens>,
    chosen: usize,
    pub(super) motion: Motion,
    blur: f32,
    fill: f32,
    sat: f32,
    tint: f32,
}
impl Desktop {
    pub fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        Self {
            frames: Default::default(),
            stack: vec![],
            focus: std::array::from_fn(|i| {
                let handle = cx.focus_handle();
                cx.on_focus_in(&handle, window, move |g, _, cx| {
                    if g.desk.visible(i) && g.desk.front() != Some(i) {
                        g.desk.dismiss();
                        g.desk.bring(i);
                        cx.notify();
                    }
                })
                .detach();
                handle
            }),
            focus_next: false,
            launcher: Default::default(),
            inspector: None,
            hover: Default::default(),
            resize: None,
            sound: true,
            drag: None,
            size: (0., 0.),
            lab_height: 92.,
            measured_lab: Default::default(),
            adjusting: None,
            lang: locale::init(),
            accent: COLORS[0].1,
            custom: None,
            invalid_color: false,
            chart: false,
            optic_sections: [true, false, false, false],
            lens_serial: 0,
            aura_status: None,
            welcome_exit: None,
            drag_hint: false,
            preset: 0,
            settings: false,
            pending: None,
            last_target: Target::Theme,
            generation: 0,
            swatches: false,
            hints: locale::hints(),
            hint_at: Instant::now(),
            welcome: true,
            lenses: vec![],
            chosen: 0,
            motion: Motion::default(),
            blur: 3.,
            fill: 65.,
            sat: 125.,
            tint: 0.,
        }
    }
    fn bring(&mut self, i: usize) {
        self.stack.retain(|&n| n != i);
        self.stack.push(i);
    }
    fn preset(&mut self, i: usize) {
        self.preset = i;
        (self.blur, self.fill, self.sat, self.tint) = [
            (3., 65., 125., 0.),
            (0., 47., 115., 8.),
            (10., 69., 98., 12.),
            (6., 71., 110., 30.),
        ][i];
    }
}
fn choices(
    id: &'static str,
    current: usize,
    names: &[&'static str],
    cx: &Context<Gallery>,
    f: impl Fn(&mut Gallery, usize, &mut Context<Gallery>) + 'static,
) -> Select {
    Select::new(
        id,
        current,
        names
            .iter()
            .enumerate()
            .map(|(i, &s)| (i, tr(s).to_owned())),
        bind(cx, move |g, i, cx| {
            f(g, i, cx);
            cx.notify()
        }),
    )
}
fn tool(
    id: &'static str,
    label: impl Into<SharedString>,
    cx: &Context<Gallery>,
    f: impl Fn(&mut Gallery, &mut Context<Gallery>) + 'static,
) -> Action {
    Action::new(id)
        .compact_surface()
        .label(label)
        .on_click(cx.listener(move |g, _, _, cx| {
            f(g, cx);
            cx.notify()
        }))
}
fn panel(cx: &App) -> Div {
    let dark = cx.theme().is_dark();
    div()
        .relative()
        .border_1()
        .border_color(cx.theme().foreground.opacity(0.14))
        .bg(if dark {
            rgba(0x101929ef)
        } else {
            rgba(0xf7fbffef)
        })
}
fn xy(x: f32, y: f32) -> Div {
    div().absolute().left(px(x)).top(px(y))
}
impl Gallery {
    pub(super) fn keys(cx: &mut Context<Self>) -> gpui::Subscription {
        let view = cx.entity().downgrade();
        cx.intercept_keystrokes(move |ev, w, cx| {
            let k = &ev.keystroke;
            let m = k.modifiers;
            if m.control || m.alt || m.platform {
                return;
            }
            // An open menu owns Escape. A focused slider owns the arrow keys.
            let arrow = matches!(k.key.as_str(), "left" | "right" | "up" | "down");
            if w.context_stack().iter().any(|ctx| {
                ctx.contains("VitraPopup") || (arrow && ctx.contains("VitraSlider"))
            }) {
                return;
            }
            let _ = view.update(cx, |g, cx| {
                if k.key == "f8" {
                    g.desk.inspector = g.desk.inspector.is_none().then(Default::default);
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if k.key == "escape" && g.desk.launcher.order.pending() {
                    g.desk.drop_icon(false, cx);
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if g.desk.swatches
                    && g.desk
                        .custom
                        .as_ref()
                        .is_some_and(|e| e.read(cx).focus_handle(cx).is_focused(w))
                {
                    match k.key.as_str() {
                        "escape" => g.desk.dismiss(),
                        "enter" => g.apply_color(cx),
                        _ => return,
                    }
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if !g.desk.settings
                    && !g.desk.swatches
                    && g.inputs
                        .iter()
                        .any(|e| e.read(cx).focus_handle(cx).is_focused(w))
                {
                    return;
                }
                let visible = g.desk.visible(5);
                match k.key.as_str() {
                    "escape" if g.desk.settings || g.desk.swatches => {
                        g.desk.settings = false;
                        g.desk.swatches = false
                    }
                    "escape" if visible && !g.desk.chart => g.command(5, 0, cx),
                    "escape" => {
                        if let Some(i) = g.desk.front() {
                            g.command(i, 0, cx)
                        }
                    }
                    _ if g.desk.settings || g.desk.swatches => return,
                    _ if visible
                        && !g.desk.chart
                        && g.desk.focus[5].contains_focused(w, cx)
                        && matches!(k.key.as_str(), "t" | "r" | "g") =>
                    {
                        return;
                    }
                    "t" => g.switch(Target::Theme, cx),
                    "g" => g.switch(Target::Surface, cx),
                    "r" => g.replay(cx),
                    "l" => {
                        if visible && !g.desk.chart {
                            g.command(5, 0, cx)
                        } else {
                            g.launch(5, cx)
                        }
                    }
                    key @ ("left" | "right" | "up" | "down") => {
                        let Some(l) = g.desk.lenses.get_mut(g.desk.chosen) else {
                            return;
                        };
                        if l.frozen {
                            return;
                        }
                        let step = if m.shift { 20. } else { 4. };
                        match key {
                            "left" => l.pos.0 -= step,
                            "right" => l.pos.0 += step,
                            "up" => l.pos.1 -= step,
                            _ => l.pos.1 += step,
                        }
                        l.move_to(l.pos, g.desk.size);
                    }
                    _ => return,
                }
                cx.stop_propagation();
                cx.notify()
            });
        })
    }
    fn drag_events(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity().downgrade();
        gpui::canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let mv = view.clone();
                window.on_mouse_event::<MouseMoveEvent>(move |e, phase, _, cx| {
                    if phase.capture() {
                        let _ = mv.update(cx, |g, cx| {
                            if g.desk.motion.lamp.enabled {
                                cx.notify()
                            }
                            if g.desk.launcher.order.pending(){
                                if e.dragging(){ g.desk.move_icon((e.position.x.into(),e.position.y.into()),cx); }
                                else {g.desk.drop_icon(false,cx);}
                                cx.notify();
                                return;
                            }
                            if !e.dragging() {
                                if g.desk.release_pointer() {
                                    cx.notify()
                                }
                                return;
                            }
                            if g.desk.resize.is_some() {
                                geometry::drag(
                                    &mut g.desk,
                                    e.position.x.into(),
                                    e.position.y.into(),
                                );
                                cx.notify();
                                return;
                            }
                            if let Some((lens, i, x, v)) = g.desk.adjusting {
                                if !lens && i<4 {g.ensure_glass(cx);}
                                g.set_adjustment(lens, i, v, f32::from(e.position.x) - x);
                                cx.notify()
                            }
                            if let Some((i, dx, dy)) = g.desk.drag {
                                let pos =
                                    (f32::from(e.position.x) - dx, f32::from(e.position.y) - dy);
                                if i < 7 {
                                    if !g.desk.drag_hint { g.desk.drag_hint=true; g.tip(tr(if VitraTheme::current(cx).glass_enabled(){"Move the window over text or colored bars to see the edges bend the background."}else{"Switch to Glass to see through the window."})); }
                                    g.desk.frames[i].pos = Some(pos)
                                } else if let Some(lens) = g.desk.lenses.get_mut(i - 7) {
                                    lens.move_to(pos,g.desk.size)
                                }
                                cx.notify()
                            }
                        });
                    }
                });
                window.on_mouse_event::<MouseUpEvent>(move |e, phase, _, cx| {
                    if e.button == MouseButton::Left && phase.capture() {
                        let _ = view.update(cx, |g, cx| {
                            if g.desk.launcher.order.pending() {
                                g.desk.drop_icon(true,cx);
                                cx.notify();
                            }
                            if g.desk.release_pointer() {
                                cx.notify()
                            }
                        });
                    }
                });
            },
        )
        .absolute()
        .inset_0()
    }

    fn tip(&mut self, s: impl Into<String>) {
        self.desk.hint_at = Instant::now();
        self.status = s.into();
    }
    pub(super) fn aura(&mut self, cx: &mut Context<Self>) {
        self.desk.dismiss();
        self.aura_on = !self.aura_on;
        self.desk.aura_status = Some(Instant::now());

        cx.notify()
    }
    fn content(&self, i: usize, cx: &mut Context<Self>) -> Div {
        let m = &self.desk.motion;
        match i {
            0 => self.buttons(cx),
            1 => self.selection(cx),
            2 => self.fields(cx),
            3 => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(self.sample_title("Materials", cx))
                .child(self.presets(cx))
                .child(self.material_previews(cx))
                .child(m.controls(materials::showcase(cx), 0.)),
            4 => {
                let tools = line()
                    .child(tool("maximize", tr("Maximize"), cx, |g, cx| {
                        g.command(4, 1, cx)
                    }))
                    .child(tool("minimize", tr("Minimize"), cx, |g, cx| {
                        g.command(4, 0, cx)
                    }))
                    .child(tool("toggleSurface", tr("Glass / Flat"), cx, |g, cx| {
                        g.switch(Target::Surface, cx)
                    }))
                    .child(tool("again", tr("Replay"), cx, Self::replay));
                let apps = line().children([0usize, 1, 2, 3, 5, 6].map(|idx| {
                    Action::new(("launch", idx))
                        .label(tr(NAMES[idx]))
                        .on_click(cx.listener(move |g, _, _, cx| g.launch(idx, cx)))
                }));
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(self.sample_title("Windows", cx))
                    .child(
                        div()
                            .relative()
                            .children(m.part(0.))
                            .text_color(self.desk.sample_soft(cx))
                            .child(tr(TIPS[4])),
                    )
                    .child(m.controls(tools, 6.))
                    .child(m.controls(apps, 6.))
            }
            5 if self.desk.chart => self.optical_chart(cx),
            5 => self.inspector(cx),
            _ => self.about(cx),
        }
    }
    fn presets(&self, cx: &Context<Self>) -> Div {
        self.desk.motion.controls(
            line()
                .gap_1()
                .children(PRESETS.into_iter().enumerate().map(|(i, name)| {
                    Action::new(("preset", i))
                        .compact_surface()
                        .selected(self.desk.preset == i)
                        .label(tr(name))
                        .on_click(cx.listener(move |g, _, _, cx| g.choose_preset(i, cx)))
                })),
            6.,
        )
    }
    fn frame(&self, i: usize, cx: &mut Context<Self>) -> Div {
        let d = &self.desk;
        let f = &d.frames[i];
        let (x, y, width, height) = geometry::rect(i, d);
        let (ax, ay, size, cell, pitch, compact) = geometry::launcher(d.launcher.order.slot(i), d);
        let (ax, ay) = d.motion.icon(i, ax, ay, cx);
        let (_, lift) = d.hover[i].layout(size);
        let active = d.front() == Some(i);
        let fg = cx.theme().foreground;
        let dark = cx.theme().is_dark();
        let glass_on = VitraTheme::current(cx).glass_enabled();
        let style = d.window_style(dark, glass_on);
        let area = self.content(i, cx);
        let bar = div()
            .relative()
            .when(i != 5 || d.chart, |b| {
                b.children(d.motion.part(INNER_RADIUS))
            })
            .id(("title", i))
            .flex_none()
            .flex()
            .h(px(37.))
            .items_center()
            .pl_3()
            .gap_2()
            .rounded_tl(px(INNER_RADIUS))
            .rounded_tr(px(INNER_RADIUS))
            .bg(style.title)
            .border_b_1()
            .border_color(fg.opacity(0.16))
            .cursor_move()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |g, e: &MouseDownEvent, _, cx| {
                    if !g.desk.visible(i) {
                        return;
                    }
                    g.desk.frames[i].opening.finish();
                    if !g.desk.frames[i].max {
                        g.desk.drag =
                            Some((i, f32::from(e.position.x) - x, f32::from(e.position.y) - y));
                    }
                    g.desk.bring(i);
                    cx.notify()
                }),
            )
            .on_click(cx.listener(move |g, e: &gpui::ClickEvent, _, cx| {
                if e.click_count() == 2 {
                    g.command(i, 1, cx);
                    cx.notify()
                }
            }))
            .child(d.motion.title_rim(INNER_RADIUS, cx))
            .child(
                opening::tile(i, 20., glass_on)
                    .relative()
                    .when(i != 5 || d.chart, |b| b.children(d.motion.part(6.)))
                    .child(d.motion.rim(6., 1.14, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .font_weight(FontWeight::SEMIBOLD)
                    .when(!active, |b| b.text_color(style.soft))
                    .relative()
                    .when(i != 5 || d.chart, |b| b.children(d.motion.part(0.)))
                    .child(tr(NAMES[i])),
            )
            .children(
                ["minus", "square", "close"]
                    .into_iter()
                    .enumerate()
                    .map(|(j, s)| {
                        div()
                            .relative()
                            .when(i != 5 || d.chart, |b| b.children(d.motion.part(0.)))
                            .id(("cmd", i * 3 + j))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(40.))
                            .h_full()
                            .when(j == 2, |b| b.rounded_tr(px(INNER_RADIUS)))
                            .hover(move |b| {
                                b.bg(if j == 2 {
                                    rgba(0xe63849cf)
                                } else {
                                    rgba(0x88888844)
                                })
                            })
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(cx.listener(move |g, _, _, cx| {
                                cx.stop_propagation();
                                g.command(i, j, cx);
                                cx.notify()
                            }))
                            .child(motion::icon(s, 15., fg))
                    }),
            );

        let shell = div()
            .id(("frame", i))
            .track_focus(&d.focus[i])
            .occlude()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(FRAME_RADIUS))
            .border_1()
            .border_color(style.border)
            .text_color(style.ink)
            .shadow(style.shadow)
            .capture_any_mouse_down(cx.listener(move |g, _, w, cx| {
                if !g.desk.visible(i) {
                    return;
                }
                g.desk.dismiss();
                g.desk.bring(i);
                if !g.desk.focus[i].contains_focused(w, cx) {
                    w.focus(&g.desk.focus[i], cx);
                }
                cx.notify();
            }))
            .when(glass_on, |b| {
                b.child(pane(FRAME_RADIUS, 1., 0.55, d.blur, 6., d.sat, 225., 70.))
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(INNER_RADIUS))
                    .bg(style.fill),
            )
            .child(bar)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    // GPUI clips scrolling children to a rectangle. Keep the viewport
                    // and scrollbar above both lower arcs, reusing the content padding.
                    .mb(px(INNER_RADIUS))
                    .child(
                        div()
                            .id(("samples", i))
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&f.scroll)
                            .child(area.p_4().pb(px(4.))),
                    )
                    .vertical_scrollbar(&f.scroll)
                    .id(("scrollbar", i)),
            );
        let win = xy(x, y)
            .w(px(width))
            .h(px(height))
            .when(i != 5 || d.chart, |b| {
                b.children(d.motion.layer(FRAME_RADIUS))
            })
            .child(shell)
            .child(d.motion.rim(FRAME_RADIUS, 1., cx))
            .child(geometry::handles(i, d, cx))
            .when(f.closing.is_some(), |b| {
                b.child(div().absolute().inset_0().occlude())
            });
        let center_y = ay + (pitch - if compact { 0. } else { 21. }) * 0.5 + lift;
        d.motion.animate(
            win,
            &f.opening,
            [ax + cell * 0.5, center_y],
            [x, y, width, height],
        )
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.localize_inputs(window, cx);
        if self.desk.swatches && self.desk.custom.is_none() {
            let code = format!("#{:06X}", self.desk.accent);
            self.desk.custom = Some(cx.new(|cx| InputState::new(window, cx).default_value(code)));
            self.desk.invalid_color = false;
        } else if !self.desk.swatches {
            self.desk.custom = None;
        }
        let v = window.viewport_size();
        let (w, h) = (f32::from(v.width), f32::from(v.height));
        let (pw, ph) = self.desk.size;
        let toolbar = self.desk.measured_lab.get();
        if pw > 0. && ((pw, ph) != (w, h) || (toolbar > 0. && toolbar != self.desk.lab_height)) {
            self.desk.dismiss();
            self.desk.release_pointer();
            let from = self.desk.icon_positions(cx);
            self.desk.launcher.order.finish(false);
            self.desk.motion.resize(from);
        }
        self.desk.size = (w, h);
        if toolbar > 0. {
            self.desk.lab_height = toolbar;
        }
        self.settle(window, cx);
        let capture = self.desk.pending.take();
        if let Some(what) = capture {
            let view = cx.entity().downgrade();
            let generation = self.desk.generation;
            window.on_next_frame(move |_, cx| {
                let _ = view.update(cx, |g, cx| {
                    if g.desk.generation == generation {
                        g.apply_switch(what, cx)
                    }
                });
            });
        }
        let animating =
            self.desk
                .motion
                .begin(window, self.aura_on, cx.reduce_motion(), capture.is_some());
        let positions = self.desk.icon_positions(cx);
        let d = &self.desk;
        let moving = animating
            || (!cx.reduce_motion() && d.launcher.moving())
            || d.frames.iter().any(|f| f.opening.running())
            || d.hover.iter().any(|h| h.running())
            || (!cx.reduce_motion()
                && (d.hint_at.elapsed().as_secs_f32() < 4.8
                    || d.welcome_exit
                        .is_some_and(|t| t.elapsed().as_secs_f32() < 0.4)));
        if moving {
            window.request_animation_frame()
        } else if !self.timer_pending {
            self.timer_pending = true;
            let timer = cx.background_executor().timer(Duration::from_millis(500));
            cx.spawn(async move |this, cx| {
                timer.await;
                let _ = this.update(cx, |g, cx| {
                    g.timer_pending = false;
                    cx.notify()
                });
            })
            .detach();
        }
        let dark = cx.theme().is_dark();
        let fg = cx.theme().foreground;
        let glass_on = VitraTheme::current(cx).glass_enabled();
        let mut scene = div()
            .id("desktop")
            .relative()
            .size_full()
            .overflow_hidden()
            .text_sm()
            .text_color(fg)
            .bg(rgb(if dark { 0x071021 } else { 0xe2edff }))
            .child(self.drag_events(cx))
            .child(d.motion.wallpaper(dark));
        let compact = w < 490.;
        let mut floating = None;
        for (i, name) in NAMES.iter().enumerate() {
            let (slot_x, slot_y, size, width, pitch, small) =
                geometry::launcher(d.launcher.order.slot(i), d);
            let held = d.launcher.order.dragging().is_some_and(|(id, _)| id == i);
            let open = d.frames[i].pos.is_some();
            let (x, y) = positions[i];
            let (scaled, lift) = d.hover[i].layout(size);
            let offset = (size - scaled) * 0.5;
            let icon = div().relative().size(px(size)).flex_none().child(
                opening::animated_tile(i, scaled, glass_on, d.launcher.pose(i, cx))
                    .absolute()
                    .left(px(offset))
                    .top(px(offset + lift))
                    .child(d.motion.rim(scaled * 0.29, 1.14, cx)),
            );
            let cell = xy(x, y)
                .id(("app", i))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .w(px(width))
                .h(px(pitch))
                .gap(px(6.))
                .rounded_lg()
                .when(d.front() == Some(i), |b| b.bg(fg.opacity(0.08)))
                .hover(|b| b.bg(rgba(0x88888833)))
                .cursor_pointer()
                .children(d.motion.part(9.))
                .when(open, |b| {
                    b.child(
                        xy(4., pitch * 0.5 - if small { 2. } else { 13. })
                            .rounded_full()
                            .size(px(5.))
                            .bg(fg),
                    )
                })
                .on_hover(cx.listener(move |g, over: &bool, _, cx| {
                    if *over && !g.desk.launcher.order.pending() {
                        g.desk.launcher.pulse(i);
                    }
                    g.desk.hover[i].set(*over, cx.reduce_motion());
                    cx.notify();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |g, e: &MouseDownEvent, _, _| {
                        g.desk.launcher.suppress_click = false;
                        g.desk.launcher.order.press(
                            i,
                            (e.position.x.into(), e.position.y.into()),
                            (x, y),
                        );
                    }),
                )
                .on_click(cx.listener(move |g, e: &gpui::ClickEvent, _, cx| {
                    if !g.desk.launcher.suppress_click || matches!(e, gpui::ClickEvent::Keyboard(_))
                    {
                        g.toggle_app(i, cx)
                    }
                }))
                .child(icon)
                .when(!small, |b| {
                    b.child(
                        div()
                            .text_xs()
                            .h(px(15.))
                            .line_height(px(15.))
                            .child(tr(name)),
                    )
                });
            if held {
                floating = Some(cell);
                scene = scene.child(
                    xy(slot_x, slot_y)
                        .w(px(width))
                        .h(px(pitch))
                        .rounded_lg()
                        .bg(fg.opacity(0.1))
                        .border_1()
                        .border_color(fg.opacity(0.25)),
                );
            } else {
                scene = scene.child(cell);
            }
        }
        let fade = if d.welcome {
            1.
        } else if cx.reduce_motion() {
            0.
        } else {
            d.welcome_exit
                .map_or(0., |t| (1. - t.elapsed().as_secs_f32() / 0.36).max(0.))
        };
        if fade > 0. {
            let (last, _, _, column, ..) = geometry::launcher(6, d);
            let left = (last + column).min(w * 0.5);
            let title = (w * 0.05).clamp(30., 48.);
            scene = scene.child(
                xy(left, 60.)
                    .opacity(fade)
                    .justify_center()
                    .h(px((h - d.lab_height - 102.).max(1.)))
                    .w(px((w - left - 12.).max(1.)))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .items_center()
                    .child(
                        line().child(materials::mark()).child(
                            div()
                                .text_size(px(title))
                                .font_weight(FontWeight::BOLD)
                                .child("Vitra"),
                        ),
                    )
                    .child(tr("Glass, light and motion for GPUI."))
                    .child(div().text_xs().child(tr("Open an app to start exploring."))),
            );
        }
        for &i in &d.stack {
            if i != 5 || d.chart {
                scene = scene.child(self.frame(i, cx))
            }
        }

        scene = scene.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .items_center()
                .child(self.header(cx).occlude().child(d.motion.rim(0., -1., cx)))
                .child(self.lab(cx).occlude().child(d.motion.rim(15., -1., cx)))
                .child(
                    d.motion.controls(
                        div()
                            .absolute()
                            .bottom(px(8.))
                            .w_full()
                            .px_4()
                            .flex()
                            .justify_between()
                            .opacity(0.82)
                            .text_xs()
                            .child(format!("© 2026 Kannagi · {}", tr("MIT License")))
                            .when(!compact, |b| {
                                b.child(format!("Vitra · {}", tr("Motion study")))
                            }),
                        0.,
                    ),
                )
                .when(capture.is_some(), |b| b.child(d.motion.capture(2)))
                .children(d.motion.compose())
                .when(
                    d.hints && !self.status.is_empty() && d.hint_at.elapsed().as_secs_f32() < 4.75,
                    |b| {
                        let t = d.hint_at.elapsed().as_secs_f32();
                        b.child(
                            panel(cx)
                                .absolute()
                                .bottom(px(d.lab_height + 36.))
                                .max_w(px(w * 0.88))
                                .px_3()
                                .py_2()
                                .rounded_lg()
                                .opacity(if cx.reduce_motion() {
                                    1.
                                } else {
                                    (t * 5.).min((4.75 - t) / 0.55).clamp(0., 1.)
                                })
                                .child(self.status.clone()),
                        )
                    },
                ),
        );
        scene = self.desktop_lenses(scene, cx);
        if d.stack.contains(&5) && !d.chart {
            scene = scene.child(self.frame(5, cx))
        }
        if d.aura_status
            .is_some_and(|t| t.elapsed().as_secs_f32() < 1.15)
        {
            scene = scene.child(
                panel(cx)
                    .absolute()
                    .top(px(66.))
                    .right(px(20.))
                    .rounded(px(12.))
                    .px_4()
                    .py_2()
                    .child(tr(if self.aura_on {
                        "Aura Light on"
                    } else {
                        "Aura Light off"
                    }))
                    .child(d.motion.rim(12., -1., cx)),
            )
        }
        if d.swatches || d.settings {
            scene = scene.child(
                div()
                    .absolute()
                    .inset_0()
                    .top(px(55.))
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|g, _, _, cx| {
                            g.desk.dismiss();
                            cx.notify()
                        }),
                    ),
            );
        }
        if d.swatches {
            scene = scene.child(self.palette_panel(cx))
        }
        if d.settings {
            scene = scene.child(
                d.launcher
                    .panel(
                        panel(cx),
                        w - 10. - (w - 20.).clamp(1., 390.) * 0.5,
                        59.,
                        10.,
                        cx,
                    )
                    .rounded_xl()
                    .shadow_lg()
                    .p_3()
                    .w(px((w - 20.).clamp(1., 390.)))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .max_h(px((h - 65.).max(1.)))
                    .id("finish")
                    .overflow_y_scroll()
                    .occlude()
                    .child(tr("Window material"))
                    .child(self.presets(cx))
                    .child(self.adjustments(false, cx))
                    .child(d.motion.rim(12., -1., cx))
                    .child(
                        line()
                            .child(
                                Toggle::new("hints")
                                    .label(tr("Show desktop hints"))
                                    .checked(d.hints)
                                    .on_change(bind(cx, |g, v, cx| {
                                        g.desk.hints = v;
                                        locale::save_hints(v);
                                        if v {
                                            g.tip(tr("Desktop hints are on."))
                                        } else {
                                            g.status.clear()
                                        }
                                        cx.notify()
                                    })),
                            )
                            .child(tool("reset", tr("Reset"), cx, |g, cx| {
                                g.choose_preset(0, cx)
                            })),
                    ),
            )
        }
        if self.desk.inspector.is_some() {
            let held = self.desk.launcher.order.dragging().map(|(id, _)| id);
            let windows = std::array::from_fn(|i| {
                (self.desk.stack.contains(&i) && (i != 5 || self.desk.chart))
                    .then(|| self.desk.frames[i].opening.center.get())
                    .flatten()
            });
            let manual =
                self.desk.drag.is_some() || self.desk.resize.is_some() || cx.reduce_motion();
            if let Some(monitor) = &mut self.desk.inspector {
                monitor.frame(positions, windows, held, manual);
            }
        }
        scene
            .children(floating)
            .children(self.desk.inspector.as_ref().map(|m| m.panel(cx)))
    }
}
