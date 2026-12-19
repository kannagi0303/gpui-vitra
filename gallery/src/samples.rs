use super::{Gallery, bind, line};
use gpui_vitra::component::{
    ActiveTheme, Disableable, IconName, IconNamed, Selectable, input::Input, menu::PopupMenuItem,
    slider::SliderValue,
};
use gpui_vitra::controls::{
    Button, ButtonState, Progress, Select, SolidButtonColors, progress, slider, surface,
};
use gpui_vitra::prelude::*;
use gpui_vitra::{Div, FontWeight, relative};

fn row(name: &'static str, content: Div, cx: &App) -> Div {
    div()
        .flex()
        .items_center()
        .gap_4()
        .py_3()
        .border_b_1()
        .border_color(cx.theme().border.opacity(0.55))
        .child(
            div()
                .w(px(132.))
                .flex_none()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(name),
        )
        .child(content.flex_1().min_w_0())
}

fn heading(name: &'static str) -> Div {
    div()
        .pt_3()
        .pb_1()
        .font_weight(FontWeight::SEMIBOLD)
        .child(name)
}

impl Gallery {
    pub(super) fn buttons(&self, cx: &mut Context<Self>) -> Div {
        let sample = |name: &'static str| {
            Button::new(name)
                .label(name)
                .tooltip(name)
                .on_click(cx.listener(move |this, _, _, cx| this.report(name, cx)))
        };
        let button_row = line()
            .child(sample("Primary").icon(IconName::Search.path()))
            .child(sample("Secondary").secondary())
            .child(sample("Compact").compact())
            .child(sample("Surface").compact_surface())
            .child(sample("Solid").solid(SolidButtonColors {
                fill: rgb(0x285ec9),
                foreground: rgb(0xffffff),
                stroke: rgb(0x194eaa),
            }));
        let states = line()
            .child(sample("Ready"))
            .child(sample("Disabled").disabled(true))
            .child(sample("Loading").state(ButtonState::Loading))
            .child(
                Button::new("busy")
                    .label(if self.busy { "Cancel" } else { "Start" })
                    .state(if self.busy {
                        ButtonState::InteractiveSpinner
                    } else {
                        ButtonState::Ready
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.busy = !this.busy;
                        this.report(if this.busy { "Started" } else { "Cancelled" }, cx);
                    })),
            );
        let accent = cx.theme().primary;
        let icons = line()
            .child(
                Button::new("icon")
                    .icon_toggle(self.pinned)
                    .icon(IconName::Check.path())
                    .tooltip("Toggle selection")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.pinned = !this.pinned;
                        this.report("Icon toggled", cx);
                    })),
            )
            .child(
                Button::new("disc")
                    .round(32., None, "A")
                    .tooltip("Round")
                    .on_click(cx.listener(|this, _, _, cx| this.report("Round", cx))),
            )
            .child(
                Button::new("accent")
                    .round(32., self.active.then_some(accent), "B")
                    .selected(self.active)
                    .tooltip("Toggle accent")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.active = !this.active;
                        this.report("Round selection changed", cx);
                    })),
            )
            .child(Button::new("off").round(32., None, "C").disabled(true))
            .child(
                Button::new("menu")
                    .label("Menu")
                    .dropdown_caret(true)
                    .dropdown_menu({
                        let view = cx.entity().downgrade();
                        move |mut menu, _, _| {
                            for title in ["First action", "Second action"] {
                                let view = view.clone();
                                menu = menu.item(PopupMenuItem::new(title).on_click(
                                    move |_, _, cx| {
                                        let _ = view.update(cx, |this, cx| this.report(title, cx));
                                    },
                                ));
                            }
                            menu
                        }
                    }),
            );
        let switches = line()
            .gap_6()
            .children(self.switches.into_iter().enumerate().map(|(i, on)| {
                Toggle::new(("toggle", i))
                    .label(if on { "On" } else { "Off" })
                    .checked(on)
                    .on_change(bind(cx, move |this, value, cx| {
                        this.switches[i] = value;
                        this.report("Toggle", cx);
                    }))
            }));
        let checks = line()
            .gap_6()
            .children(self.checks.into_iter().enumerate().map(|(i, on)| {
                Checkbox::new(("check", i))
                    .label(if on { "Checked" } else { "Unchecked" })
                    .checked(on)
                    .on_change(bind(cx, move |this, value, cx| {
                        this.checks[i] = value;
                        this.report("Checkbox", cx);
                    }))
            }));
        let options = ["Small", "Medium", "Large"];
        let select = Select::new(
            "size",
            self.choice,
            options.map(String::from).into_iter().enumerate(),
            bind(cx, move |this, index: usize, cx| {
                this.choice = index;
                this.report(options[index], cx);
            }),
        );
        div()
            .flex()
            .flex_col()
            .child(heading("Buttons"))
            .child(row("Appearance", button_row, cx))
            .child(row("Task state", states, cx))
            .child(row("Icon & round", icons, cx))
            .child(row(
                "Scale",
                line()
                    .child(sample("85%").scale(0.85))
                    .child(sample("100%"))
                    .child(sample("125%").scale(1.25)),
                cx,
            ))
            .child(heading("Selection"))
            .child(row("Toggle", switches, cx))
            .child(row("Checkbox", checks, cx))
            .child(row(
                "Select",
                line()
                    .child(select)
                    .child(sample("Preview").scale([0.85, 1., 1.25][self.choice])),
                cx,
            ))
    }

    pub(super) fn fields(&self, cx: &mut Context<Self>) -> Div {
        let glass = VitraTheme::current(cx).glass_enabled();
        let mut page = div().flex().flex_col().child(heading("Text input"));
        for (index, name) in ["Editable", "Read only", "Disabled"]
            .into_iter()
            .enumerate()
        {
            let input = Input::new(&self.inputs[index])
                .readonly(index != 0)
                .disabled(index == 2)
                .cleanable(index == 0);
            let field = surface::field_surface(surface::field_input(input, 1., glass), glass);
            page = page.child(row(
                name,
                line().child(div().h(px(32.)).w_full().child(field)),
                cx,
            ));
        }
        let SliderValue::Single(value) = self.slider.read(cx).value() else {
            unreachable!()
        };
        let ratio = value / 100.;
        let accent = cx.theme().primary.to_rgb();
        let rail = slider::rail(&self.slider, px(6.), glass, cx.theme().border.to_rgb())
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
                    .child(slider::thumb(&self.slider, glass, accent).size(px(13.))),
            );
        let track = slider::horizontal(&self.slider, rail).track_focus(&self.focus);
        page = page
            .child(heading("Slider & progress"))
            .child(row(
                "Slider",
                line()
                    .child(div().flex_1().mx_2().h(px(30.)).child(track))
                    .child(div().w(px(52.)).text_right().child(format!("{value:.0}%"))),
                cx,
            ))
            .child(row(
                "Field button",
                line()
                    .child(
                        Button::new("field")
                            .field(Progress::percent("live", value))
                            .label(format!("Progress   {value:.0}%"))
                            .on_click(
                                cx.listener(|this, _, _, cx| this.report("Field button", cx)),
                            ),
                    )
                    .child(
                        Button::new("action")
                            .field_action()
                            .icon(IconName::Search.path())
                            .on_click(
                                cx.listener(|this, _, _, cx| this.report("Field action", cx)),
                            ),
                    )
                    .child(
                        Button::new("locked")
                            .field_action()
                            .icon(IconName::Check.path())
                            .disabled(true),
                    ),
                cx,
            ));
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
                            ),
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
        page.child(row("Progress", bars, cx))
    }
}
