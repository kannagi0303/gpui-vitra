//! Short, locally synthesized UI sounds shared by the native and Web galleries.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cue {
    Open,
    Close,
    Light,
    Dark,
    Glass,
    Flat,
    Accent,
    Enable,
}

pub(super) fn play(cue: Cue) {
    platform::play(cue);
}

pub(super) fn stop() {
    platform::stop();
}

#[cfg(any(windows, target_arch = "wasm32"))]
const RATE: u32 = 44_100;

#[cfg(any(windows, target_arch = "wasm32"))]
fn synth(cue: Cue) -> Vec<f32> {
    use std::f32::consts::TAU;

    // Frequencies in Hz, separation and total length in ms. The two window
    // gestures share a perfect fifth, played in opposite directions.
    let (first, second, delay, length, gain) = match cue {
        Cue::Open => (587.33, 880., 54, 226, 0.055),
        Cue::Close => (880., 587.33, 43, 184, 0.047),
        Cue::Light => (739.99, 987.77, 35, 175, 0.044),
        Cue::Dark => (659.25, 493.88, 35, 175, 0.046),
        Cue::Glass => (783.99, 1174.66, 28, 160, 0.039),
        Cue::Flat => (587.33, 440., 26, 130, 0.041),
        Cue::Accent => (659.25, 830.61, 20, 115, 0.034),
        Cue::Enable => (659.25, 987.77, 63, 240, 0.051),
    };
    let frames = |ms: u32| (ms * RATE / 1000) as usize;
    let mut output = vec![0.; frames(length)];
    for (offset, hz, level) in [(0, first, gain), (frames(delay), second, gain * 0.72)] {
        let samples = &mut output[offset..];
        let end = (samples.len() - 1) as f32 / RATE as f32;
        for (index, sample) in samples.iter_mut().enumerate() {
            let t = index as f32 / RATE as f32;
            let phase = TAU * hz * t;
            // Rounded attack and release at zero amplitude avoid an audible
            // click. Slightly inharmonic partials die away before the body.
            let edge = (t / 0.005).min((end - t) / 0.012).min(1.);
            let envelope = edge * edge * (3. - 2. * edge) * (-4.6 * t / end).exp();
            let shimmer = (phase * 2.013).sin() * 0.19 + (phase * 3.27).sin() * 0.065;
            *sample += level * envelope * (phase.sin() + shimmer * (-38. * t).exp());
        }
    }
    output
}

#[cfg(windows)]
#[path = "sound_windows.rs"]
mod platform;

#[cfg(all(not(windows), not(target_arch = "wasm32")))]
mod platform {
    pub(super) fn play(_: super::Cue) {}
    pub(super) fn stop() {}
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::{Cue, RATE, synth};
    use std::cell::RefCell;
    use wasm_bindgen::{JsValue, closure::Closure};
    use web_sys::{
        AudioBuffer, AudioContext, AudioContextState, AudioScheduledSourceNode, GainNode,
    };

    thread_local! {
        static PLAYER: RefCell<Option<Player>> = const { RefCell::new(None) };
        static IGNORE_REJECTION: Closure<dyn FnMut(JsValue)> = Closure::new(|_: JsValue| {});
    }

    struct Player {
        context: AudioContext,
        buffers: Vec<(Cue, AudioBuffer)>,
        current: Option<(AudioScheduledSourceNode, GainNode)>,
    }

    impl Player {
        fn buffer(&mut self, cue: Cue) -> Result<AudioBuffer, JsValue> {
            if let Some((_, buffer)) = self.buffers.iter().find(|(key, _)| *key == cue) {
                return Ok(buffer.clone());
            }
            let pcm = synth(cue);
            let buffer = self
                .context
                .create_buffer(1, pcm.len() as u32, RATE as f32)?;
            buffer.copy_to_channel(&pcm, 0)?;
            self.buffers.push((cue, buffer.clone()));
            Ok(buffer)
        }

        fn stop(&mut self) {
            let Some((source, gain)) = self.current.take() else {
                return;
            };
            // A new gesture replaces the old one, with only a short fade
            // overlapping. Never queue multiple voices on a suspended clock.
            let now = self.context.current_time();
            if self.context.state() == AudioContextState::Running
                && gain
                    .gain()
                    .set_value_at_time(1., now)
                    .and_then(|volume| volume.linear_ramp_to_value_at_time(0., now + 0.009))
                    .is_ok()
            {
                let _ = source.stop_with_when(now + 0.009);
            } else {
                let _ = source.stop();
            }
        }

        fn play(&mut self, cue: Cue) -> Result<(), JsValue> {
            self.stop();
            if self.context.state() != AudioContextState::Running {
                let resume = self.context.resume()?;
                IGNORE_REJECTION.with(|ignore| {
                    let _ = resume.catch(ignore);
                });
            }
            let buffer = self.buffer(cue)?;
            let source = self.context.create_buffer_source()?;
            source.set_buffer(Some(&buffer));
            let gain = self.context.create_gain()?;
            source.connect_with_audio_node(&gain)?;
            gain.connect_with_audio_node(&self.context.destination())?;
            source.start()?;
            self.current = Some((source.into(), gain));
            Ok(())
        }
    }

    pub(super) fn play(cue: Cue) {
        // Create/resume and schedule synchronously in the input callback.
        // Never unlock audio from loading, a timer or an animation frame.
        let Some(window) = web_sys::window() else {
            return;
        };
        let activation = window.navigator().user_activation();
        if activation.is_null() || activation.is_undefined() || !activation.is_active() {
            return;
        }
        PLAYER.with_borrow_mut(|player| {
            if player
                .as_ref()
                .is_none_or(|p| p.context.state() == AudioContextState::Closed)
            {
                *player = AudioContext::new().ok().map(|context| Player {
                    context,
                    buffers: Vec::new(),
                    current: None,
                });
            }
            if let Some(player) = player {
                let _ = player.play(cue);
            }
        });
    }

    pub(super) fn stop() {
        PLAYER.with_borrow_mut(|player| {
            if let Some(player) = player {
                player.stop();
            }
        });
    }
}
