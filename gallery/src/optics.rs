use super::*;
pub(super) fn pane(
    radius: f32,
    zoom: f32,
    bend: f32,
    blur: f32,
    bezel: f32,
    sat: f32,
    angle: f32,
    highlight: f32,
) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let mouse = window.mouse_position() - bounds.origin;
            let coord = |v: gpui::Pixels, size: gpui::Pixels| {
                ((f32::from(v) + 32.) / (f32::from(size) + 64.)).clamp(0., 1.)
            };
            let (fill, mut border) = Glass::Player.packet(
                [
                    coord(mouse.x, bounds.size.width),
                    coord(mouse.y, bounds.size.height),
                ],
                window.scale_factor(),
                radius,
                !cx.theme().is_dark(),
            );
            let bits = (((zoom - 1.) / 0.03).round() as u32).min(31)
                | (((bend * 31.).round() as u32).min(31) << 5)
                | ((blur as u32).min(63) << 10)
                | (((((bezel - 2.) / 7.).round() as u32).min(15)) << 16);
            border.s = (12. + bits as f32 / 1048576.) / 16.;
            // Keep radius integral; use its 16 fractional bits for light and color.
            let optics = ((sat / 2.).round() as u32).min(127)
                | ((((angle / 11.25).round() as u32) & 31) << 7)
                | (((highlight / 10.).round() as u32).min(15) << 12);
            border.l = (radius.floor().min(255.) + optics as f32 / 65536.) / 256.;
            let mut q = gpui::fill(bounds, fill);
            q.border_color = border;
            window.paint_quad(q);
        },
    )
    .absolute()
    .inset_0()
}
pub(super) struct Lens {
    pub pos: (f32, f32),
    id: usize,
    values: [f32; 16],
    shape: usize,
    normal_zoom: Option<f32>,
    selected_at: Instant,
    pub(super) frozen: bool,
}
impl Lens {
    pub fn new(w: f32, h: f32, id: usize) -> Self {
        let offset = ((id.saturating_sub(1) % 5) * 30) as f32;
        let mut lens = Self {
            id,
            pos: (0., 0.),
            values: [
                72.,
                118.,
                48.,
                18.,
                65.,
                4.,
                100.,
                225.,
                0.,
                0.,
                394f32.min(w * 0.58),
                270.,
                5.,
                120.,
                13.,
                95.,
            ],
            shape: 0,
            normal_zoom: None,
            frozen: false,
            selected_at: Instant::now(),
        };
        lens.move_to(
            (
                (w * 0.36).min(w - 660.).max(10.) + offset,
                h * 0.34 + offset,
            ),
            (w, h),
        );
        lens
    }
    pub(super) fn move_to(&mut self, pos: (f32, f32), (sw, sh): (f32, f32)) {
        let w = self.values[10]
            .min(sw)
            .min(if self.shape == 1 { sh } else { sw });
        let h = if self.shape == 1 {
            w
        } else {
            self.values[11].min(sh)
        };
        self.pos = (
            pos.0.clamp(0., (sw - w).max(0.)),
            pos.1.clamp(0., (sh - h).max(0.)),
        );
    }
    fn reset(&mut self, size: (f32, f32)) {
        let (pos, locked) = (self.pos, self.frozen);
        *self = Self::new(size.0, size.1, self.id);
        self.frozen = locked;
        self.move_to(pos, size);
    }
}
const SECTIONS: [(&str, [usize; 4]); 4] = [
    ("Optics", [0, 1, 2, 3]),
    ("Geometry", [10, 11, 4, 5]),
    ("Material", [8, 9, 12, 13]),
    ("Lighting", [6, 7, 14, 15]),
];
const KEYS: [(&str, f32, f32, f32); 16] = [
    ("Refraction", 0., 100., 1.),
    ("Zoom", 100., 180., 1.),
    ("Edge width", 2., 110., 1.),
    ("Thickness", 0., 60., 1.),
    ("Corner radius", 0., 135., 1.),
    ("Rim stroke", 0., 12., 1.),
    ("Highlight", 0., 160., 1.),
    ("Light angle", 0., 360., 1.),
    ("Frost", 0., 16., 1.),
    ("Accent tint", 0., 80., 1.),
    ("Width", 150., 740., 1.),
    ("Height", 96., 444., 1.),
    ("Opacity", 0., 95., 1.),
    ("Saturation", 0., 250., 1.),
    ("Edge shadow", 0., 50., 1.),
    ("Light intensity", 0., 160., 1.),
];
const SETTINGS: [(&str, f32, f32, f32); 12] = [
    ("Backdrop blur", 0., 60., 1.),
    ("Fill opacity", 0., 100., 1.),
    ("Saturation", 0., 240., 1.),
    ("Tint strength", 0., 80., 1.),
    ("Radius", 28., 245., 1.),
    ("Intensity", 0., 180., 1.),
    ("Falloff", 10., 100., 1.),
    ("Smoothing", 0., 100., 1.),
    ("Response", 0., 450., 1.),
    ("Red", 0., 255., 1.),
    ("Green", 0., 255., 1.),
    ("Blue", 0., 255., 1.),
];
impl Gallery {
    pub(super) fn lens(&self, i: usize, l: &Lens, cx: &Context<Self>) -> impl IntoElement + use<> {
        let p = l.values;
        let (sw, sh) = self.desk.size;
        let w = p[10].min(sw).min(if l.shape == 1 { sh } else { sw });
        let h = if l.shape == 1 { w } else { p[11] }.min(sh);
        let radius = if l.shape == 0 {
            p[4].min(w.min(h) / 2.)
        } else {
            w.min(h) / 2.
        };
        let x = l.pos.0.clamp(0., (sw - w).max(0.));
        let y = l.pos.1.clamp(0., (sh - h).max(0.));
        let color = gpui::Hsla::from(rgb(self.desk.accent_rgb()));
        let frame = xy(x, y)
            .w(px(w))
            .h(px(h))
            .rounded(px(radius))
            .when(p[14] > 0., |v| {
                v.shadow(vec![gpui::BoxShadow {
                    color: gpui::black().opacity(p[14] / 120.),
                    offset: gpui::point(px(0.), px(6.)),
                    blur_radius: px(p[14]),
                    spread_radius: px(0.),
                    inset: false,
                }])
            })
            .child(pane(
                radius,
                p[1] / 100.,
                p[0] / 100. * (p[3] / 60.).sqrt(),
                p[8],
                p[2],
                p[13],
                p[7],
                p[6],
            ))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(radius))
                    .bg(color.opacity(p[9] / 100.))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(px(radius))
                            .bg(cx.theme().background.opacity(p[12] / 100.)),
                    )
                    .border(px(p[5] * 0.5))
                    .border_color(gpui::white().opacity(p[6] / 400.)),
            );
        let frame = frame
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(radius))
                    .bg(gpui::linear_gradient(
                        p[7],
                        gpui::linear_color_stop(gpui::white().opacity(p[15] * 0.0015), 0.),
                        gpui::linear_color_stop(gpui::white().opacity(0.), 0.38),
                    )),
            )
            .child(self.desk.motion.optical_rim(radius, 1., cx));
        if l.frozen {
            return frame.into_any_element();
        }
        frame
            .id(("lens", l.id))
            .occlude()
            .cursor_move()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |g, e: &MouseDownEvent, _, cx| {
                    g.desk.dismiss();
                    g.desk.release_pointer();
                    g.desk.chosen = i;
                    g.desk.lenses[i].selected_at = Instant::now();
                    g.desk.drag = Some((
                        7 + i,
                        f32::from(e.position.x) - x,
                        f32::from(e.position.y) - y,
                    ));
                    cx.notify()
                }),
            )
            .on_click(cx.listener(move |g, e: &gpui::ClickEvent, _, cx| {
                if e.click_count() == 2 {
                    g.launch(5, cx)
                }
            }))
            .into_any_element()
    }
    pub(super) fn set_adjustment(&mut self, lens: bool, i: usize, value: f32, dx: f32) {
        let (_, min, max, step) = if lens { KEYS[i] } else { SETTINGS[i] };
        let v = (value + (dx * (max - min) / (92. * step)).round() * step).clamp(min, max);
        let d = &mut self.desk;
        if lens {
            if let Some(l) = d.lenses.get_mut(d.chosen) {
                l.values[i] = v;
                if i == 1 {
                    l.normal_zoom = None;
                }
                l.move_to(l.pos, d.size);
            }
        } else {
            match i {
                0 => d.blur = v,
                1 => d.fill = v,
                2 => d.sat = v,
                3 => d.tint = v,
                _ => d.motion.lamp.knobs[i - 4] = v,
            }
        }
    }
    fn adjustment(&self, lens: bool, i: usize, cx: &Context<Self>) -> Div {
        let d = &self.desk;
        let (name, min, max, step) = if lens { KEYS[i] } else { SETTINGS[i] };
        let unit = if lens {
            [
                "%", "×", "px", "px", "px", "px", "%", "°", "px", "%", "px", "px", "%", "%", "px",
                "%",
            ][i]
        } else {
            ["px", "%", "%", "%", "px", "%", "%", "%", "ms", "", "", ""][i]
        };
        let value = if !lens && i >= 4 {
            d.motion.lamp.knobs[i - 4]
        } else if lens {
            d.lenses[d.chosen].values[i]
        } else {
            [d.blur, d.fill, d.sat, d.tint][i]
        };
        let display = if unit == "×" {
            format!("{:.2}×", value / 100.)
        } else {
            format!("{value:.0}{unit}")
        };
        if lens
            && ((i == 11 && d.lenses[d.chosen].shape == 1)
                || (i == 4 && d.lenses[d.chosen].shape != 0))
        {
            return line()
                .justify_between()
                .opacity(0.45)
                .child(tr(name))
                .child("—");
        }
        let origin = std::rc::Rc::new(std::cell::Cell::new(0.));
        let measurement = origin.clone();
        let adjust = |delta: f32| {
            Action::new((
                if lens { "opt" } else { "pane" },
                i * 2 + usize::from(delta > 0.),
            ))
            .compact_surface()
            .label(if delta > 0. { "+" } else { "-" })
            .on_click(cx.listener(move |g, _, _, cx| {
                if !lens && i < 4 {
                    g.ensure_glass(cx);
                }
                g.set_adjustment(lens, i, value + delta, 0.);
                cx.notify()
            }))
        };
        line()
            .gap_1()
            .child(div().flex_1().child(tr(name)))
            .child(
                div()
                    .id((if lens { "lens-rail" } else { "material-rail" }, i))
                    .cursor_pointer()
                    .w(px(92.))
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .relative()
                    .child(
                        gpui::canvas(
                            move |b, _, _| measurement.set(f32::from(b.origin.x)),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |g, e: &MouseDownEvent, _, cx| {
                            if !lens && i < 4 {
                                g.ensure_glass(cx);
                            }
                            let x = origin.get();
                            g.set_adjustment(lens, i, min, f32::from(e.position.x) - x);
                            g.desk.adjusting = Some((lens, i, x, min));
                            cx.notify()
                        }),
                    )
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(5.))
                            .rounded_full()
                            .bg(cx.theme().foreground.opacity(0.15))
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .bg(cx.theme().primary)
                                    .w(gpui::relative((value - min) / (max - min))),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .top(px(-3.))
                                    .left(gpui::relative((value - min) / (max - min)))
                                    .ml(px(-5.))
                                    .size(px(11.))
                                    .rounded_full()
                                    .bg(cx.theme().primary),
                            ),
                    ),
            )
            .child(adjust(-step))
            .child(div().w(px(53.)).text_xs().text_center().child(display))
            .child(adjust(step))
    }

    pub(super) fn adjustments(&self, lens: bool, cx: &Context<Self>) -> Div {
        let d = &self.desk;
        let mut body = div().flex().flex_col().gap_1();
        if !lens {
            body = body.children((0..4).map(|i| self.adjustment(false, i, cx)));
        } else {
            for (j, (name, indices)) in SECTIONS.into_iter().enumerate() {
                let expanded = d.optic_sections[j];
                body = body.child(
                    line()
                        .justify_between()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .py_1()
                        .id(("optics-section", j))
                        .cursor_pointer()
                        .on_click(cx.listener(move |g, _, _, cx| {
                            g.desk.optic_sections[j] = !expanded;
                            cx.notify()
                        }))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(tr(name)))
                        .child(if expanded { "−" } else { "+" }),
                );
                if expanded {
                    body = body.children(indices.map(|i| self.adjustment(true, i, cx)));
                }
            }
        }
        let light = &d.motion.lamp;
        let [r, g, b] = [light.knobs[5], light.knobs[6], light.knobs[7]].map(|v| v as u32);
        body.child(
            div()
                .pt_2()
                .font_weight(FontWeight::SEMIBOLD)
                .child(format!("{} · {}", tr("Proximity light"), tr("All glass"))),
        )
        .child(
            line()
                .gap_1()
                .child(
                    tool(
                        "power",
                        tr(if light.enabled {
                            "Light on"
                        } else {
                            "Light off"
                        }),
                        cx,
                        |g, _| g.desk.motion.lamp.enabled = !g.desk.motion.lamp.enabled,
                    )
                    .selected(light.enabled),
                )
                .child(
                    div()
                        .rounded_full()
                        .size(px(18.))
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(rgb((r << 16) | (g << 8) | b)),
                )
                .child(tool("resetLight", tr("Reset light"), cx, |g, _| {
                    g.desk.motion.lamp = Default::default()
                })),
        )
        .children((4..SETTINGS.len()).map(|i| self.adjustment(false, i, cx)))
    }
    pub(super) fn desktop_lenses(
        &self,
        mut scene: gpui::Stateful<Div>,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let d = &self.desk;
        let mut order: Vec<_> = d.lenses.iter().enumerate().collect();
        order.sort_by_key(|(_, l)| l.selected_at);
        for (i, l) in order {
            scene = scene.child(self.lens(i, l, cx));
        }
        if !d.lenses.is_empty() && !d.visible(5) {
            scene = scene.child(
                panel(cx)
                    .absolute()
                    .right(px(14.))
                    .bottom(px(d.lab_height + 41.))
                    .p_1()
                    .rounded_lg()
                    .occlude()
                    .child(tool("lens-dock", tr("Lens Inspector"), cx, |g, cx| {
                        g.launch(5, cx)
                    })),
            );
        }
        scene
    }
    pub(super) fn inspector(&self, cx: &Context<Self>) -> Div {
        let d = &self.desk;
        let mut body = div().flex().flex_col().gap_2().child(
            line()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(tr("Lens Inspector")),
                )
                .child(tool("add", tr("+ New"), cx, |g, _| {
                    let d = &mut g.desk;
                    d.lens_serial += 1;
                    d.chosen = d.lenses.len();
                    d.lenses.push(Lens::new(d.size.0, d.size.1, d.lens_serial));
                })),
        );
        let Some(l) = d.lenses.get(d.chosen) else {
            return body;
        };
        body = body
            .child(
                line()
                    .gap_1()
                    .child(Select::new(
                        "chosen",
                        d.chosen,
                        d.lenses
                            .iter()
                            .enumerate()
                            .map(|(i, l)| (i, format!("{} {}", tr("Lens"), l.id)))
                            .collect::<Vec<_>>(),
                        bind(cx, |g, i: usize, cx| {
                            let d = &mut g.desk;
                            if let Some(l) = d.lenses.get_mut(i) {
                                d.chosen = i;
                                if !l.frozen {
                                    l.selected_at = Instant::now();
                                }
                            }
                            cx.notify();
                        }),
                    ))
                    .child(
                        tool(
                            "freeze",
                            tr(if l.frozen { "Unfreeze" } else { "Freeze" }),
                            cx,
                            |g, _| {
                                let d = &mut g.desk;
                                let l = &mut d.lenses[d.chosen];
                                l.frozen = !l.frozen;
                                if !l.frozen {
                                    l.selected_at = Instant::now();
                                }
                            },
                        )
                        .selected(l.frozen),
                    )
                    .child(tool("remove", tr("Remove"), cx, |g, cx| {
                        let d = &mut g.desk;
                        d.release_pointer();
                        d.lenses.remove(d.chosen);
                        d.chosen = d.lenses.len().saturating_sub(1);
                        if d.lenses.is_empty() {
                            g.command(5, 2, cx);
                        }
                    })),
            )
            .child(
                line()
                    .gap_1()
                    .child(choices(
                        "shape",
                        l.shape,
                        &["Rounded", "Circle", "Capsule"],
                        cx,
                        |g, i, _| {
                            let d = &mut g.desk;
                            if let Some(l) = d.lenses.get_mut(d.chosen) {
                                l.shape = i;
                                l.move_to(l.pos, d.size);
                            }
                        },
                    ))
                    .child(
                        tool("magnify", tr("Magnifier"), cx, |g, _| {
                            let d = &mut g.desk;
                            let l = &mut d.lenses[d.chosen];
                            if let Some(z) = l.normal_zoom.take() {
                                l.values[1] = z;
                            } else {
                                l.normal_zoom = Some(l.values[1]);
                                l.values[1] = l.values[1].max(165.);
                            }
                        })
                        .selected(l.normal_zoom.is_some()),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(tr(if l.frozen {
                        "Frozen · Click or drag through this lens."
                    } else {
                        "Drag on the desktop or use arrow keys."
                    })),
            )
            .child(self.adjustments(true, cx))
            .child(
                line()
                    .gap_1()
                    .child(tool("chart", tr("Optical chart"), cx, |g, _| {
                        let d = &mut g.desk;
                        d.chart = true;
                        d.frames[5].scroll.set_offset(gpui::point(px(0.), px(0.)));
                        let (x, y, w, h) = geometry::rect(5, d);
                        let l = &mut d.lenses[d.chosen];
                        if !l.frozen {
                            l.move_to(
                                (
                                    x + (w - l.values[10]) * 0.5,
                                    y + 90. + (h * 0.38 - l.values[11]) * 0.5,
                                ),
                                d.size,
                            );
                        }
                    }))
                    .child(tool("resetLens", tr("Reset lens"), cx, |g, _| {
                        let d = &mut g.desk;
                        d.lenses[d.chosen].reset(d.size);
                    })),
            )
            .child(div().text_xs().child(tr(
                "Drag a lens anywhere. Double-click to edit. Press L to show or hide this panel.",
            )));
        body
    }
    pub(super) fn optical_chart(&self, cx: &Context<Self>) -> Div {
        let d = &self.desk;
        let (_, _, w, _) = geometry::rect(5, d);
        let width = (w - 42.).max(1.).min(d.size.1 * 0.68);
        let s = width / 960.;
        let mut chart = div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(width * 0.5))
            .rounded(px(13.))
            .overflow_hidden()
            .bg(gpui::linear_gradient(
                125.,
                gpui::linear_color_stop(rgb(0x112441), 0.),
                gpui::linear_color_stop(rgb(0x441b57), 1.),
            ));
        for (i, color) in spec::COLORS.into_iter().enumerate() {
            let path = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="480" viewBox="0 0 960 480"><path d="M0 {} C300 {} 640 {} 960 {}" stroke="white" stroke-width="19" fill="none"/></svg>"#,
                390 + i * 24,
                390 + i * 12,
                5 + i * 29,
                36 + i * 36
            );
            chart = chart.child(
                gpui::svg()
                    .data(path.as_bytes())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .text_color(rgb(color)),
            );
        }
        for i in 0..=24 {
            chart = chart.child(
                xy(i as f32 * 40. * s, 0.)
                    .w(px(1.))
                    .h_full()
                    .bg(rgba(0xd3faff65)),
            );
            if i <= 12 {
                chart = chart.child(
                    xy(0., i as f32 * 40. * s)
                        .h(px(1.))
                        .w_full()
                        .bg(rgba(0xd3faff65)),
                );
            }
        }
        chart = chart
            .text_color(gpui::white())
            .font_weight(FontWeight::SEMIBOLD)
            .child(
                xy(55. * s, 32. * s)
                    .text_size(px(22. * s))
                    .child(format!("{}     /     01", tr("OPTICAL STUDY"))),
            )
            .child(
                xy(84. * s, 106. * s)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(116. * s))
                    .line_height(px(135. * s))
                    .child("Vitra"),
            )
            .child(
                xy(660. * s, 405. * s)
                    .text_size(px(22. * s))
                    .child(tr("GLASS      +      LIGHT")),
            );
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                line()
                    .justify_between()
                    .child(tr("Optical chart"))
                    .child(tool("openInspector", tr("Lens Inspector"), cx, |g, _| {
                        g.desk.frames[5]
                            .scroll
                            .set_offset(gpui::point(px(0.), px(0.)));
                        g.desk.chart = false
                    })),
            )
            .child(chart.children(d.motion.part(13.)))
            .child(
                div()
                    .text_xs()
                    .child(tr("Drag the lens across the chart or use the arrow keys.")),
            )
            .when(!d.lenses.is_empty(), |b| {
                b.children((0..12).map(|i| self.adjustment(true, i, cx)))
            })
    }
}
