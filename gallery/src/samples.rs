use super::{Gallery, bind, line, tr};
use gpui_vitra::component::{
    ActiveTheme, Disableable, IconName, IconNamed, Selectable, input::Input, menu::PopupMenuItem,
    slider::SliderValue,
};
use gpui_vitra::controls::{
    Button, ButtonState, Progress, Select, SolidButtonColors, Toggle, progress, slider, surface,
};
use gpui_vitra::prelude::*;
use gpui_vitra::{Div, FontWeight, relative};

pub(super) struct Demo {
    switches: [[bool; 2]; 2],
    checks: [[bool; 2]; 2],
    choice: [usize; 2],
    highlighted: [bool; 4],
    selected: bool,
    enabled: bool,
    notifications: bool,
}
impl Default for Demo {
    fn default() -> Self {
        Self {
            switches: [[false, true]; 2],
            checks: [[false, true]; 2],
            choice: [1; 2],
            highlighted: [true, false, false, true],
            selected: true,
            enabled: true,
            notifications: true,
        }
    }
}
impl Gallery {
    pub(super) fn sample_title(&self, name: &'static str, cx: &App) -> Div {
        let title = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(5.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(18.))
                    .child(tr(name)),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(self.desk.sample_soft(cx))
                    .child(format!("Vitra   /   {}", tr("Interactive preview"))),
            );
        self.desk.motion.controls(title, 0.)
    }

    pub(super) fn material_previews(&self, cx: &Context<Self>) -> Div {
        let presets = [("Frost", 2usize), ("Crystal", 1), ("Dusk", 3)];
        div()
            .flex()
            .flex_col()
            .flex_none()
            .children(presets.into_iter().enumerate().map(|(i, (label, preset))| {
                let button = Button::new(("material-preview", i))
                    .compact()
                    .w_full()
                    .h(px(25.))
                    .label(tr("Preview"))
                    .tooltip(tr(label))
                    .on_click(cx.listener(move |g, _, _, cx| g.choose_preset(preset, cx)));
                let tint = |index: usize, a: f32| {
                    gpui::Hsla::from(rgb(super::materials::COLORS[index])).opacity(a)
                };
                let preview = div()
                    .relative()
                    .w(relative(0.88))
                    .min_w(px(100.))
                    .rounded(px(6.))
                    .bg(gpui::linear_gradient(
                        125.,
                        gpui::linear_color_stop(tint(i, 0.4), 0.),
                        gpui::linear_color_stop(tint(i + 2, 0.2), 1.),
                    ))
                    .border_1()
                    .border_color(cx.theme().foreground.opacity(0.22))
                    .child(button)
                    .child(self.desk.motion.rim(6., -1., cx));
                self.row(label, line().child(preview), cx)
            }))
    }

    pub(super) fn about(&self, cx: &App) -> Div {
        let backend = if cfg!(target_arch = "wasm32") {
            "WebGPU"
        } else if cfg!(windows) {
            "D3D11"
        } else {
            "Native"
        };
        let links = line().justify_center().children(
            [
                (
                    "View on GitHub",
                    "https://github.com/kannagi0303/gpui-vitra",
                ),
                (
                    "MIT License",
                    "https://github.com/kannagi0303/gpui-vitra/blob/main/LICENSE-MIT",
                ),
            ]
            .into_iter()
            .map(|(label, url)| {
                Button::new(label)
                    .compact()
                    .label(tr(label))
                    .on_click(move |_, _, cx| cx.open_url(url))
            }),
        );
        let title = line()
            .gap(px(14.))
            .justify_center()
            .child(super::materials::mark())
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(32.))
                    .child("Vitra"),
            );
        let details = div()
            .flex()
            .flex_col()
            .gap_1()
            .items_center()
            .child(title)
            .child(
                div()
                    .text_xs()
                    .text_color(self.desk.sample_soft(cx))
                    .child(format!(
                        "v{} · {}",
                        env!("CARGO_PKG_VERSION"),
                        tr("Motion study")
                    )),
            )
            .child(tr("Glass, light and motion for GPUI."))
            .child(format!("Rust  /  GPUI  /  {backend}"))
            .child(tr("It explores the design of Vitra components for GPUI."));
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .py_2()
            .text_center()
            .child(self.desk.motion.controls(details, 0.))
            .child(self.desk.motion.controls(links, 6.))
            .child("© 2026 Kannagi")
    }

    fn action(&self, index: usize, cx: &Context<Self>) -> Div {
        let name = ["Primary", "Secondary", "Cancel", "Apply"][index];
        let mut button = Button::new(("sample-action", index))
            .label(tr(name))
            .tooltip(tr(name))
            .on_click(cx.listener(move |g, _, _, cx| {
                let highlight = &mut g.demo.highlighted[index];
                *highlight = !*highlight;
                g.report(tr(name), cx);
            }));
        if index == 0 {
            button = button.icon(IconName::Search.path());
        }
        if self.demo.highlighted[index] {
            let fill = cx.theme().primary.to_rgb();
            button = button.solid(SolidButtonColors {
                fill,
                foreground: cx.theme().primary_foreground.to_rgb(),
                stroke: fill,
            });
        } else if index != 0 {
            button = button.secondary();
        }
        self.lit(button, surface::BUTTON_RADIUS, cx)
    }

    fn row(&self, name: &'static str, content: Div, cx: &App) -> Div {
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap_2()
            .py(px(10.))
            .border_b_1()
            .border_color(cx.theme().border.opacity(0.55))
            .child(
                div()
                    .relative()
                    .children(self.desk.motion.part(0.))
                    .w(px(115.))
                    .flex_none()
                    .text_sm()
                    .text_color(self.desk.sample_soft(cx))
                    .child(tr(name)),
            )
            .child(
                self.desk
                    .motion
                    .controls(content.flex_1().min_w(px(156.)).justify_end().gap_2(), 6.),
            )
    }

    fn heading(&self, name: &'static str) -> Div {
        div()
            .relative()
            .children(self.desk.motion.part(0.))
            .pt_3()
            .pb_1()
            .font_weight(FontWeight::SEMIBOLD)
            .child(tr(name))
    }

    // Overlay only the glass bounds and leave all pointer handling to the control.
    fn lit(&self, control: impl IntoElement, radius: f32, cx: &App) -> Div {
        div()
            .relative()
            .flex_none()
            .child(control)
            .when(surface::glass_enabled(cx), |v| {
                v.child(self.desk.motion.rim(radius, -1., cx))
            })
    }

    pub(super) fn buttons(&self, cx: &mut Context<Self>) -> Div {
        let sample = |name: &'static str| {
            Button::new(name)
                .label(tr(name))
                .tooltip(tr(name))
                .on_click(cx.listener(move |this, _, _, cx| this.report(tr(name), cx)))
        };
        let button_row = line()
            .child(self.action(0, cx))
            .child(self.action(1, cx))
            .child(sample("Compact").compact())
            .child(self.lit(
                sample("Surface").compact_surface(),
                surface::BUTTON_RADIUS,
                cx,
            ))
            .child(sample("Solid").solid(SolidButtonColors {
                fill: rgb(0x285ec9),
                foreground: rgb(0xffffff),
                stroke: rgb(0x194eaa),
            }));
        let states = line()
            .child(self.lit(sample("Ready"), surface::BUTTON_RADIUS, cx))
            .child(sample("Disabled").disabled(true))
            .child(self.lit(
                sample("Loading").state(ButtonState::Loading),
                surface::BUTTON_RADIUS,
                cx,
            ))
            .child(
                self.lit(
                    Button::new("busy")
                        .label(tr(if self.busy { "Cancel" } else { "Start" }))
                        .state(if self.busy {
                            ButtonState::InteractiveSpinner
                        } else {
                            ButtonState::Ready
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.busy = !this.busy;
                            this.report(tr(if this.busy { "Started" } else { "Cancelled" }), cx);
                        })),
                    surface::BUTTON_RADIUS,
                    cx,
                ),
            );
        let accent = cx.theme().primary;
        let icons = line()
            .child(
                self.lit(
                    Button::new("icon")
                        .icon_toggle(self.pinned)
                        .icon(IconName::Check.path())
                        .tooltip(tr("Toggle selection"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.pinned = !this.pinned;
                            this.report(tr("Icon toggled"), cx);
                        })),
                    surface::BUTTON_RADIUS,
                    cx,
                ),
            )
            .child(
                self.lit(
                    Button::new("disc")
                        .round(32., None, "A")
                        .tooltip(tr("Round"))
                        .on_click(cx.listener(|this, _, _, cx| this.report(tr("Round"), cx))),
                    16.,
                    cx,
                ),
            )
            .child(
                self.lit(
                    Button::new("accent")
                        .round(32., self.active.then_some(accent), "B")
                        .selected(self.active)
                        .tooltip(tr("Toggle accent"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.active = !this.active;
                            this.report(tr("Round selection changed"), cx);
                        })),
                    16.,
                    cx,
                ),
            )
            .child(Button::new("off").round(32., None, "C").disabled(true))
            .child(
                self.lit(
                    Button::new("menu")
                        .label(tr("Menu"))
                        .dropdown_caret(true)
                        .dropdown_menu({
                            let view = cx.entity().downgrade();
                            move |mut menu, _, _| {
                                for title in ["First action", "Second action"] {
                                    let view = view.clone();
                                    menu = menu.item(PopupMenuItem::new(tr(title)).on_click(
                                        move |_, _, cx| {
                                            let _ = view
                                                .update(cx, |this, cx| this.report(tr(title), cx));
                                        },
                                    ));
                                }
                                menu
                            }
                        }),
                    surface::BUTTON_RADIUS,
                    cx,
                ),
            );
        div()
            .flex()
            .flex_col()
            .child(self.sample_title("Buttons", cx))
            .child(self.row("Appearance", button_row, cx))
            .child(
                self.row(
                    "Selection",
                    line()
                        .child(
                            Toggle::new("sample-toggle")
                                .checked(self.demo.selected)
                                .on_change(bind(cx, |g, checked, cx| {
                                    g.demo.selected = checked;
                                    g.report(tr("Toggle"), cx)
                                })),
                        )
                        .child(
                            Checkbox::new("sample-check")
                                .checked(self.demo.enabled)
                                .label(tr("Enabled"))
                                .on_change(bind(cx, |g, checked, cx| {
                                    g.demo.enabled = checked;
                                    g.report(tr(if checked { "Enabled" } else { "Disabled" }), cx)
                                })),
                        ),
                    cx,
                ),
            )
            .child(self.row(
                "Intensity",
                self.range(&self.intensity, &self.intensity_focus, cx).0,
                cx,
            ))
            .child(self.row(
                "Actions",
                line().child(self.action(2, cx)).child(self.action(3, cx)),
                cx,
            ))
            .child(self.row("Task state", states, cx))
            .child(self.row("Icon & round", icons, cx))
            .child(
                self.row(
                    "Scale",
                    line()
                        .child(self.lit(sample("85%").scale(0.85), surface::BUTTON_RADIUS, cx))
                        .child(self.lit(sample("100%"), surface::BUTTON_RADIUS, cx))
                        .child(self.lit(sample("125%").scale(1.25), surface::BUTTON_RADIUS, cx)),
                    cx,
                ),
            )
            .child(self.heading("Selection"))
            .child(self.selection_rows(0, cx))
    }
    pub(super) fn selection(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .child(self.sample_title("Selection", cx))
            .child(
                self.row(
                    "Aura Light",
                    line().child(
                        Toggle::new("selectionAura")
                            .checked(self.aura_on)
                            .on_change(bind(cx, |g, _, cx| g.aura(cx))),
                    ),
                    cx,
                ),
            )
            .child(
                self.row(
                    "Notifications",
                    line().child(
                        Checkbox::new("notifications")
                            .checked(self.demo.notifications)
                            .label(tr("Enabled"))
                            .on_change(bind(cx, |g, v, cx| {
                                g.demo.notifications = v;
                                g.report(
                                    format!(
                                        "{} · {}",
                                        tr("Notifications"),
                                        tr(if v { "Enabled" } else { "Disabled" })
                                    ),
                                    cx,
                                )
                            })),
                    ),
                    cx,
                ),
            )
            .child(self.selection_rows(1, cx))
    }

    fn selection_rows(&self, window: usize, cx: &Context<Self>) -> Div {
        let theme = VitraTheme::current(cx);
        let spec = theme.selection;
        let switches =
            line()
                .gap_6()
                .children(
                    self.demo.switches[window]
                        .into_iter()
                        .enumerate()
                        .map(|(i, on)| {
                            let toggle = Toggle::new(("toggle", window * 2 + i))
                                .label(tr(if on { "On" } else { "Off" }))
                                .checked(on)
                                .on_change(bind(cx, move |this, value, cx| {
                                    this.demo.switches[window][i] = value;
                                    this.report(tr("Toggle"), cx);
                                }));
                            div()
                                .relative()
                                .child(toggle)
                                .when(theme.glass_enabled(), |v| {
                                    v.child(
                                        div()
                                            .absolute()
                                            .left_0()
                                            .top_0()
                                            .h_full()
                                            .w(spec.track_width)
                                            .flex()
                                            .justify_center()
                                            .flex_col()
                                            .child(div().relative().h(spec.track_height).child(
                                                self.desk.motion.rim(
                                                    f32::from(spec.track_height) * 0.5,
                                                    -1.,
                                                    cx,
                                                ),
                                            )),
                                    )
                                })
                        }),
                );
        let checks =
            line()
                .gap_6()
                .children(
                    self.demo.checks[window]
                        .into_iter()
                        .enumerate()
                        .map(|(i, on)| {
                            let checkbox = Checkbox::new(("check", window * 2 + i))
                                .label(tr(if on { "Checked" } else { "Unchecked" }))
                                .checked(on)
                                .on_change(bind(cx, move |this, value, cx| {
                                    this.demo.checks[window][i] = value;
                                    this.report(tr("Checkbox"), cx);
                                }));
                            div()
                                .relative()
                                .child(checkbox)
                                .when(theme.glass_enabled(), |v| {
                                    let radius = cx.theme().radius.min(spec.checkbox_max_radius);
                                    v.child(
                                        div()
                                            .absolute()
                                            .left_0()
                                            .top_0()
                                            .h(gpui::rems(0.875 * 1.25))
                                            .flex()
                                            .items_center()
                                            .child(div().relative().size_4().child(
                                                self.desk.motion.rim(radius.into(), -1., cx),
                                            )),
                                    )
                                })
                        }),
                );
        let options = ["Small", "Medium", "Large"];
        let select = Select::new(
            ("size", window),
            self.demo.choice[window],
            options.map(|s| tr(s).to_string()).into_iter().enumerate(),
            bind(cx, move |this, index: usize, cx| {
                this.demo.choice[window] = index;
                this.report(tr(options[index]), cx);
            }),
        );
        div()
            .flex()
            .flex_col()
            .child(
                self.row(
                    if window == 0 { "Select" } else { "Size" },
                    line()
                        .child(self.lit(select, surface::BUTTON_RADIUS, cx))
                        .child(
                            self.lit(
                                Button::new(("preview", window))
                                    .label(tr("Preview"))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.report(tr("Preview"), cx)
                                        }),
                                    )
                                    .scale([0.85, 1., 1.25][self.demo.choice[window]]),
                                surface::BUTTON_RADIUS,
                                cx,
                            ),
                        ),
                    cx,
                ),
            )
            .child(self.row("Toggle", switches, cx))
            .child(self.row("Checkbox", checks, cx))
    }

    fn range(
        &self,
        state: &gpui::Entity<super::SliderState>,
        focus: &gpui::FocusHandle,
        cx: &App,
    ) -> (Div, f32) {
        let glass = VitraTheme::current(cx).glass_enabled();
        let SliderValue::Single(value) = state.read(cx).value() else {
            unreachable!()
        };
        let ratio = value / 100.;
        let accent = cx.theme().primary.to_rgb();
        let rail = slider::rail(state, px(6.), glass, cx.theme().border.to_rgb())
            .child(
                div()
                    .absolute()
                    .left_0()
                    .h_full()
                    .w(relative(ratio))
                    .rounded_full()
                    .bg(progress::segment(glass, accent)),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(ratio))
                    .w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(slider::thumb(state, glass, accent).size(px(13.))),
            );
        let rail = rail.when(glass, |v| v.child(self.desk.motion.rim(3., -1., cx)));
        let track = slider::horizontal(state, rail).track_focus(focus);

        (
            line()
                .child(div().flex_1().mx_2().h(px(30.)).child(track))
                .child(div().w(px(52.)).text_right().child(format!("{value:.0}%"))),
            value,
        )
    }

    pub(super) fn fields(&self, cx: &mut Context<Self>) -> Div {
        let glass = VitraTheme::current(cx).glass_enabled();
        let (track, value) = self.range(&self.opacity, &self.opacity_focus, cx);
        let ratio = value / 100.;
        let name = surface::field_surface(
            surface::field_input(Input::new(&self.inputs[3]), 1., glass),
            glass,
        )
        .when(glass, |v| v.child(self.desk.motion.rim(0., -1., cx)));
        let mut page = div()
            .flex()
            .flex_col()
            .child(self.sample_title("Fields", cx))
            .child(self.row(
                "Name",
                line().child(div().h(px(25.)).w_full().child(name)),
                cx,
            ))
            .child(self.row("Opacity", track, cx))
            .child(
                self.row(
                    "Progress",
                    line().child(
                        div()
                            .relative()
                            .flex_1()
                            .rounded_md()
                            .h(px(14.))
                            .bg(cx.theme().foreground.opacity(0.09))
                            .children(
                                Progress::ratio("opacity-preview", ratio)
                                    .map(|b| b.rounded(px(6.))),
                            )
                            .when(glass, |v| v.child(self.desk.motion.rim(6., -1., cx))),
                    ),
                    cx,
                ),
            )
            .child(self.heading("Text input"));
        for (index, name) in ["Editable", "Read only", "Disabled"]
            .into_iter()
            .enumerate()
        {
            let input = Input::new(&self.inputs[index])
                .readonly(index != 0)
                .disabled(index == 2)
                .cleanable(index == 0);
            let field = surface::field_surface(surface::field_input(input, 1., glass), glass)
                .when(glass, |v| v.child(self.desk.motion.rim(0., -1., cx)));
            page = page.child(self.row(
                name,
                line().child(div().h(px(32.)).w_full().child(field)),
                cx,
            ));
        }
        page = page.child(self.heading("Slider & progress")).child(
            self.row(
                "Field button",
                line()
                    .child(
                        self.lit(
                            Button::new("field")
                                .field(Progress::percent("live", value))
                                .label(format!("{}   {value:.0}%", tr("Progress")))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.report(tr("Field button"), cx)
                                })),
                            0.,
                            cx,
                        ),
                    )
                    .child(
                        self.lit(
                            Button::new("action")
                                .field_action()
                                .icon(IconName::Search.path())
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.report(tr("Field action"), cx)
                                })),
                            2.,
                            cx,
                        ),
                    )
                    .child(
                        Button::new("locked")
                            .field_action()
                            .icon(IconName::Check.path())
                            .disabled(true),
                    ),
                cx,
            ),
        );
        let mut bars = div().flex().flex_col().gap_2();
        for (i, fraction) in [0., 0.005, ratio, 1.].into_iter().enumerate() {
            bars = bars.child(
                line()
                    .child(
                        div()
                            .flex_1()
                            .relative()
                            .rounded_md()
                            .h(px(14.))
                            .bg(cx.theme().foreground.opacity(0.09))
                            .children(
                                Progress::ratio(("bar", i), fraction)
                                    .map(|bar| bar.rounded(px(6.))),
                            )
                            .when(glass, |v| v.child(self.desk.motion.rim(6., -1., cx))),
                    )
                    .child(
                        div()
                            .text_right()
                            .w(px(58.))
                            .text_sm()
                            .child(format!("{:.1}%", 100. * fraction)),
                    ),
            );
        }
        page.child(self.row("Progress", bars, cx))
    }
}
