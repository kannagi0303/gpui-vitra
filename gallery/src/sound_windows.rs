use super::{Cue, RATE, synth};
use std::{ffi::c_void, ptr, sync::Mutex};

const SND_ASYNC: u32 = 0x0001;
const SND_NODEFAULT: u32 = 0x0002;
const SND_MEMORY: u32 = 0x0004;

#[link(name = "winmm")]
unsafe extern "system" {
    fn PlaySoundW(sound: *const u16, module: *mut c_void, flags: u32) -> i32;
}

fn wave(cue: Cue) -> Box<[u8]> {
    let samples = synth(cue);
    let bytes = samples.len() as u32 * 2;
    let mut wav = Vec::with_capacity(44 + bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&bytes.to_le_bytes());
    for sample in samples {
        let pcm = (sample.clamp(-1., 1.) * i16::MAX as f32).round() as i16;
        wav.extend_from_slice(&pcm.to_le_bytes());
    }
    wav.into_boxed_slice()
}

pub(super) fn play(cue: Cue) {
    static WAVES: Mutex<Vec<(Cue, Box<[u8]>)>> = Mutex::new(Vec::new());
    let Ok(mut waves) = WAVES.lock() else { return };
    let index = waves
        .iter()
        .position(|(key, _)| *key == cue)
        .unwrap_or_else(|| {
            waves.push((cue, wave(cue)));
            waves.len() - 1
        });
    // SAFETY: SND_MEMORY reads WAV bytes. Each immutable allocation lives for
    // the process lifetime, including when a new cue interrupts playback.
    unsafe {
        PlaySoundW(
            waves[index].1.as_ptr().cast(),
            ptr::null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

pub(super) fn stop() {
    // SAFETY: a null sound requests cancellation of the active PlaySound cue.
    unsafe {
        PlaySoundW(ptr::null(), ptr::null_mut(), 0);
    }
}
