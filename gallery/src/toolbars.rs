//! Fixed desktop chrome. The measured lab height reserves space for windows
//! and the launcher when the four actions move onto their own row.
use super::*;
use gpui_vitra::component::{
    menu::PopupMenuItem,
    tooltip::Tooltip,
};

fn glyph(
    id: &'static str,
    hint: &'static str,
    selected: bool,
    cx: &Context<Gallery>,
    action: impl Fn(&mut Gallery, &mut Context<Gallery>) + 'static,
) -> gpui::Stateful<Div> {
    div()
        .relative()
        .id(id)
        .size(px(25.))
        .flex_none()
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(selected, |v| {
            v.bg(cx.theme().primary.opacity(0.19))
                .border_1()
                .border_color(cx.theme().primary.opacity(0.45))
        })
        .hover(|b| b.bg(rgba(0x88888833)))
        .tooltip(move |w, cx| Tooltip::new(tr(hint)).build(w, cx))
        .on_click(cx.listener(move |g, e: &gpui::ClickEvent, _, cx| {
            g.desk.launcher.toolbar_pulse(id);
            if matches!(id, "settings" | "color") {
                let p = e.position();
                g.desk.launcher.popup((p.x.into(), p.y.into()));
            }
            action(g, cx);
            cx.notify();
        }))
}

// A normal Select reserves 100 logical pixels before scaling. Use the same
// button and popup with the actual column width, keeping the full menu labels.
fn picker(
    id: &'static str,
    hint: &'static str,
    current: usize,
    names: &'static [&'static str],
    width: f32,
    cx: &Context<Gallery>,
    select: fn(&mut Gallery, usize, &mut Context<Gallery>),
) -> Action {
    let view = cx.entity().downgrade();
    let language = id == "lang";
    let font = if language && width >= 94. {
        13.
    } else if width < 135. {
        12.
    } else {
        14.
    };
    Action::new(id)
        .compact_surface()
        .tooltip(tr(hint))
        .min_w_0()
        .w(px(width.max(1.)))
        .h(px(if language { 30. } else { 32. }))
        .py_0()
        .px(px(if width < 100. { 2. } else { 7. }))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .truncate()
                .text_size(px(font))
                .child(tr(names[current])),
        )
        .dropdown_caret(true)
        .dropdown_menu(move |mut menu, _, _| {
            for (i, &name) in names.iter().enumerate() {
                let view = view.clone();
                menu = menu.item(PopupMenuItem::new(tr(name)).checked(i == current).on_click(
                    move |_, _, cx| {
                        let _ = view.update(cx, |g, cx| {
                            select(g, i, cx);
                            cx.notify();
                        });
                    },
                ));
            }
            menu
        })
}

fn row(gap: f32) -> Div {
    div().flex().items_center().flex_none().gap(px(gap))
}

impl Gallery {
    pub(super) fn header(&self, cx: &Context<Self>) -> Div {
        let d = &self.desk;
        let w = d.size.0;
        let (small, narrow) = (w <= 650., w <= 440.);
        let fg = cx.theme().foreground;
        let dark = cx.theme().is_dark();
        let glass = VitraTheme::current(cx).glass_enabled();
        let lang = picker(
            "lang",
            "Language",
            d.lang,
            &["Auto", "English", "繁體中文", "日本語", "한국어"],
            if narrow { 75. } else { 94. },
            cx,
            |g, i, _| {
                g.desk.dismiss();
                g.desk.lang = i;
                locale::save(i);
                g.status.clear();
            },
        );
        let brand = row(if small { 4. } else { 10. })
            .relative()
            .children(d.motion.part(5.))
            .when(w > 340., |b| b.child(materials::mark()))
            .child(
                div()
                    .text_size(px(if w <= 540. {
                        14.
                    } else if small {
                        16.
                    } else {
                        21.
                    }))
                    .font_weight(FontWeight::BOLD)
                    .child("Vitra"),
            )
            .when(!small, |b| {
                b.child(
                    div()
                        .text_size(px(12.))
                        .text_color(fg.opacity(0.77))
                        .child(concat!("v", env!("CARGO_PKG_VERSION"))),
                )
            })
            .id("brand")
            .cursor_pointer()
            .tooltip(|w, cx| Tooltip::new(tr("About Vitra")).build(w, cx))
            .on_click(cx.listener(|g, _, _, cx| g.launch(6, cx)));
        let accent = glyph("color", "Choose accent", d.swatches, cx, |g, _| {
            g.desk.cancel_transition();
            g.desk.swatches = !g.desk.swatches;
            g.desk.settings = false;
        })
        .child(d.motion.anchor(2))
        .child(
            div()
                .size(px(17.))
                .rounded_full()
                .border_2()
                .border_color(fg.opacity(0.33))
                .bg(rgb(d.accent_rgb())),
        );
        let aura = if !self.aura_on {
            fg
        } else if dark {
            rgb(0x92f8ff).into()
        } else {
            rgb(0x006d83).into()
        };
        let tools = row(if narrow { 1. } else { 3. })
            .child(lang)
            .child(
                glyph("mode", "Toggle theme · T", false, cx, |g, cx| {
                    g.switch(Target::Theme, cx)
                })
                .child(d.motion.anchor(0))
                .child(d.launcher.toolbar_icon(
                    "mode",
                    motion::icon(if dark { "moon" } else { "sun" }, 14.4, fg),
                    cx,
                )),
            )
            .child(
                glyph(
                    "glass",
                    if glass {
                        "Glass · Switch to Flat"
                    } else {
                        "Flat · Switch to Glass"
                    },
                    glass,
                    cx,
                    |g, cx| g.switch(Target::Surface, cx),
                )
                .child(d.motion.anchor(1))
                .child(d.launcher.toolbar_icon(
                    "glass",
                    motion::icon(if glass { "layers" } else { "square" }, 14.4, fg),
                    cx,
                )),
            )
            .child(
                glyph(
                    "settings",
                    "Window material and desktop hints",
                    d.settings,
                    cx,
                    |g, _| {
                        g.desk.cancel_transition();
                        g.desk.settings = !g.desk.settings;
                        g.desk.swatches = false;
                    },
                )
                .child(d.launcher.toolbar_icon(
                    "settings",
                    motion::icon("settings", 14.4, fg),
                    cx,
                )),
            )
            .child(accent)
            .child(
                glyph("aura", "Aura Light", self.aura_on, cx, Self::aura).child(
                    d.launcher
                        .toolbar_icon("aura", motion::icon("star", 14.4, aura), cx),
                ),
            )
            .child(
                glyph(
                    "sound",
                    if d.sound { "Sound on" } else { "Sound off" },
                    d.sound,
                    cx,
                    Self::toggle_sound,
                )
                .child(d.launcher.toolbar_icon(
                    "sound",
                    motion::icon(if d.sound { "speaker" } else { "muted" }, 14.4, fg),
                    cx,
                )),
            )
            .when(w > 540., |v| {
                v.child(
                    div()
                        .ml(px(if small { 2. } else { 9. }))
                        .pl(px(if small { 6. } else { 16. }))
                        .border_l_1()
                        .border_color(fg.opacity(0.16))
                        .text_size(px(13.))
                        .child(locale::clock()),
                )
            });
        panel(cx)
            .absolute()
            .top_0()
            .w_full()
            .h(px(55.))
            .flex()
            .items_center()
            .justify_between()
            .px(px(if narrow {
                4.
            } else if small {
                8.
            } else {
                22.
            }))
            .children(d.motion.layer(0.))
            .child(brand)
            .child(d.motion.controls(tools, 6.))
    }

    pub(super) fn lab(&self, cx: &Context<Self>) -> Div {
        let m = &self.desk.motion;
        let w = self.desk.size.0;
        let labels = w > 650.;
        let stacked = w <= 560.;
        let gap = if stacked { 7. } else { 16. };
        let pad = if stacked { 9. } else { 12. };
        let width = (w - 20.).clamp(1., 594.);
        let inner = width - 2. * pad - 2.;
        let group = (inner - gap) * 0.5;
        let label = |name| {
            div()
                .text_size(px(13.))
                .w(px(76.))
                .text_color(cx.theme().foreground.opacity(0.78))
                .child(tr(name))
        };
        let select_width = group - if labels { 83. } else { 0. };
        let effects = row(gap)
            .child(
                m.controls(
                    row(7.)
                        .when(labels, |b| b.child(label("Transition")))
                        .child(picker(
                            "transition",
                            "Transition",
                            m.fx,
                            &FX,
                            select_width,
                            cx,
                            |g, i, cx| {
                                g.desk.motion.fx = i;
                                g.switch(g.desk.last_target, cx);
                            },
                        )),
                    8.,
                ),
            )
            .child(
                m.controls(
                    row(7.)
                        .when(labels, |b| b.child(label("Playback")))
                        .child(picker(
                            "playback",
                            "Playback",
                            m.play,
                            &PLAY,
                            select_width,
                            cx,
                            |g, i, cx| {
                                g.desk.motion.play = i;
                                g.switch(g.desk.last_target, cx);
                            },
                        )),
                    8.,
                ),
            );
        let action_gap = if w <= 365. { 3. } else { 6. };
        let action_width = if stacked {
            (inner - 3. * action_gap) * 0.25
        } else {
            72.
        };
        let opening_width = if stacked {
            inner
        } else {
            inner - 4. * action_width - 3. * action_gap - gap
        };
        let opening = row(7.)
            .when(labels, |b| {
                b.child(
                    div()
                        .text_size(px(13.))
                        .w(px(44.))
                        .text_color(cx.theme().foreground.opacity(0.78))
                        .child(tr("Open")),
                )
            })
            .child(picker(
                "opening",
                "Opening animation",
                m.open,
                &["Light Trail", "Spring Flip"],
                opening_width - 39. - if labels { 51. } else { 0. },
                cx,
                |g, i, cx| {
                    g.desk.motion.open = i;
                    g.replay(cx)
                },
            ))
            .child(
                glyph("replay", "Replay opening · R", false, cx, Self::replay)
                    .size(px(32.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(cx.theme().foreground.opacity(0.16))
                    .child(motion::icon("replay", 17., cx.theme().foreground)),
            );
        let action = |button: Action| {
            button
                .min_w_0()
                .w(px(action_width.max(1.)))
                .h(px(32.))
                .py_0()
                .px(px(2.))
                .text_size(px(if w <= 420. { 12. } else { 13. }))
        };
        let actions = row(action_gap)
            .child(action(
                tool("themeAction", tr("Theme"), cx, |g, cx| {
                    g.switch(Target::Theme, cx)
                })
                .tooltip(tr("Light / Dark · T")),
            ))
            .child(action(
                tool("surfaceAction", tr("Surface"), cx, |g, cx| {
                    g.switch(Target::Surface, cx)
                })
                .tooltip(tr("Flat / Glass · G")),
            ))
            .child(action(
                tool("organic", tr("Organic"), cx, |g, _| {
                    g.desk.motion.organic = !g.desk.motion.organic;
                    let (title, detail) = if g.desk.motion.organic {
                        ("Organic", "Each transition varies slightly.")
                    } else {
                        ("Organic off", "Transitions follow a fixed pattern.")
                    };
                    g.tip(format!("{} · {}", tr(title), tr(detail)));
                })
                .tooltip(tr("Vary the wave, timing and light on every switch"))
                .selected(m.organic),
            ))
            .child(action(
                tool("slow", tr("Slow ×¼"), cx, |g, _| {
                    g.desk.motion.slow = !g.desk.motion.slow;
                    if g.desk.motion.slow {
                        g.tip(format!(
                            "{} · {}",
                            tr("Slow motion"),
                            tr("Animations play at quarter speed.")
                        ));
                    } else {
                        g.tip(tr("Normal speed restored."));
                    }
                })
                .tooltip(tr("Slow motion"))
                .selected(m.slow),
            ));
        let measurement = self.desk.measured_lab.clone();
        panel(cx)
            .child(
                gpui::canvas(
                    move |b, w, _| {
                        // Include both borders and the extra 4px beyond the desktop's 32px footer.
                        let height = f32::from(b.size.height) + 2. + 4.;
                        if (height - measurement.get()).abs() > 0.5 {
                            measurement.set(height);
                            w.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .absolute()
            .bottom(px(36.))
            .rounded(px(15.))
            .px(px(pad))
            .py(px(if stacked { 9. } else { 10. }))
            .flex()
            .flex_col()
            .gap(px(if stacked { 7. } else { 8. }))
            .items_center()
            .w(px(width))
            .text_sm()
            .children(m.layer(15.))
            .child(effects)
            .child(
                row(gap)
                    .when(stacked, |b| b.flex_col())
                    .child(m.controls(opening, 8.))
                    .child(m.controls(actions, 8.)),
            )
    }
}
