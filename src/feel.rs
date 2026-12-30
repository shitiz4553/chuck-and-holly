//! The small things that happen while you use your PC. It asks Windows a few cheap questions, and knows only a few
//! set keys (copy, paste, undo, backspace and caps lock): never what you write, and never what you copied.
use crate::desk;
use crate::senses;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::IpHelper::GetNetworkConnectivityHint;
use windows::Win32::Storage::FileSystem::GetLogicalDrives;
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev { Copy, Paste, Undo, Erase, Caps, Volume(f32), Mute, Unmute, Song, Scroll(f32), Shake, Open(f32), Tidy, Bin, Usb, Phones, PowerIn, PowerOut, Offline, Online, Hot, Unlock, Toast(f32), Dress(u8) }
/// What can be switched off, one by one: its name, and what sets it off.
pub const KINDS: [(&str, &str); 19] = [
    ("Copy", "They catch a sheet of paper"), ("Paste", "They throw it back to you"), ("Undo", "They walk backwards"), ("Lots of backspace", "“It’s okay”, with a smile"), ("Caps Lock", "THEY SHOUT TOO"),
    ("Volume", "They turn a big knob"), ("Mute", "They zip up their mouths"), ("Next song", "A twirl"), ("Fast scrolling", "It blows them away"), ("Shaking the mouse", "Watching makes them dizzy"),
    ("Opening a window", "They peek at what it is"), ("Closing many windows", "They sweep up"), ("Emptying the bin", "One carries the bag out"), ("Plugging something in", "They try it on"), ("Charger in or out", "Power, or a worried look"),
    ("Internet gone", "They look for it with a torch"), ("PC working hard", "They sweat and fan themselves"), ("Unlocking, and messages", "They greet you, and point at it"), ("Games, art and code", "They dress for it"),
];
impl Ev {
    pub fn kind(self) -> usize { match self { Ev::Copy => 0, Ev::Paste => 1, Ev::Undo => 2, Ev::Erase => 3, Ev::Caps => 4, Ev::Volume(_) => 5, Ev::Mute | Ev::Unmute => 6, Ev::Song => 7, Ev::Scroll(_) => 8, Ev::Shake => 9, Ev::Open(_) => 10, Ev::Tidy => 11, Ev::Bin => 12, Ev::Usb | Ev::Phones => 13, Ev::PowerIn | Ev::PowerOut => 14, Ev::Offline | Ev::Online => 15, Ev::Hot => 16, Ev::Unlock | Ev::Toast(_) => 17, Ev::Dress(_) => 18 } }
}
/// For tests: by a name.
pub fn named(n: &str) -> Option<Ev> { Some(match n { "copy" => Ev::Copy, "paste" => Ev::Paste, "undo" => Ev::Undo, "erase" => Ev::Erase, "caps" => Ev::Caps, "vol" => Ev::Volume(0.7), "mute" => Ev::Mute, "unmute" => Ev::Unmute, "song" => Ev::Song, "scroll" => Ev::Scroll(1.0), "shake" => Ev::Shake, "open" => Ev::Open(300.0), "tidy" => Ev::Tidy, "bin" => Ev::Bin, "usb" => Ev::Usb, "phones" => Ev::Phones, "in" => Ev::PowerIn, "out" => Ev::PowerOut, "offline" => Ev::Offline, "online" => Ev::Online, "hot" => Ev::Hot, "unlock" => Ev::Unlock, "toast" => Ev::Toast(9000.0), "game" => Ev::Dress(1), "art" => Ev::Dress(2), "code" => Ev::Dress(3), "plain" => Ev::Dress(0), _ => return None }) }
/// How far the wheel was turned since somebody asked, in steps of 120, and whether this PC was just unlocked.
pub static WHEEL: AtomicI32 = AtomicI32::new(0);
pub static OPENED: AtomicBool = AtomicBool::new(false);

const GAMES: [&str; 14] = ["\\steamapps\\common\\", "\\epic games\\", "\\riot games\\", "\\xboxgames\\", "\\gog games\\", "\\ea games\\", "\\ubisoft game launcher\\games\\", "robloxplayerbeta.exe", "minecraft", "genshinimpact.exe", "\\battle.net\\", "\\overwatch\\", "\\call of duty\\", "osu!.exe"];
const ART: [&str; 24] = ["photoshop", "illustrator", "figma", "canva", "blender", "gimp", "krita", "clipstudiopaint", "mspaint", "paintdotnet", "afterfx", "adobe premiere pro", "resolve", "photo", "designer", "coreldrw", "inkscape", "lightroom", "capcut", "sai", "medibangpaintpro", "affinity", "indesign", "procreate"];
const CODE: [&str; 21] = ["code", "cursor", "devenv", "idea64", "pycharm64", "webstorm64", "rider64", "clion64", "goland64", "phpstorm64", "studio64", "sublime_text", "notepad++", "zed", "windsurf", "antigravity", "windowsterminal", "code - insiders", "rustrover64", "godot", "vscodium"];
/// 1 is a game, 2 is art and 3 is code.
pub fn dress_for(path: &str) -> u8 {
    let p = path.to_ascii_lowercase();
    if GAMES.iter().any(|g| p.contains(g)) { return 1 }
    let n = p.rsplit('\\').next().unwrap_or("");
    let n = n.strip_suffix(".exe").unwrap_or(n);
    if ART.contains(&n) || n.starts_with("gimp-") { 2 } else if CODE.contains(&n) { 3 } else { 0 }
}

/// Where you watch films: browsers and players. Anything else that fills the screen is a game to them, or something else that needs your PC for itself.
const FILMS: [&str; 34] = ["chrome", "msedge", "firefox", "brave", "opera", "opera_gx", "vivaldi", "arc", "zen", "librewolf", "waterfox", "floorp", "thorium", "chromium", "vlc", "mpc-hc", "mpc-hc64", "mpc-be", "mpc-be64", "mpv", "mpvnet", "potplayer", "potplayermini", "potplayermini64", "kmplayer", "kmplayer64", "gom", "wmplayer", "microsoft.media.player", "smplayer", "plex", "kodi", "stremio", "chuckhole"];
pub fn film(path: &str) -> bool { let p = path.to_ascii_lowercase(); let n = p.rsplit('\\').next().unwrap_or(""); FILMS.contains(&n.strip_suffix(".exe").unwrap_or(n)) }

#[derive(Default)]
pub struct Feel {
    began: bool,
    clip: u32, copied: f32, undone: bool, pasted: bool, caps: bool, caps_down: bool,
    erase: f32,
    volume: i32, mute: bool, songs: u32, phones: u32,
    wheel: f32, wheeled: f32,
    // Which way the mouse went last, from where, and when it turned lately.
    way: f32, turn_x: i32, turns: Vec<f32>,
    wins: Vec<isize>, closed: Vec<f32>,
    bin: Option<bool>, drives: u32, power: Option<bool>, offline: u8, cpu: (u64, u64), hot: f32, told_hot: f32,
    front: isize, dress: u8, toast: bool,
    slow: u32,
}
fn down(k: VIRTUAL_KEY) -> bool { let v = unsafe { GetAsyncKeyState(k.0 as i32) } as u16; v & 0x8000 != 0 || v & 1 != 0 }
fn ticks(t: FILETIME) -> u64 { (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64 }
/// Is something in the recycle bin? Windows keeps a picture for it, and that's a full or an empty one.
fn bin_full() -> Option<bool> {
    unsafe {
        let get = |n| { let mut b = [0u16; 400]; let mut l = 800u32; RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\CLSID\\{645FF040-5081-101B-9F08-00AA002F954E}\\DefaultIcon"), n, RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND, None, Some(b.as_mut_ptr() as _), Some(&mut l)).is_ok().then(|| String::from_utf16_lossy(&b[..(l as usize / 2).saturating_sub(1)]).to_ascii_lowercase()) };
        let (now, empty, full) = (get(w!(""))?, get(w!("empty"))?, get(w!("full"))?);
        if empty == full { None } else if now == full { Some(true) } else if now == empty { Some(false) } else { None }
    }
}
impl Feel {
    pub fn dress(&self) -> u8 { self.dress }
    /// After a game: what happened meanwhile is no news.
    pub fn again(&self) -> Feel {
        WHEEL.store(0, Relaxed);
        OPENED.store(false, Relaxed);
        Feel { dress: self.dress, songs: senses::SONGS.load(Relaxed), phones: senses::PHONES.load(Relaxed), ..Default::default() }
    }
    /// Many times a second, while you do something. `x` is where the mouse is.
    pub fn quick(&mut self, now: f32, gap: f32, x: i32, dpi: f32, out: &mut Vec<Ev>) {
        let first = !self.began;
        self.began = true;
        // Something was copied: Windows counts that. What it is, nobody asks.
        let clip = unsafe { GetClipboardSequenceNumber() };
        if clip != self.clip { if !first && now - self.copied > 1.5 { out.push(Ev::Copy) } self.clip = clip; self.copied = now }
        let ctrl = down(VK_CONTROL) && !down(VK_MENU);
        let (v, z) = (ctrl && down(VK_V), ctrl && down(VK_Z));
        if v && !self.pasted { out.push(Ev::Paste) }
        if z && !self.undone { out.push(Ev::Undo) }
        (self.pasted, self.undone) = (v, z);
        // Held for more than a second altogether, or tapped a dozen times.
        self.erase = (self.erase + if down(VK_BACK) { gap.min(0.1) * 1.6 } else { -gap * 0.18 }).clamp(0.0, 3.0);
        if self.erase > 1.5 { self.erase = 0.0; out.push(Ev::Erase) }
        let c = down(VK_CAPITAL);
        if first { self.caps = unsafe { GetKeyState(VK_CAPITAL.0 as i32) } & 1 != 0 } else if c && !self.caps_down { self.caps = !self.caps; if self.caps { out.push(Ev::Caps) } }
        self.caps_down = c;
        // The wheel, and the mouse going to and fro.
        let w = WHEEL.swap(0, Relaxed) as f32 / 120.0;
        self.wheel = self.wheel * (-gap * 1.6).exp() + w;
        if self.wheel.abs() > 13.0 && now - self.wheeled > 1.2 { self.wheeled = now; out.push(Ev::Scroll(self.wheel.signum())); self.wheel *= 0.4 }
        let d = (x - self.turn_x) as f32;
        if d.signum() == self.way { self.turn_x = if self.way > 0.0 { self.turn_x.max(x) } else { self.turn_x.min(x) } }
        else if d.abs() > 70.0 * dpi { self.way = d.signum(); self.turn_x = x; self.turns.push(now); self.turns.retain(|t| now - t < 1.3); if self.turns.len() >= 7 { self.turns.clear(); out.push(Ev::Shake) } }
        let (vol, mute, songs, phones) = (senses::VOLUME.load(Relaxed), senses::MUTE.load(Relaxed), senses::SONGS.load(Relaxed), senses::PHONES.load(Relaxed));
        if vol >= 0 { if self.volume > 0 { if mute != self.mute { out.push(if mute { Ev::Mute } else { Ev::Unmute }) } else if vol + 1 != self.volume { out.push(Ev::Volume(vol as f32 / 1000.0)) } } self.volume = vol + 1; self.mute = mute } else { self.volume = 0 }
        if songs != self.songs { self.songs = songs; out.push(Ev::Song) }
        if phones != self.phones { self.phones = phones; out.push(Ev::Phones) }
        if OPENED.swap(false, Relaxed) { out.push(Ev::Unlock) }
    }
    /// What needs no hurry: a little more than once a second.
    pub fn slowly(&mut self, now: f32, out: &mut Vec<Ev>) {
        self.slow += 1;
        let first = self.slow == 1;
        let all = desk::windows();
        let ids: Vec<isize> = all.iter().map(|w| w.0 .0 as isize).collect();
        if !first {
            // A new one that's in front. One that was only small before isn't new.
            if let Some((w, r)) = all.first().filter(|w| !self.wins.contains(&(w.0 .0 as isize))) { if unsafe { GetForegroundWindow() } == *w || desk::hidden_test() { out.push(Ev::Open((r.left + r.right) as f32 / 2.0)) } }
            for w in &self.wins { if !ids.contains(w) && !unsafe { IsWindow(Some(HWND(*w as _))) }.as_bool() { self.closed.push(now) } }
            self.closed.retain(|t| now - t < 12.0);
            if self.closed.len() >= 3 { self.closed.clear(); out.push(Ev::Tidy) }
        }
        // Small ones are remembered for as long as they exist.
        self.wins.retain(|w| !ids.contains(w) && unsafe { IsWindow(Some(HWND(*w as _))) }.as_bool());
        self.wins.extend(ids);
        if self.slow % 3 == 1 {
            let b = bin_full();
            if self.bin == Some(true) && b == Some(false) { out.push(Ev::Bin) }
            self.bin = b.or(self.bin);
            let d = unsafe { GetLogicalDrives() };
            if self.drives != 0 && d & !self.drives != 0 { out.push(Ev::Usb) }
            self.drives = d;
        }
        let mut p = SYSTEM_POWER_STATUS::default();
        if unsafe { GetSystemPowerStatus(&mut p) }.is_ok() && p.BatteryFlag & 128 == 0 && p.ACLineStatus < 2 {
            let on = p.ACLineStatus == 1;
            if self.power.is_some_and(|w| w != on) { out.push(if on { Ev::PowerIn } else { Ev::PowerOut }) }
            self.power = Some(on);
        }
        if self.slow % 2 == 0 {
            let mut h = Default::default();
            if unsafe { GetNetworkConnectivityHint(&mut h) }.is_ok() {
                // Nothing at all, or only this house. Twice, so that a hiccup doesn't count.
                let no = matches!(h.ConnectivityLevel.0, 1 | 2);
                if no { self.offline = (self.offline + 1).min(3); if self.offline == 2 && self.slow > 6 { out.push(Ev::Offline) } } else { if self.offline >= 2 && self.slow > 6 { out.push(Ev::Online) } self.offline = 0 }
            }
            let (mut i, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
            if unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)) }.is_ok() {
                let (idle, whole) = (ticks(i), ticks(k) + ticks(u));
                let (a, b) = (idle.wrapping_sub(self.cpu.0), whole.wrapping_sub(self.cpu.1));
                if self.cpu.1 != 0 && b > 0 { let busy = 1.0 - a as f32 / b as f32; self.hot = (self.hot + if busy > 0.82 { 1.0 } else { -2.0 }).clamp(0.0, 9.0) }
                self.cpu = (idle, whole);
                if self.hot > 6.0 && now - self.told_hot > 150.0 { self.told_hot = now; out.push(Ev::Hot) }
            }
            let t = desk::toast();
            if let Some(x) = t.filter(|_| !self.toast) { out.push(Ev::Toast(x)) }
            self.toast = t.is_some();
        }
        let f = unsafe { GetForegroundWindow() };
        if f.0 as isize != self.front && !desk::hidden_test() {
            self.front = f.0 as isize;
            if let Some(path) = desk::program(f) { let d = dress_for(&path); if d != self.dress { self.dress = d; out.push(Ev::Dress(d)) } }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn they_dress_for_what_you_open() {
        for (p, d) in [(r"D:\SteamLibrary\steamapps\common\Hades\Hades.exe", 1), (r"C:\Program Files\Adobe\Adobe Photoshop 2026\Photoshop.exe", 2), (r"C:\Users\a\AppData\Local\Programs\Microsoft VS Code\Code.exe", 3), (r"C:\Program Files\Google\Chrome\Application\chrome.exe", 0), (r"C:\Windows\explorer.exe", 0), ("", 0)] { assert_eq!(dress_for(p), d, "{p}") }
    }
    #[test]
    fn a_game_is_no_film() {
        for (p, yes) in [(r"C:\Program Files\Google\Chrome\Application\chrome.exe", true), (r"C:\Program Files\VideoLAN\VLC\vlc.exe", true), (r"D:\Riot Games\VALORANT\live\ShooterGame\Binaries\Win64\VALORANT-Win64-Shipping.exe", false), (r"D:\Games\Something new\game.exe", false), ("", false)] { assert_eq!(film(p), yes, "{p}") }
    }
    #[test]
    fn shaking_is_noticed_and_moving_is_not() {
        let (mut f, mut out) = (Feel::default(), vec![]);
        for i in 0..40 { f.way = if i == 0 { 1.0 } else { f.way }; let x = if i % 2 == 0 { 0 } else { 300 }; f.quick(i as f32 * 0.05, 0.05, x, 1.0, &mut out) }
        assert!(out.contains(&Ev::Shake));
        let (mut f, mut out) = (Feel::default(), vec![]);
        for i in 0..60 { f.quick(i as f32 * 0.05, 0.05, i * 40, 1.0, &mut out) }
        assert!(!out.contains(&Ev::Shake));
    }
    #[test]
    fn every_kind_has_its_place() { for (e, n) in [(Ev::Copy, "Copy"), (Ev::Tidy, "Closing many windows"), (Ev::Dress(1), "Games, art and code"), (Ev::Hot, "PC working hard"), (Ev::Scroll(1.0), "Fast scrolling")] { assert_eq!(KINDS[e.kind()].0, n) } }
}
