//! Listens for laughter, talking, singing, clapping, a sigh and noise, only while you've turned it on. It keeps a few numbers for every
//! hundredth of a second, how loud and how high it was, and forgets them after four. No words, no recording, and nothing leaves this PC.
//! How loud a microphone is differs a lot, so nearly everything is compared with how quiet the room is.
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Duration;
use windows::core::{Result, HSTRING, PCWSTR};
use windows::Win32::Devices::FunctionDiscovery::{PKEY_Device_EnumeratorName, PKEY_Device_FriendlyName};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::*;

pub static ON: AtomicBool = AtomicBool::new(false);
/// One more every time.
pub static LAUGHS: AtomicU32 = AtomicU32::new(0);
pub static CLAPS: AtomicU32 = AtomicU32::new(0);
pub static SHOUTS: AtomicU32 = AtomicU32::new(0);
pub static SIGHS: AtomicU32 = AtomicU32::new(0);
pub static TALK: AtomicBool = AtomicBool::new(false);
pub static HUM: AtomicBool = AtomicBool::new(false);
/// 0 off, 1 listening, 2 no microphone or not allowed, 3 a Bluetooth one, whose music would sound bad if it listened too, 4 it's there, but completely silent.
pub static STATE: AtomicU8 = AtomicU8::new(0);
/// How loud it is now, from 0 to 1000, for the settings.
pub static LEVEL: AtomicU32 = AtomicU32::new(0);
static ALIVE: AtomicBool = AtomicBool::new(false);
/// Which microphone you want ("" is the one Windows uses), one more for every time you chose, and all there are: what Windows calls them, and their names.
static WANT: Mutex<String> = Mutex::new(String::new());
static CHOSEN: AtomicU32 = AtomicU32::new(0);
pub static MICS: Mutex<Vec<(String, String)>> = Mutex::new(vec![]);

#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub struct Heard { pub laugh: bool, pub clap: bool, pub shout: bool, pub sigh: bool, pub talk: bool, pub hum: bool }
/// Hundredths of a second that it remembers.
const KEEP: usize = 400;
/// How long it has to go on to be a laugh.
const LAUGH: usize = 120;
/// And how much like one it has to be.
const ENOUGH: f32 = 2.7;
/// For how high a voice is: this many samples a second are enough, and this many are looked at.
const SLOW: u32 = 4000;
const LOOK: usize = 200;
/// Works out what a sound is from how its loudness goes up and down, and whether it has a note.
pub struct Ear { step: usize, n: usize, sum: f32, cross: u32, last: f32, loud: Vec<f32>, rough: Vec<f32>, tone: Vec<f32>, floor: f32, quiet: [usize; 4], talk: f32, hum: f32, claps: Vec<usize>,
    skip: usize, k: usize, mean: f32, slow: Vec<f32>, note: f32, age: usize, usual: f32, sung: f32 }
impl Ear {
    pub fn new(rate: u32) -> Self { Ear { step: (rate / 100).max(1) as usize, n: 0, sum: 0.0, cross: 0, last: 0.0, loud: vec![], rough: vec![], tone: vec![], floor: -60.0, quiet: [0; 4], talk: 0.0, hum: 0.0, claps: vec![], skip: (rate / SLOW).max(1) as usize, k: 0, mean: 0.0, slow: vec![], note: 0.0, age: 0, usual: -26.0, sung: 0.0 } }
    pub fn feed(&mut self, v: f32) -> Option<Heard> {
        self.sum += v * v;
        if (v > 0.0) != (self.last > 0.0) { self.cross += 1 }
        self.last = v;
        self.n += 1;
        self.mean += v;
        self.k += 1;
        if self.k == self.skip { if self.slow.len() == LOOK { self.slow.remove(0); } self.slow.push(self.mean / self.skip as f32); (self.k, self.mean) = (0, 0.0) }
        if self.n < self.step { return None }
        let db = 10.0 * (self.sum / self.n as f32 + 1e-9).log10();
        // How often it crosses the middle: a voice seldom, a hiss often.
        let rough = self.cross as f32 / self.n as f32;
        (self.n, self.sum, self.cross) = (0, 0.0, 0);
        for v in [&mut self.loud, &mut self.rough, &mut self.tone] { if v.len() == KEEP { v.remove(0); } }
        self.age += 1;
        self.loud.push(db);
        self.rough.push(rough);
        // How loud the room is when nothing happens: down fast, up slowly.
        self.floor += if db < self.floor { (db - self.floor) * 0.1 } else { 0.012 };
        // Twenty-five times a second, and only for something that can be heard: which note it is.
        if self.age % 4 == 0 { self.note = if db > self.floor + 9.0 { self.pitch() } else { 0.0 } }
        self.tone.push(self.note);
        for q in &mut self.quiet { *q = q.saturating_sub(1) }
        Some(self.what())
    }
    /// The note of the last twentieth of a second in half tones, or 0 if it has none.
    fn pitch(&self) -> f32 {
        let s = &self.slow;
        if s.len() < LOOK { return 0.0 }
        let m = s.iter().sum::<f32>() / LOOK as f32;
        let v: Vec<f32> = s.iter().map(|x| x - m).collect();
        // From 80 to 660 times a second.
        let same = |k: usize| { let (mut a, mut b, mut c) = (0.0, 1e-12, 1e-12); for i in 0..LOOK - 50 { a += v[i] * v[i + k]; b += v[i] * v[i]; c += v[i + k] * v[i + k] } a / (b * c).sqrt() };
        let all: Vec<f32> = (5..=50).map(same).collect();
        let top = all.iter().fold(0.0f32, |a, b| a.max(*b));
        if top < 0.80 { return 0.0 }
        // The first high place, or it would take a note an octave lower.
        let Some(i) = (1..all.len() - 1).find(|&i| all[i] > top * 0.93 && all[i] >= all[i - 1] && all[i] >= all[i + 1]) else { return 0.0 };
        let (a, b, c) = (all[i - 1], all[i], all[i + 1]);
        let at = i as f32 + 5.0 + if (a - 2.0 * b + c).abs() > 1e-6 { 0.5 * (a - c) / (a - 2.0 * b + c) } else { 0.0 };
        12.0 * (SLOW as f32 / at / 55.0).log2()
    }
    fn what(&mut self) -> Heard {
        let mut h = Heard::default();
        let l = &self.loud;
        let n = l.len();
        if n < 60 { return h }
        let now = l[n - 1];
        let voice = now > self.floor + 11.0 && now > -72.0;
        self.talk += (if voice { 1.0 } else { 0.0 } - self.talk) * 0.014;
        // A note that's held for a while. Talking goes up and down all the time.
        let held = n > 24 && self.note > 0.0 && { let t = &self.tone[n - 20..]; let (a, z) = t.iter().fold((99.0f32, 0.0f32), |(a, z), v| (a.min(*v), z.max(*v))); a > 0.0 && z - a < 1.5 };
        self.hum += (if held { 1.0 } else { 0.0 } - self.hum) * 0.008;
        h.hum = self.hum > if HUM.load(Relaxed) { 0.24 } else { 0.42 };
        // Typing and a fan have no notes, a voice does.
        self.sung += (if self.note > 0.0 { 1.0 } else { 0.0 } - self.sung) * 0.01;
        h.talk = self.talk > 0.22 && self.sung > 0.1 && !h.hum;
        // Exactly two claps, then silence: typing goes on. One: from quiet to very loud at once, rough, and over right away.
        let at = n - 12;
        let before = l[at - 12..at - 2].iter().sum::<f32>() / 10.0;
        let after = l[at + 7..].iter().sum::<f32>() / 5.0;
        if self.quiet[1] == 0 && l[at] > before + 20.0 && l[at] > self.floor + 24.0 && l[at] > -48.0 && after < l[at] - 11.0 && self.rough[at] > 0.045 && l[at] >= l[at - 1] {
            self.claps.push(0);
            self.quiet[1] = 8;
        }
        for c in &mut self.claps { *c += 1 }
        self.claps.retain(|c| *c < 130);
        if let [.., a, b] = self.claps[..] { if b == 45 && (15..80).contains(&(a - b)) && self.claps.len() == 2 && self.talk < 0.3 { h.clap = true; self.claps.clear() } }
        // Much louder than you usually talk, for most of half a second.
        if voice { self.usual += (now - self.usual) * 0.002 }
        let loud = (self.usual + 15.0).max(self.floor + 30.0).min(-12.0);
        if self.quiet[2] == 0 && l[n - 50..].iter().filter(|v| **v > loud).count() > 24 { h.shout = true; self.quiet[2] = 600 }
        // Looked at ten times a second, that's soon enough.
        if self.quiet[0] == 0 && n >= LAUGH { h.laugh = self.laughs(); self.quiet[0] = if h.laugh { 400 } else { 10 } }
        if self.quiet[3] == 0 { h.sigh = self.sighs(); if h.sigh { self.quiet[3] = 1000 } }
        h
    }
    /// Ha-ha-ha: the same short sound again and again, three to ten times a second, and much quieter in between. What counts how much was
    /// worked out from real people who laugh, talk, cough, clap and type.
    fn laughs(&self) -> bool {
        let from = self.loud.len() - LAUGH;
        let (l, tone, rough) = (&self.loud[from..], &self.tone[from..], &self.rough[from..]);
        let top = l.iter().fold(-99.0f32, |a, b| a.max(*b));
        if top < self.floor + 14.0 { return false }
        let v: Vec<f32> = l.iter().map(|x| x.max(top - 28.0)).collect();
        let mean = v.iter().sum::<f32>() / LAUGH as f32;
        let all: f32 = v.iter().map(|x| (x - mean).powi(2)).sum();
        // Too even: a hum, or a fan.
        if all / (LAUGH as f32) < 9.0 { return false }
        // The bursts: tops with a dip on both sides.
        let g: Vec<f32> = (0..LAUGH).map(|i| { let p = &v[i.saturating_sub(1)..(i + 2).min(LAUGH)]; p.iter().sum::<f32>() / p.len() as f32 }).collect();
        let (mut tops, mut low, mut up) = (vec![], g[0], None);
        for i in 1..LAUGH {
            match up {
                None => { low = low.min(g[i]); if g[i] > low + 5.0 { up = Some(i) } }
                Some(c) if g[i] > g[c] => up = Some(i),
                Some(c) if g[i] < g[c] - 5.0 => { if g[c] > top - 15.0 { tops.push(c) } up = None; low = g[i] }
                _ => {}
            }
        }
        if tops.len() < 3 { return false }
        let gaps: Vec<f32> = tops.windows(2).map(|w| (w[1] - w[0]) as f32).collect();
        let far = gaps.iter().sum::<f32>() / gaps.len() as f32;
        let uneven = (gaps.iter().map(|x| (x - far).powi(2)).sum::<f32>() / gaps.len() as f32).sqrt() / far;
        let deep = tops.windows(2).map(|w| g[w[0]] - g[w[0]..w[1]].iter().fold(99.0f32, |a, b| a.min(*b))).sum::<f32>() / gaps.len() as f32;
        if uneven >= 0.5 || !(10.0..=36.0).contains(&far) || deep <= 7.0 { return false }
        // How well it repeats: after one burst, after two, and in the middle between, where it shouldn't.
        let same = |k: usize| v.iter().zip(&v[k..]).map(|(a, b)| (a - mean) * (b - mean)).sum::<f32>() / all * LAUGH as f32 / (LAUGH - k) as f32;
        let Some((k, one)) = (12..34).map(|k| (k, same(k))).max_by(|a, b| a.1.total_cmp(&b.1)) else { return false };
        let loud = |i: &usize| l[*i] > top - 15.0;
        let (on, off): (Vec<usize>, Vec<usize>) = (0..LAUGH).partition(loud);
        let voiced = on.iter().filter(|&&i| tone[i] > 0.0).count() as f32 / on.len().max(1) as f32;
        let hiss = off.iter().map(|&i| rough[i]).sum::<f32>() / off.len().max(1) as f32;
        let mut notes: Vec<f32> = tone.iter().copied().filter(|t| *t > 0.0).collect();
        notes.sort_by(f32::total_cmp);
        let high = if notes.len() > 8 { 1.852 * notes[notes.len() / 2] / 10.0 - 5.24 } else { 0.0 };
        let sum = 0.984 + 5.6 * one + 0.764 * same(2 * k) - 0.418 * same(k / 2) - 0.027 * tops.len() as f32 - 4.323 * uneven + 0.045 * far - 0.186 * voiced + high - 1.488 * hiss - 0.11 * deep;
        sum > ENOUGH
    }
    /// One long breath out, by itself: silence, then it swells and slowly fades, then silence again.
    fn sighs(&self) -> bool {
        let (l, n, over) = (&self.loud, self.loud.len(), self.floor + 8.0);
        if n < 330 || l[n - 45..].iter().any(|v| *v > over) { return false }
        let Some(end) = (n - 60..n - 45).rev().find(|&i| l[i] >= over) else { return false };
        let g: Vec<f32> = (n - 330..=end).map(|i| l[i - (i - (n - 330)).min(4)..=i + 4].iter().sum::<f32>() / ((i - (n - 330)).min(4) + 5) as f32).collect();
        let z = g.len() - 1;
        let a = (0..z).rev().find(|&i| g[i] <= self.floor + 6.0).unwrap_or(0);
        if a < 60 || !(55..=260).contains(&(z - a)) || g[a - 60..a - 4].iter().any(|v| *v > self.floor + 7.0) { return false }
        let e = &g[a..];
        let Some(p) = (0..e.len()).max_by(|&i, &j| e[i].total_cmp(&e[j])) else { return false };
        if e[p] < self.floor + 10.0 || p as f32 > (z - a) as f32 * 0.6 { return false }
        // Up to its top it only rises, after that it only falls, and never at once.
        let (up, down): (f32, f32) = (e[..=p].windows(2).map(|w| (w[0] - w[1]).max(0.0)).sum(), e[p..].windows(2).map(|w| (w[1] - w[0]).max(0.0)).sum());
        up <= 4.0 && down <= 5.0 && e.windows(2).all(|w| (w[1] - w[0]).abs() <= 3.2)
    }
}

pub fn start() {
    ON.store(true, Relaxed);
    if ALIVE.swap(true, Relaxed) { return }
    let _ = std::thread::Builder::new().name("ear".into()).stack_size(256 * 1024).spawn(|| unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        while ON.load(Relaxed) {
            let now = CHOSEN.load(Relaxed);
            if listen(now).is_err() { STATE.store(2, Relaxed) }
            TALK.store(false, Relaxed);
            HUM.store(false, Relaxed);
            LEVEL.store(0, Relaxed);
            // Another one may be plugged in meanwhile.
            for _ in 0..20 { if ON.load(Relaxed) && CHOSEN.load(Relaxed) == now { std::thread::sleep(Duration::from_millis(200)) } }
        }
        STATE.store(0, Relaxed);
        ALIVE.store(false, Relaxed);
        CoUninitialize();
    });
}
pub fn stop() { ON.store(false, Relaxed) }
/// Listens to this microphone from now on. "" is the one Windows uses.
pub fn choose(id: &str) {
    let mut w = WANT.lock().unwrap();
    if *w != id { *w = id.into(); CHOSEN.fetch_add(1, Relaxed); }
}
/// Finds out which microphones there are. It can take a moment, so it's done on the side.
pub fn look() {
    std::thread::spawn(|| unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let all = || -> Result<Vec<(String, String)>> {
            let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let c = all.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
            Ok((0..c.GetCount()?).filter_map(|i| { let d = c.Item(i).ok()?; Some((name_of(&d)?, word(&d, &PKEY_Device_FriendlyName)?)) }).collect())
        };
        if let Ok(v) = all() { *MICS.lock().unwrap() = v }
        CoUninitialize();
    });
}
unsafe fn name_of(d: &IMMDevice) -> Option<String> { let s = d.GetId().ok()?; let t = s.to_string().ok(); CoTaskMemFree(Some(s.0 as _)); t }
unsafe fn word(d: &IMMDevice, k: &PROPERTYKEY) -> Option<String> {
    let v = d.OpenPropertyStore(STGM_READ).ok()?.GetValue(k).ok()?;
    let s = PropVariantToStringAlloc(&v).ok()?;
    let t = s.to_string().ok();
    CoTaskMemFree(Some(s.0 as _));
    t
}
/// The one you chose if it's plugged in. Otherwise the one Windows uses, or, if that's a Bluetooth one, any other.
unsafe fn mic(all: &IMMDeviceEnumerator) -> Result<Option<IMMDevice>> {
    let want = WANT.lock().unwrap().clone();
    if !want.is_empty() {
        if let Ok(d) = all.GetDevice(PCWSTR(HSTRING::from(&want).as_ptr())) { if d.GetState() == Ok(DEVICE_STATE_ACTIVE) { return Ok(Some(d)) } }
    }
    let blue = |d: &IMMDevice| word(d, &PKEY_Device_EnumeratorName).is_some_and(|s| s.to_ascii_uppercase().starts_with("BTH"));
    let d = all.GetDefaultAudioEndpoint(eCapture, eConsole)?;
    if !blue(&d) { return Ok(Some(d)) }
    let c = all.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
    Ok((0..c.GetCount()?).filter_map(|i| c.Item(i).ok()).find(|d| !blue(d)))
}
unsafe fn listen(chosen: u32) -> Result<()> {
    let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let Some(from) = mic(&all)? else { STATE.store(3, Relaxed); return Ok(()) };
    let me = name_of(&from);
    let client: IAudioClient = from.Activate(CLSCTX_ALL, None)?;
    let f = client.GetMixFormat()?;
    let (rate, wide, bits) = ((*f).nSamplesPerSec, (*f).nChannels as usize, (*f).wBitsPerSample);
    let r = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 3_000_000, 0, f, None);
    CoTaskMemFree(Some(f as _));
    r?;
    if bits != 32 || wide == 0 { return Err(windows::Win32::Foundation::E_NOTIMPL.into()) }
    let from: IAudioCaptureClient = client.GetService()?;
    client.Start()?;
    STATE.store(1, Relaxed);
    // Every third sample or so is enough for all of this, and costs less.
    let skip = (rate / 16000).max(1) as usize;
    let (mut ear, mut k, mut dead, mut turn) = (Ear::new(rate / skip as u32), 0, 0u32, 0u32);
    // Some have your voice on the second channel only, so it's the loudest one that counts.
    let (mut power, mut side) = ([0.0f32; 8], 0);
    while ON.load(Relaxed) && CHOSEN.load(Relaxed) == chosen {
        std::thread::sleep(Duration::from_millis(100));
        let mut top = -99.0f32;
        while from.GetNextPacketSize()? > 0 {
            let (mut data, mut n, mut flags) = (std::ptr::null_mut(), 0, 0);
            from.GetBuffer(&mut data, &mut n, &mut flags, None, None)?;
            let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
            let at = |i: usize, c: usize| if silent { 0.0 } else { (data as *const f32).add(i * wide + c).read_unaligned() };
            for i in 0..n as usize {
                k += 1;
                if k % skip != 0 { continue }
                if wide > 1 && k % (skip * 16) == 0 {
                    for c in 0..wide.min(8) { power[c] += (at(i, c).powi(2) - power[c]) * 0.002 }
                    if let Some(c) = (0..wide.min(8)).find(|&c| power[c] > power[side] * 4.0) { side = c }
                }
                let v = at(i, side);
                if v != 0.0 { dead = 0 }
                if let Some(h) = ear.feed(v) { tell(h); top = top.max(ear.loud[ear.loud.len() - 1]) }
            }
            from.ReleaseBuffer(n)?;
        }
        LEVEL.store(((top - ear.floor - 3.0) / 42.0 * 1000.0).clamp(0.0, 1000.0) as u32, Relaxed);
        // Not one sound in ten seconds, not even a hiss: it's switched off, or not a real one.
        dead += 1;
        STATE.store(if dead > 100 { 4 } else { 1 }, Relaxed);
        // Every six seconds: does Windows use another one by now?
        turn += 1;
        if turn % 60 == 0 && mic(&all)?.and_then(|d| name_of(&d)) != me { break }
    }
    client.Stop()
}
fn tell(h: Heard) {
    TALK.store(h.talk, Relaxed);
    HUM.store(h.hum, Relaxed);
    for (yes, to) in [(h.laugh, &LAUGHS), (h.clap, &CLAPS), (h.shout, &SHOUTS), (h.sigh, &SIGHS)] { if yes { to.fetch_add(1, Relaxed); } }
}

/// For tests: what it hears in a sound file with 16 bits and one channel.
#[cfg(debug_assertions)]
pub fn hear(file: &str) {
    let Ok(b) = std::fs::read(file) else { return };
    let rate = u32::from_le_bytes(b[24..28].try_into().unwrap());
    let at = b.windows(4).position(|w| w == b"data").unwrap() + 8;
    HUM.store(false, Relaxed);
    let (mut e, mut n, mut talk, mut hum, mut was) = (Ear::new(rate), 0, 0, 0, false);
    let mut out = String::new();
    for c in b[at..].chunks_exact(2) {
        if let Some(h) = e.feed(i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0) {
            n += 1;
            talk += h.talk as u32;
            hum += h.hum as u32;
            HUM.store(h.hum, Relaxed);
            for (y, t) in [(h.laugh, "laugh"), (h.clap, "clap"), (h.shout, "shout"), (h.sigh, "sigh"), (h.hum && !was, "hum")] { if y { out += &format!("{:.2}={t} ", n as f32 / 100.0) } }
            was = h.hum;
        }
    }
    let _ = std::fs::write(format!("{file}.txt"), format!("{out}| talking {}% humming {}% of {:.1}s", talk * 100 / n.max(1), hum * 100 / n.max(1), n as f32 / 100.0));
}
