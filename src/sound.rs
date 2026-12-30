//! Their voices. Nothing is recorded or stored: each sound is worked out in a few milliseconds when it's needed.
use std::f32::consts::TAU;
use std::sync::Mutex;
use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Say { Hello, Giggle, Laugh, Yawn, Boing, Hmph, Love, Pop, Whee, Ouch, Boo, Munch, Chime, Tada, Snore, Woof, Ribbit, Roar, Quack }
const RATE: f32 = 22050.0;

/// One tone: when, how long, from how high to how high, how loud, and how much it trembles.
fn tone(out: &mut Vec<f32>, at: f32, long: f32, from: f32, to: f32, loud: f32, shake: f32) {
    let (start, n) = ((at * RATE) as usize, (long * RATE) as usize);
    if out.len() < start + n { out.resize(start + n, 0.0) }
    let mut ph = 0.0f32;
    for i in 0..n {
        let q = i as f32 / n as f32;
        ph += (from + (to - from) * q) * (1.0 + shake * (q * long * 6.5 * TAU).sin()) / RATE;
        let a = (q * long / 0.012).min(1.0) * ((1.0 - q) * 3.0).min(1.0);
        let v = (ph * TAU).sin() + 0.34 * (ph * 2.0 * TAU).sin() + 0.12 * (ph * 3.0 * TAU).sin();
        out[start + i] += v * a * loud * 0.6;
    }
}
fn hiss(out: &mut Vec<f32>, at: f32, long: f32, loud: f32, soft: f32) {
    let (start, n) = ((at * RATE) as usize, (long * RATE) as usize);
    if out.len() < start + n { out.resize(start + n, 0.0) }
    let (mut r, mut v) = (0x2545F491u32, 0.0f32);
    for i in 0..n { r ^= r << 13; r ^= r >> 17; r ^= r << 5; v += ((r as f32 / u32::MAX as f32) * 2.0 - 1.0 - v) * soft; let q = i as f32 / n as f32; out[start + i] += v * (std::f32::consts::PI * q).sin() * loud }
}
fn wave(what: Say, girl: bool) -> Vec<f32> {
    let k = if girl { 1.0 } else { 0.68 };
    let mut o = vec![];
    match what {
        Say::Hello => { tone(&mut o, 0.0, 0.13, 520.0 * k, 700.0 * k, 0.8, 0.0); tone(&mut o, 0.15, 0.22, 880.0 * k, 780.0 * k, 0.8, 0.03) }
        Say::Giggle => for i in 0..5 { let f = (900.0 - 55.0 * i as f32) * k; tone(&mut o, i as f32 * 0.115, 0.085, f * 0.85, f * 1.1, 0.75 - 0.08 * i as f32, 0.0) },
        Say::Laugh => for i in 0..9 { let f = (820.0 - 38.0 * i as f32) * k; tone(&mut o, i as f32 * 0.15, 0.11, f, f * 0.82, 0.95 - 0.07 * i as f32, 0.0); hiss(&mut o, i as f32 * 0.15 + 0.1, 0.05, 0.1, 0.6) },
        Say::Yawn => { tone(&mut o, 0.0, 0.45, 420.0 * k, 640.0 * k, 0.5, 0.01); tone(&mut o, 0.42, 0.75, 640.0 * k, 300.0 * k, 0.5, 0.015) }
        Say::Boing => { tone(&mut o, 0.0, 0.32, 240.0 * k, 620.0 * k, 0.7, 0.16) }
        Say::Hmph => { tone(&mut o, 0.0, 0.1, 380.0 * k, 430.0 * k, 0.8, 0.0); tone(&mut o, 0.13, 0.26, 420.0 * k, 250.0 * k, 0.95, 0.0); hiss(&mut o, 0.1, 0.12, 0.25, 0.5) }
        Say::Love => { tone(&mut o, 0.0, 0.2, 660.0 * k, 740.0 * k, 0.55, 0.02); tone(&mut o, 0.18, 0.42, 740.0 * k, 990.0 * k, 0.55, 0.03) }
        Say::Pop => tone(&mut o, 0.0, 0.07, 500.0 * k, 1100.0 * k, 0.7, 0.0),
        Say::Whee => tone(&mut o, 0.0, 0.75, 480.0 * k, 1250.0 * k, 0.65, 0.05),
        Say::Ouch => { hiss(&mut o, 0.0, 0.09, 0.9, 0.12); tone(&mut o, 0.05, 0.2, 760.0 * k, 480.0 * k, 0.8, 0.0) }
        Say::Boo => tone(&mut o, 0.0, 0.42, 330.0 * k, 300.0 * k, 1.0, 0.05),
        Say::Munch => for i in 0..4 { hiss(&mut o, i as f32 * 0.24, 0.09, 0.55, 0.45) },
        Say::Chime => for (i, f) in [784.0, 988.0, 1175.0].into_iter().enumerate() { tone(&mut o, i as f32 * 0.19, 0.5, f, f, 0.5, 0.0) },
        Say::Tada => for (at, long, f) in [(0.0, 0.12, 523.0), (0.13, 0.12, 659.0), (0.26, 0.5, 784.0), (0.26, 0.5, 1047.0)] { tone(&mut o, at, long, f, f, 0.45, 0.01) },
        Say::Woof => for i in 0..2 { let a = i as f32 * 0.22; tone(&mut o, a, 0.13, 430.0 * k, 250.0 * k, 0.9, 0.0); hiss(&mut o, a, 0.09, 0.4, 0.3) },
        Say::Ribbit => for i in 0..2 { tone(&mut o, i as f32 * 0.2, 0.15, (300.0 + 120.0 * i as f32) * k, (380.0 + 160.0 * i as f32) * k, 0.8, 0.3) },
        Say::Roar => { tone(&mut o, 0.0, 0.6, 260.0 * k, 190.0 * k, 0.8, 0.14); hiss(&mut o, 0.0, 0.6, 0.35, 0.2) }
        Say::Quack => for i in 0..2 { tone(&mut o, i as f32 * 0.2, 0.14, 620.0 * k, 470.0 * k, 0.8, 0.2); hiss(&mut o, i as f32 * 0.2, 0.12, 0.3, 0.7) },
        Say::Snore => { hiss(&mut o, 0.0, 0.8, 0.5, 0.05); tone(&mut o, 0.95, 0.6, 520.0 * k, 390.0 * k, 0.14, 0.02) }
    }
    o
}
/// As the file that Windows can play from memory.
pub fn file(what: Say, girl: bool, loud: f32) -> Vec<u8> {
    let all = wave(what, girl);
    let n = (all.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + n as usize);
    b.extend(b"RIFF"); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend(1u16.to_le_bytes());
    b.extend((RATE as u32).to_le_bytes()); b.extend((RATE as u32 * 2).to_le_bytes()); b.extend(2u16.to_le_bytes()); b.extend(16u16.to_le_bytes()); b.extend(b"data"); b.extend(n.to_le_bytes());
    for v in all { b.extend(((v * loud).clamp(-1.0, 1.0) * 30000.0).to_le_bytes_i16()) }
    b
}
trait Small { fn to_le_bytes_i16(self) -> [u8; 2]; }
impl Small for f32 { fn to_le_bytes_i16(self) -> [u8; 2] { (self as i16).to_le_bytes() } }

/// The one that's playing: Windows reads it from here until it's over.
static NOW: Mutex<Vec<u8>> = Mutex::new(Vec::new());
pub fn play(what: Say, girl: bool, volume: i32) {
    // Loudness is felt in steps, so half on the slider is a quarter.
    let v = (volume as f32 / 100.0).powi(2);
    if v <= 0.0 { return }
    let new = file(what, girl, v);
    let Ok(mut now) = NOW.lock() else { return };
    unsafe {
        // The old one has to stop before its memory goes.
        let _ = PlaySoundW(PCWSTR::null(), None, Default::default());
        *now = new;
        let _ = PlaySoundW(PCWSTR(now.as_ptr() as _), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_sound_is_short_and_not_too_loud() {
        for w in [Say::Hello, Say::Giggle, Say::Laugh, Say::Yawn, Say::Boing, Say::Hmph, Say::Love, Say::Pop, Say::Whee, Say::Ouch, Say::Boo, Say::Munch, Say::Chime, Say::Tada, Say::Snore, Say::Woof, Say::Ribbit, Say::Roar, Say::Quack] { for g in [true, false] {
            let v = wave(w, g);
            let top = v.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            assert!(v.len() as f32 / RATE < 2.0 && top > 0.05 && top < 1.3, "{w:?} {top}");
            assert!(v.last().unwrap().abs() < 0.05, "{w:?} ends with a click");
        } }
    }
}
