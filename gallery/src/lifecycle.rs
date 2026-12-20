//! Launcher, window order and theme changes are shared by keyboard and pointer actions.
use super::*;
use crate::sound::Cue;

#[derive(Clone, Copy)]
pub(super) enum Target {
    Theme,
    Surface,
    Accent(u32),
}

impl Desktop {
    pub(super) fn front(&self) -> Option<usize> {
        self.stack
            .iter()
            .rev()
            .copied()
            .find(|&i| self.frames[i].closing.is_none())
    }
    pub(super) fn visible(&self, i: usize) -> bool {
        self.stack.contains(&i) && self.frames[i].closing.is_none()
    }
    pub(super) fn cancel_transition(&mut self) {
        self.pending = None;
        self.generation = self.generation.wrapping_add(1);
        self.motion.cancel();
    }
    pub(super) fn dismiss(&mut self) {
        self.swatches = false;
        self.settings = false;
        self.cancel_transition();
    }
    pub(super) fn release_pointer(&mut self) -> bool {
        let active = self.drag.is_some() || self.adjusting.is_some() || self.resize.is_some();
        self.drag_hint = false;
        self.drag = None;
        self.adjusting = None;
        self.resize = None;
        active
    }
    pub(super) fn cue(&self, cue: Cue) {
        if self.sound {
            sound::play(cue)
        }
    }
    fn animate(&mut self, i: usize, show: bool, replay: bool, cx: &App) {
        self.frames[i].opening.set(
            show,
            replay,
            self.motion.open,
            self.motion.slow,
            cx.reduce_motion(),
        );
        self.cue(if show { Cue::Open } else { Cue::Close });
    }
}

impl Gallery {
    pub(super) fn toggle_app(&mut self, i: usize, cx: &mut Context<Self>) {
        if self.desk.visible(i) {
            self.command(i, 0, cx)
        } else {
            self.launch(i, cx)
        }
    }

    pub(super) fn launch(&mut self, i: usize, cx: &mut Context<Self>) {
        let d = &mut self.desk;
        d.dismiss();
        if d.welcome {
            d.welcome_exit = Some(Instant::now());
            d.welcome = false;
        }
        if i == 5 {
            if d.chart {
                d.frames[i].scroll.set_offset(gpui::point(px(0.), px(0.)));
            }
            d.chart = false;
        }
        let (w, h) = d.size;
        if i == 5 && d.lenses.is_empty() {
            d.lens_serial += 1;
            d.lenses.push(Lens::new(w, h, d.lens_serial));
            d.chosen = 0;
        }
        if !d.visible(i) {
            let pos = geometry::initial_position(i, d);
            d.frames[i].pos.get_or_insert(pos);
            d.frames[i].closing = None;
            d.animate(i, true, false, cx);
        }
        d.bring(i);
        d.focus_next = true;
        self.tip(format!("{}  ·  {}", tr(NAMES[i]), tr(TIPS[i])));
        cx.notify();
    }

    pub(super) fn replay(&mut self, cx: &mut Context<Self>) {
        self.desk.dismiss();
        if let Some(i) = self.desk.front() {
            self.desk.animate(i, true, true, cx);
        } else {
            self.launch(0, cx)
        }
        self.tip(format!(
            "{}  ·  {}",
            tr("Opening"),
            tr(["Light Trail", "Spring Flip"][self.desk.motion.open])
        ));
        cx.notify()
    }

    pub(super) fn command(&mut self, i: usize, cmd: usize, cx: &mut Context<Self>) {
        let d = &mut self.desk;
        if !d.visible(i) {
            return;
        }
        d.dismiss();
        d.release_pointer();
        let active = d.front() == Some(i);
        if cmd == 1 {
            d.bring(i);
            let frame = &mut d.frames[i];
            frame.opening.finish();
            frame.max = !frame.max;
        } else {
            // Leave the retreating frame in the paint stack until its last frame.
            // It is no longer a focus or Escape target.
            d.frames[i].closing = Some(cmd);
            d.animate(i, false, false, cx);
        }
        d.focus_next = active || cmd == 1;
        cx.notify()
    }

    pub(super) fn settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let d = &mut self.desk;
        for (i, f) in d.frames.iter_mut().enumerate() {
            if cx.reduce_motion() {
                f.opening.finish()
            }
            if !f.opening.running()
                && let Some(cmd) = f.closing.take()
            {
                d.stack.retain(|&id| id != i);
                // A minimized app keeps its size, scroll offset, maximization and state.
                if cmd == 2 {
                    *f = Frame::default();
                    if i == 5 {
                        d.chart = false;
                    }
                }
            }
        }
        if std::mem::take(&mut d.focus_next) {
            if let Some(i) = d.front() {
                window.focus(&d.focus[i], cx)
            } else {
                window.blur(cx)
            }
        }
    }
    pub(super) fn switch(&mut self, what: Target, cx: &mut Context<Self>) {
        let d = &mut self.desk;
        d.dismiss();
        if !matches!(what, Target::Accent(_)) {
            d.last_target = what
        }
        // Initiate audio directly in the user event, before deferring the visual change.
        let cue = match what {
            Target::Theme if cx.theme().is_dark() => Cue::Light,
            Target::Theme => Cue::Dark,
            Target::Surface if VitraTheme::current(cx).glass_enabled() => Cue::Flat,
            Target::Surface => Cue::Glass,
            Target::Accent(_) => Cue::Accent,
        };
        d.cue(cue);
        if cx.reduce_motion() {
            self.apply_switch(what, cx)
        } else {
            d.pending = Some(what);
            cx.notify()
        }
    }

    pub(super) fn apply_switch(&mut self, what: Target, cx: &mut Context<Self>) {
        let dark = cx.theme().is_dark();
        let mut theme = VitraTheme::current(cx);
        let mut palette = Palette::current(cx);
        let mut mode = Theme::global(cx).mode;
        let (index, label) = match what {
            Target::Theme => {
                mode = if dark {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
                };
                (0, if dark { "Light" } else { "Dark" })
            }
            Target::Surface => {
                theme.surface = if theme.glass_enabled() {
                    SurfaceStyle::Flat
                } else {
                    SurfaceStyle::Glass
                };
                (
                    1,
                    if theme.glass_enabled() {
                        "Glass"
                    } else {
                        "Flat"
                    },
                )
            }
            Target::Accent(i) => {
                self.desk.accent = i;
                let c = i;
                palette.accent = Some(((c >> 16) as u8, (c >> 8) as u8, c as u8));
                (2, "Accent")
            }
        };
        theme.apply_with(mode, palette, cx);
        let d = &mut self.desk;
        let m = &mut d.motion;
        let msg = if cx.reduce_motion() {
            format!("{}  ·  {}", tr(label), tr("Reduced motion"))
        } else {
            m.start(index, index == 0 && !dark, d.size);
            format!(
                "{}  ·  {}  ·  {}",
                tr(label),
                tr(FX[m.fx]),
                tr(PLAY[m.play])
            )
        };
        let msg = if m.play == 2 && !cx.reduce_motion() {
            format!(
                "{} — {}",
                msg,
                tr("Background, windows and toolbars change in sequence.")
            )
        } else {
            msg
        };
        self.tip(msg);
        cx.notify();
    }

    pub(super) fn toggle_sound(&mut self, cx: &mut Context<Self>) {
        self.desk.sound = !self.desk.sound;
        if self.desk.sound {
            sound::play(Cue::Enable)
        } else {
            sound::stop()
        }
        self.tip(tr(if self.desk.sound {
            "Sound on"
        } else {
            "Sound off"
        }));
        cx.notify()
    }
}
