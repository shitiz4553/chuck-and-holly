//! What they notice, on a thread of its own: whether music is playing and how loud it is, whether you're in a
//! call, how loud you made your speakers, and new files in your downloads. It hears no words and reads no files:
//! only a loudness, which app has the microphone, and names.
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::core::{Interface, Result};
use windows::Media::Control::*;
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioMeterInformation};
use windows::Win32::Media::Audio::*;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Shell::{FOLDERID_Downloads, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

pub static MUSIC: AtomicBool = AtomicBool::new(false);
pub static CALL: AtomicBool = AtomicBool::new(false);
/// How loud it is, from 0 to 1, as the bits of an f32.
pub static LOUD: AtomicU32 = AtomicU32::new(0);
/// One more for every beat, and for every file that arrived.
pub static BEATS: AtomicU32 = AtomicU32::new(0);
pub static FILES: AtomicU32 = AtomicU32::new(0);
/// Whether anybody wants to know these.
pub static WANT_CALL: AtomicBool = AtomicBool::new(true);
pub static WANT_FILES: AtomicBool = AtomicBool::new(true);
pub static WANT_MUSIC: AtomicBool = AtomicBool::new(true);
/// They're in their holes, because of a film or a game, or because you sent them home: then it notices nothing, and its thread stands still until it's called.
static AWAY: AtomicBool = AtomicBool::new(false);
static THREAD: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();
pub fn away(yes: bool) { if AWAY.swap(yes, Relaxed) && !yes { if let Some(t) = THREAD.get() { t.unpark() } } }
/// They're dancing now, so every beat counts.
pub static DANCING: AtomicBool = AtomicBool::new(false);

/// Your speakers: how loud you set them, in thousandths, and whether they're off. -1 is not known yet.
pub static VOLUME: AtomicI32 = AtomicI32::new(-1);
pub static MUTE: AtomicBool = AtomicBool::new(false);
/// One more for every new song, and for every time that sound comes out of something new to wear on your ears.
pub static SONGS: AtomicU32 = AtomicU32::new(0);
pub static PHONES: AtomicU32 = AtomicU32::new(0);
pub static WANT_VOLUME: AtomicBool = AtomicBool::new(true);

pub fn loud() -> f32 { f32::from_bits(LOUD.load(Relaxed)) }

/// Does an app tell Windows that it's playing something? Then also which song, as a number: they never know its name.
fn playing(m: &GlobalSystemMediaTransportControlsSessionManager, song: bool) -> Result<Option<u64>> {
    for s in m.GetSessions()? {
        if s.GetPlaybackInfo()?.PlaybackStatus()? != GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing { continue }
        let name = if song { s.TryGetMediaPropertiesAsync().and_then(|p| p.get()).and_then(|p| p.Title()).map(|t| t.to_string()).unwrap_or_default() } else { String::new() };
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        name.hash(&mut h);
        return Ok(Some(if name.is_empty() { 0 } else { h.finish() | 1 }));
    }
    Ok(None)
}
unsafe fn devices() -> Result<IMMDeviceEnumerator> { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
unsafe fn name_of(d: &IMMDevice) -> Option<String> {
    let id = d.GetId().ok()?;
    let s = id.to_string().ok();
    CoTaskMemFree(Some(id.0 as _));
    s
}
/// Something to wear on your ears, and not a speaker: Windows knows its shape.
unsafe fn on_ears(d: &IMMDevice) -> bool {
    let kind = d.OpenPropertyStore(STGM_READ).and_then(|s| s.GetValue(&PKEY_AudioEndpoint_FormFactor)).ok().and_then(|v| u32::try_from(&v).ok());
    matches!(kind, Some(3 | 5))
}
/// Apps you talk to people with. Others can hold a microphone all day (voice filters, dictation, game recorders), and that's no call.
const CALLS: [&str; 34] = ["discord", "discordptb", "discordcanary", "vesktop", "zoom", "cpthost", "teams", "ms-teams", "msteams", "msedgewebview2", "slack", "skype", "webex", "ciscocollabhost", "webexmta", "whatsapp", "whatsapp.root", "telegram", "signal", "messenger", "viber", "line", "zalo", "kakaotalk", "wechat", "weixin", "chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "zen"];
fn for_calls(path: &str) -> bool {
    let name = path.rsplit(['\\', '/']).next().unwrap_or("").to_ascii_lowercase();
    CALLS.contains(&name.strip_suffix(".exe").unwrap_or(&name))
}
unsafe fn path_of(pid: u32) -> Option<String> {
    let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let (mut b, mut n) = ([0u16; 1024], 1024);
    let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(b.as_mut_ptr()), &mut n).is_ok();
    let _ = CloseHandle(p);
    ok.then(|| String::from_utf16_lossy(&b[..n as usize]))
}
/// Who is using a microphone, and is one of them an app for calls? This only asks Windows, and opens none itself.
unsafe fn talking(all: &IMMDeviceEnumerator, who: &mut Vec<u32>) -> Result<bool> {
    let mut call = false;
    who.clear();
    let mics = all.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
    for i in 0..mics.GetCount()? {
        let Ok(m) = mics.Item(i)?.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { continue };
        let l = m.GetSessionEnumerator()?;
        for k in 0..l.GetCount()? {
            let s = l.GetSession(k)?;
            if s.GetState()? != AudioSessionStateActive { continue }
            // One app that won't say who it is mustn't hide the others.
            if let Ok(p) = s.cast::<IAudioSessionControl2>().and_then(|s| s.GetProcessId()) { who.push(p); call |= path_of(p).is_some_and(|p| for_calls(&p)) }
        }
    }
    Ok(call)
}
/// Browsers can play music and be a call, all in one.
const WEB: [&str; 8] = ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "zen"];
fn web(path: &str) -> bool { let name = path.rsplit(['\\', '/']).next().unwrap_or("").to_ascii_lowercase(); WEB.contains(&name.strip_suffix(".exe").unwrap_or(&name)) }
/// May the sound of this app be music? Not the voices of a call, and not an app that also listens, like a voice filter.
fn musical(path: &str, records: bool, media: bool) -> bool { if web(path) { !records || media } else { !records && !for_calls(path) } }
/// How loud each app is that plays something now, on any of your speakers.
unsafe fn voices(outs: &[IAudioSessionManager2], who: &[u32], media: bool) -> Vec<IAudioMeterInformation> {
    let (me, mut all) = (std::process::id(), vec![]);
    for m in outs {
        let Ok(l) = m.GetSessionEnumerator() else { continue };
        for k in 0..l.GetCount().unwrap_or(0) {
            let Ok(s) = l.GetSession(k) else { continue };
            if s.GetState().ok() != Some(AudioSessionStateActive) { continue }
            let Ok(c) = s.cast::<IAudioSessionControl2>() else { continue };
            // Windows' own sounds are no music.
            if c.IsSystemSoundsSession() == windows::Win32::Foundation::S_OK { continue }
            let pid = c.GetProcessId().unwrap_or(0);
            if pid == me || pid == 0 || !path_of(pid).is_some_and(|p| musical(&p, who.contains(&pid), media)) { continue }
            if let Ok(e) = s.cast::<IAudioMeterInformation>() { all.push(e) }
        }
    }
    all
}
unsafe fn outputs(all: &IMMDeviceEnumerator) -> Vec<IAudioSessionManager2> {
    let Ok(l) = all.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else { return vec![] };
    (0..l.GetCount().unwrap_or(0)).filter_map(|i| l.Item(i).ok()?.Activate(CLSCTX_ALL, None).ok()).collect()
}
fn downloads() -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(d) = std::env::var_os("CH_DOWNLOADS") { return Some(d.into()) }
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(p.0 as _));
        s
    }
}
fn finished(dir: &PathBuf) -> Option<HashSet<std::ffi::OsString>> {
    let half = ["crdownload", "part", "partial", "tmp", "download", "opdownload", "ini"];
    Some(std::fs::read_dir(dir).ok()?.flatten().map(|e| e.file_name()).filter(|n| !half.contains(&std::path::Path::new(n).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str())).collect())
}

/// For tests: writes down what it notices, for some seconds.
#[cfg(debug_assertions)]
pub fn probe(file: &str, secs: u64) {
    start();
    let mut t = String::new();
    for i in 0..secs * 2 {
        std::thread::sleep(Duration::from_millis(500));
        t += &format!("{:.1} music={} loud={:.2} beats={} call={} files={} volume={} mute={} songs={}\n", (i + 1) as f32 / 2.0, MUSIC.load(Relaxed), loud(), BEATS.load(Relaxed), CALL.load(Relaxed), FILES.load(Relaxed), VOLUME.load(Relaxed), MUTE.load(Relaxed), SONGS.load(Relaxed));
    }
    let _ = std::fs::write(file, t);
}

pub fn start() { let _ = std::thread::Builder::new().name("senses".into()).spawn(|| unsafe { run() }); }
unsafe fn run() {
    let _ = THREAD.set(std::thread::current());
    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync().and_then(|r| r.get()).ok();
    let Ok(all) = devices() else { return };
    let folder = downloads();
    let mut known = folder.as_ref().and_then(finished);
    // Whether anything changed there at all: that's one question instead of reading all names.
    let changed = |d: &PathBuf| std::fs::metadata(d).and_then(|m| m.modified()).ok();
    let mut when = folder.as_ref().and_then(changed);
    let (mut outs, mut ears, mut who): (Vec<IAudioSessionManager2>, Vec<IAudioMeterInformation>, Vec<u32>) = (vec![], vec![], vec![]);
    let (mut knob, mut out): (Option<IAudioEndpointVolume>, Option<String>) = (None, None);
    let (mut heard, mut slow, mut fast, mut top, mut last_beat) = (None::<Instant>, 0.0f32, 0.0f32, 0.1f32, Instant::now());
    let (mut media, mut song, mut calls, mut round) = (false, 0u64, 0, 0u32);
    // For an app that doesn't tell: how much of the last seconds had sound in it.
    let (mut full, mut felt) = (0.0f32, Instant::now());
    let mut next = Instant::now();
    loop {
        if AWAY.load(Relaxed) {
            MUSIC.store(false, Relaxed);
            CALL.store(false, Relaxed);
            VOLUME.store(-1, Relaxed);
            LOUD.store(0, Relaxed);
            ears.clear();
            while AWAY.load(Relaxed) { std::thread::park() }
            (heard, calls, full, felt) = (None, 0, 0.0, Instant::now());
            continue;
        }
        let music = WANT_MUSIC.load(Relaxed);
        if Instant::now() >= next {
            next = Instant::now() + Duration::from_secs(1);
            round += 1;
            // Speakers can change meanwhile, so it asks for them again now and then.
            if round % 6 == 1 {
                if let Ok(d) = all.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                    let id = name_of(&d);
                    if out != id || knob.is_none() { if out.is_some() && out != id { VOLUME.store(-1, Relaxed); if on_ears(&d) { PHONES.fetch_add(1, Relaxed); } } out = id; knob = d.Activate(CLSCTX_ALL, None).ok(); outs.clear() }
                }
                if music && (outs.is_empty() || round % 24 == 1) { outs = outputs(&all) }
            }
            if round % 3 == 1 {
                let talks = if WANT_CALL.load(Relaxed) || music { talking(&all, &mut who).unwrap_or(false) } else { false };
                calls = if talks && WANT_CALL.load(Relaxed) { (calls + 1).min(3) } else { 0 };
                CALL.store(calls >= 2, Relaxed);
            }
            if music && round % 2 == 1 {
                let now = manager.as_ref().and_then(|m| playing(m, round % 4 == 1).ok()).flatten();
                media = now.is_some();
                // The first song is no change.
                if let Some(n) = now.filter(|n| *n != 0) { if song != 0 && song != n { SONGS.fetch_add(1, Relaxed); } song = n }
                ears = voices(&outs, &who, media);
            }
            if round % 4 == 0 && WANT_FILES.load(Relaxed) {
                let new = folder.as_ref().and_then(changed);
                if new != when {
                    when = new;
                    if let Some(now) = folder.as_ref().and_then(finished) {
                        if known.as_ref().is_some_and(|k| now.difference(k).next().is_some()) { FILES.fetch_add(1, Relaxed); }
                        known = Some(now);
                    }
                }
            }
        }
        if WANT_VOLUME.load(Relaxed) { if let Some(k) = &knob { if let (Ok(v), Ok(m)) = (k.GetMasterVolumeLevelScalar(), k.GetMute()) { MUTE.store(m.as_bool(), Relaxed); VOLUME.store((v * 1000.0).round() as i32, Relaxed) } else { knob = None } } }
        if !music || ears.is_empty() {
            MUSIC.store(false, Relaxed);
            LOUD.store(0, Relaxed);
            (heard, full, felt) = (None, 0.0, Instant::now());
            std::thread::sleep(next.saturating_duration_since(Instant::now()).clamp(Duration::from_millis(20), Duration::from_millis(300)));
            continue;
        }
        let v = ears.iter().filter_map(|e| e.GetPeakValue().ok()).fold(0.0, f32::max);
        if v > 0.004 { heard = Some(Instant::now()) }
        // Talking has gaps, and a song hasn't: about eight seconds with hardly any silence are music, whoever plays it.
        let gone = felt.elapsed().as_secs_f32().min(0.5);
        felt = Instant::now();
        full = (full + if v > 0.006 { gone } else { -gone * 6.0 }).clamp(0.0, 12.0);
        let was = MUSIC.load(Relaxed);
        let on = heard.is_some_and(|h| h.elapsed().as_secs_f32() < 2.5) && (media || full > 8.0 || was && full > 0.0);
        MUSIC.store(on, Relaxed);
        top = (top * 0.9985).max(v).max(0.02);
        let v = v / top;
        fast += (v - fast) * 0.55;
        slow += (v - slow) * 0.06;
        LOUD.store((fast.clamp(0.0, 1.0)).to_bits(), Relaxed);
        if fast > slow * 1.18 && last_beat.elapsed().as_millis() > 270 { last_beat = Instant::now(); BEATS.fetch_add(1, Relaxed); }
        std::thread::sleep(Duration::from_millis(if on && DANCING.load(Relaxed) { 33 } else { 250 }));
    }
}

#[cfg(test)]
mod tests {
    use super::{for_calls, musical};
    #[test]
    fn only_apps_for_calls_are_a_call() {
        assert!(for_calls(r"C:\Users\a\AppData\Local\Discord\app-1.0\Discord.exe") && for_calls(r"C:\Program Files\Zoom\bin\Zoom.exe") && for_calls(r"C:\x\ms-teams.exe"));
        assert!(!for_calls(r"C:\Users\a\AppData\Local\Programs\Pardon\Pardon.exe") && !for_calls(r"C:\x\obs64.exe") && !for_calls(r"C:\x\steam.exe") && !for_calls(""));
    }
    #[test]
    fn voices_of_a_call_are_no_music() {
        // Path, whether it also listens, and whether it says that it plays something.
        for (p, rec, media, yes) in [(r"C:\a\Spotify.exe", false, true, true), (r"C:\a\vlc.exe", false, false, true), (r"C:\a\Discord.exe", true, true, false), (r"C:\a\Discord.exe", false, false, false), (r"C:\a\Pardon.exe", true, true, false), (r"C:\a\chrome.exe", false, false, true), (r"C:\a\chrome.exe", true, false, false), (r"C:\a\chrome.exe", true, true, true)] { assert_eq!(musical(p, rec, media), yes, "{p} {rec} {media}") }
    }
}
