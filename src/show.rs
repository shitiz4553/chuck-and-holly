//! Their windows, the menu, the icon beside the clock, and the loop that makes them move.
use crate::act::{pose, Beat, Mood};
use crate::desk::{hidden_test, work_area};
use crate::keep::Keep;
use crate::life::{App, Pal};
use crate::puppet::{self, *};
use crate::{ear, feel, life, panel, play, senses, sky, toys, update};
use std::cell::RefCell;
use std::mem::size_of;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use tiny_skia::Pixmap;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::System::RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("ChuckAndHollyPal");
const MAIN: PCWSTR = w!("ChuckAndHollyMain");
const WM_TRAY: u32 = WM_APP + 1;
const WM_COME: u32 = WM_APP + 2;

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });
/// Not while it's already being used: a menu that's open lets other messages through.
pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> { APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f))) }

/// What Windows takes the picture from. It's kept: making a new one every time costs more than drawing.
pub struct Paper { pub dc: HDC, bmp: HBITMAP, old: HGDIOBJ, pub bits: *mut u8, pub w: i32, pub h: i32 }
impl Paper {
    pub unsafe fn new(w: i32, h: i32) -> Option<Paper> {
        let dc = CreateCompatibleDC(None);
        let head = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let Ok(bmp) = CreateDIBSection(Some(dc), &head, DIB_RGB_COLORS, &mut bits, None, 0) else { let _ = DeleteDC(dc); return None };
        Some(Paper { dc, bmp, old: SelectObject(dc, bmp.into()), bits: bits as *mut u8, w, h })
    }
}
impl Drop for Paper { fn drop(&mut self) { unsafe { SelectObject(self.dc, self.old); let _ = DeleteObject(self.bmp.into()); let _ = DeleteDC(self.dc); } } }

/// One line in Windows' own letters, for those that ours don't have: how wide, and how dark each dot is.
pub unsafe fn written(t: &str, size: i32) -> Option<(usize, Vec<u8>)> {
    let v: Vec<u16> = t.encode_utf16().collect();
    let dc = CreateCompatibleDC(None);
    let font = CreateFontW(-size, 0, 0, 0, 700, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, 0, w!("Segoe UI"));
    let old = SelectObject(dc, font.into());
    let mut s = SIZE::default();
    let _ = GetTextExtentPoint32W(dc, &v, &mut s);
    let (w, h) = (s.cx.clamp(1, 2000), s.cy.clamp(1, 400));
    let got = Paper::new(w, h).map(|p| {
        let was = SelectObject(p.dc, font.into());
        SetBkMode(p.dc, TRANSPARENT);
        SetTextColor(p.dc, COLORREF(0xFFFFFF));
        let _ = TextOutW(p.dc, 0, 0, &v);
        let _ = GdiFlush();
        let dots = std::slice::from_raw_parts(p.bits, (w * h * 4) as usize).chunks_exact(4).map(|d| d[1]).collect();
        SelectObject(p.dc, was);
        (w as usize, dots)
    });
    SelectObject(dc, old);
    let _ = DeleteObject(font.into());
    let _ = DeleteDC(dc);
    got
}

pub unsafe fn layer(win: HWND, px: &Pixmap, paper: &mut Option<Paper>, at: POINT) {
    let (w, h) = (px.width() as i32, px.height() as i32);
    if paper.as_ref().is_none_or(|p| (p.w, p.h) != (w, h)) { *paper = Paper::new(w, h) }
    let Some(p) = paper else { return };
    let _ = GdiFlush();
    let to = std::slice::from_raw_parts_mut(p.bits, (w * h * 4) as usize);
    for (d, s) in to.chunks_exact_mut(4).zip(px.data().chunks_exact(4)) { d.copy_from_slice(&[s[2], s[1], s[0], s[3]]) }
    let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
    let _ = UpdateLayeredWindow(win, None, Some(&at), Some(&SIZE { cx: w, cy: h }), Some(p.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
}

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: PCWSTR = w!("ChuckAndHolly");
pub fn starts() -> bool { unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NAME, RRF_RT_REG_SZ, None, None, None).is_ok() } }
pub fn set_starts(on: bool) {
    unsafe {
        if !on { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME); return }
        let Ok(exe) = std::env::current_exe() else { return };
        let v: Vec<u16> = format!("\"{}\"", exe.display()).encode_utf16().chain([0]).collect();
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ.0, Some(v.as_ptr() as _), (v.len() * 2) as u32);
    }
}

/// The menu, of either of them or beside the clock. How they look and behave is in the settings.
fn menu(main: HWND) {
    let Some((k, bed, busy, rest, playing)) = with(|a| (a.keep.clone(), a.bed, a.focus.is_some(), a.rest.is_some(), a.play.as_ref().map(|p| p.game))) else { return };
    let got = unsafe {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let Ok(m) = CreatePopupMenu() else { return };
        let item = |id: usize, t: &str, on: bool| { let t = wide(t); let _ = AppendMenuW(m, MF_STRING | if on { MF_CHECKED } else { MF_UNCHECKED }, id, PCWSTR(t.as_ptr())); };
        let bar = || { let _ = AppendMenuW(m, MF_SEPARATOR, 0, None); };
        item(20, "Settings…", false);
        let _ = SetMenuDefaultItem(m, 20, 0);
        bar();
let sub = |name: &str, all: &[(usize, String, bool)]| { let Ok(s) = CreatePopupMenu() else { return }; for (id, t, on) in all { if *id == 0 { let _ = AppendMenuW(s, MF_SEPARATOR, 0, None); continue } let t = wide(t); let _ = AppendMenuW(s, MF_STRING | if *on { MF_CHECKED } else { MF_UNCHECKED }, *id, PCWSTR(t.as_ptr())); } let n = wide(name); let _ = AppendMenuW(m, MF_POPUP, s.0 as usize, PCWSTR(n.as_ptr())); };
        let mut games: Vec<(usize, String, bool)> = play::GAMES.iter().enumerate().map(|(i, g)| (100 + i, match g.0 { play::Game::Duel(0) => format!("Duel with {}", k.holly), play::Game::Duel(_) => format!("Duel with {}", k.chuck), _ => g.1.to_string() }, playing == Some(g.0))).collect();
        if playing.is_some() { games.push((0, String::new(), false)); games.push((45, "Stop playing".into(), false)) }
        sub("Play", &games);
        sub("Feed them", &puppet::FOODS.iter().enumerate().map(|(i, f)| (200 + i, f.to_string(), false)).collect::<Vec<_>>());
        sub("Teach a trick", &life::TRICKS.iter().enumerate().map(|(i, t)| { let n = k.tricks >> (i * 2) & 3; (300 + i, if n == 0 || n == 3 { t.0.to_string() } else { format!("{} ({n} of 3)", t.0) }, n == 3) }).collect::<Vec<_>>());
        sub("Together", &[(40, "Bath time".into(), false), (41, "Paint me something".into(), false), (42, "Take a photo".into(), false), (43, "Make a short clip".into(), false), (0, String::new(), false), (22, "Breathe with them".into(), false), (23, "Ask them, yes or no".into(), false), (8, "Cosy day".into(), k.cosy == 1)]);
        item(46, "Notes and habits…", false);
        item(21, &if busy { "Stop focusing".to_string() } else { format!("Focus for {} minutes", k.focus) }, false);
        bar();
        item(44, if rest { "Come back" } else { "Leave me alone for an hour" }, false);
        if !rest { item(10, if bed { "Wake them up" } else { "Send them home" }, false) }
        item(11, "Close", false);
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        // Or the menu would stay when you click somewhere else.
        let _ = SetForegroundWindow(main);
        // The menu has a loop of its own, and they go on moving meanwhile.
        SetTimer(Some(main), 1, 16, None);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, None, main, None).0;
        let _ = KillTimer(Some(main), 1);
        let _ = DestroyMenu(m);
        r
    };
    choose(main, got);
}
pub fn choose(main: HWND, got: i32) {
    if got > 0 { with(|a| a.up()); }
    match got {
        11 => unsafe { panel::close(); let _ = DestroyWindow(main); },
        20 => panel::open(),
        21 => { with(|a| a.begin_focus()); }
        22 => { with(|a| a.breathe = if a.breathe.is_some() { None } else { Some(a.now) }); }
        23 => { with(|a| a.ask()); }
        8 => { with(|a| { a.keep.cosy ^= 1; a.keep.save() }); }
        10 => { with(|a| { a.bed = !a.bed; a.rest = None }); }
        40 => { with(|a| a.wash()); }
        41 => { with(|a| a.paint_for_you()); }
        42 => { with(|a| a.take_photo()); }
        43 => { with(|a| a.film_them()); }
        44 => { with(|a| a.leave_alone()); }
        45 => { with(|a| a.stop()); }
        46 => { panel::open(); panel::go(crate::guide::P_TASKS) }
        100..=113 => { with(|a| a.begin(play::GAMES[got as usize - 100].0)); }
        200..=211 => { with(|a| a.feed((got - 200) as u8)); }
        300..=304 => { with(|a| a.teach(got as usize - 300)); }
        _ => {}
    }
}
/// Whether they hear about the wheel of your mouse. Windows sends how far it was turned, and also every move, which is thrown away.
fn wheel(main: HWND, on: bool) {
    if hidden_test() { return }
    let d = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE }, hwndTarget: if on { main } else { HWND::default() } };
    unsafe { let _ = RegisterRawInputDevices(&[d], size_of::<RAWINPUTDEVICE>() as u32); }
}
/// The wheel of your mouse and the microphone, as you set them. Behind a game neither: a fast mouse tells of a thousand moves a second.
pub fn listen(a: &App) {
    let on = !a.behind();
    wheel(a.main, on && a.keep.react > 0 && a.keep.off & 1 << 8 == 0);
    if on && a.keep.mic == 1 && !hidden_test() { ear::start() } else { ear::stop() }
}
/// After a change in the settings: what else has to know it.
pub fn applied(a: &mut App) {
    a.keep = a.keep.clone().sane();
    senses::WANT_CALL.store(a.keep.call == 1, Relaxed);
    senses::WANT_FILES.store(a.keep.files == 1, Relaxed);
    senses::WANT_MUSIC.store(a.keep.dance == 1, Relaxed);
    senses::WANT_VOLUME.store(a.keep.react > 0 && a.keep.off & 0b1100000 != 0b1100000, Relaxed);
    ear::choose(&a.keep.ear);
    sky::town(&a.keep.town);
    update::want(a.keep.updates == 1);
    listen(a);
    for p in &mut a.pals { p.touch_off() }
    a.keep.save();
}

unsafe extern "system" fn pal_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let at = || ((lp.0 & 0xFFFF) as i16 as f32, (lp.0 >> 16 & 0xFFFF) as i16 as f32);
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN => { SetCapture(h); with(|a| if let Some(i) = a.index(h) { if a.game_poke(i) { a.pals[i].stroke_at = 0.0; return } let (x, y) = at(); a.pals[i].mouse_x = x; a.pals[i].stroke = y; a.pals[i].stroke_at = f32::MAX }); return LRESULT(0) }
        WM_MOUSEMOVE => {
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            // For tests: the real mouse is somewhere else.
            if hidden_test() { let mut r = RECT::default(); let _ = GetWindowRect(h, &mut r); p = POINT { x: r.left + at().0 as i32, y: r.top + crate::desk::UP + at().1 as i32 } }
            with(|a| if let Some(i) = a.index(h) {
                let (x, y) = at();
                let size = a.keep.scale;
                if GetCapture() != h { a.over(i, x, y); return }
                let q = &a.pals[i];
                let s = q.scale(size);
                // It hangs from where you took it.
                if q.held.is_none() && q.stroke_at == f32::MAX && (x - q.mouse_x).abs() + (y - q.stroke).abs() > 5.0 * q.dpi { let (x, y) = (q.mouse_x + q.room() * s, q.stroke + ROOM.1 * s); a.take(i, x, y) }
                a.carry(i, p.x as f32, p.y as f32);
            });
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            with(|a| if let Some(i) = a.index(h) { if a.pals[i].held.is_some() { a.drop(i) } else if a.pals[i].stroke_at == f32::MAX { a.pals[i].stroke_at = 0.0; a.poke(i) } });
            let _ = ReleaseCapture();
            return LRESULT(0);
        }
        // Something else took the mouse: it's let go.
        WM_CAPTURECHANGED => { with(|a| if let Some(i) = a.index(h) { if a.pals[i].held.is_some() { a.drop(i) } a.pals[i].stroke_at = 0.0 }); }
        WM_RBUTTONUP => { if let Some(main) = with(|a| a.main) { menu(main) } return LRESULT(0) }
        WM_SETCURSOR => { if let Ok(c) = LoadCursorW(None, IDC_HAND) { SetCursor(Some(c)); } return LRESULT(1) }
        _ => {}
    }
    DefWindowProcW(h, m, wp, lp)
}
/// A ball, a balloon, a sofa: whatever can be taken or pressed.
unsafe extern "system" fn toy_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let tell = |kind: u8| {
        let (mut r, mut p) = (RECT::default(), POINT::default());
        let _ = GetCursorPos(&mut p);
        if hidden_test() { let _ = GetWindowRect(h, &mut r); p = POINT { x: r.left + (lp.0 & 0xFFFF) as i16 as i32, y: r.top + crate::desk::UP + (lp.0 >> 16 & 0xFFFF) as i16 as i32 }; life::MOUSE.with(|m| m.set((p.x as f32, p.y as f32))) }
        with(|a| a.toy(h, kind, p.x as f32, p.y as f32));
    };
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN => { SetCapture(h); tell(0); return LRESULT(0) }
        WM_MOUSEMOVE => { tell(1); return LRESULT(0) }
        WM_LBUTTONUP => { let _ = ReleaseCapture(); tell(2); return LRESULT(0) }
        WM_RBUTTONUP => { if let Some(main) = with(|a| a.main) { menu(main) } return LRESULT(0) }
        WM_SETCURSOR => { if let Ok(c) = LoadCursorW(None, IDC_HAND) { SetCursor(Some(c)); } return LRESULT(1) }
        _ => {}
    }
    DefWindowProcW(h, m, wp, lp)
}
unsafe extern "system" fn main_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        // Only while the menu is open.
        WM_TIMER => { with(|a| a.tick()); return LRESULT(0) }
        WM_TRAY => { match lp.0 as u32 & 0xFFFF { WM_RBUTTONUP | WM_CONTEXTMENU => menu(h), WM_LBUTTONUP => panel::open(), _ => {} } return LRESULT(0) }
        WM_COME => { with(|a| a.come()); return LRESULT(0) }
        WM_INPUT => {
            let (mut d, mut n) = (RAWINPUT::default(), size_of::<RAWINPUT>() as u32);
            if GetRawInputData(HRAWINPUT(lp.0 as _), RID_INPUT, Some(&mut d as *mut RAWINPUT as _), &mut n, size_of::<RAWINPUTHEADER>() as u32) != u32::MAX && d.header.dwType == RIM_TYPEMOUSE.0 {
                let b = d.data.mouse.Anonymous.Anonymous;
                if b.usButtonFlags as u32 & RI_MOUSE_WHEEL != 0 { feel::WHEEL.fetch_add(b.usButtonData as i16 as i32, Relaxed); }
            }
        }
        WM_WTSSESSION_CHANGE => { if wp.0 as u32 == WTS_SESSION_UNLOCK { feel::OPENED.store(true, Relaxed) } return LRESULT(0) }
        #[cfg(debug_assertions)]
        _ if m == WM_APP + 8 => { life::MOUSE.with(|c| c.set((wp.0 as i32 as f32, lp.0 as i32 as f32))); return LRESULT(0) }
        WM_CLOSE => { panel::close(); let _ = DestroyWindow(h); return LRESULT(0) }
        WM_DESTROY => { let _ = Shell_NotifyIconW(NIM_DELETE, &tray(h)); PostQuitMessage(0); return LRESULT(0) }
        // For tests: as if you had chosen this in the menu.
        #[cfg(debug_assertions)]
        _ if m == WM_APP + 9 => { choose(h, wp.0 as i32); return LRESULT(0) }
        // The taskbar began again, without our icon.
        _ if m == *TASKBAR => { if !hidden_test() { add_tray(h) } return LRESULT(0) }
        _ => {}
    }
    DefWindowProcW(h, m, wp, lp)
}
static TASKBAR: std::sync::LazyLock<u32> = std::sync::LazyLock::new(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
fn tray(h: HWND) -> NOTIFYICONDATAW { NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, ..Default::default() } }
fn add_tray(h: HWND) {
    unsafe {
        let mut t = tray(h);
        t.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        t.uCallbackMessage = WM_TRAY;
        t.hIcon = GetModuleHandleW(None).ok().and_then(|i| LoadImageW(Some(i.into()), PCWSTR(1 as _), IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_DEFAULTCOLOR).ok()).map(|i| HICON(i.0)).unwrap_or_default();
        for (d, c) in t.szTip.iter_mut().zip("Chuck & Holly".encode_utf16()) { *d = c }
        let _ = Shell_NotifyIconW(NIM_ADD, &t);
    }
}
/// Asks a copy that's open to close, for the installer.
pub fn quit() { unsafe { if let Ok(h) = FindWindowW(MAIN, None) { let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)); } } }

pub fn run() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let test = hidden_test();
        let _one = CreateMutexW(None, true, if test { w!("ChuckAndHollyTest") } else { w!("ChuckAndHollyOne") });
        if GetLastError() == ERROR_ALREADY_EXISTS && !test { if let Ok(h) = FindWindowW(MAIN, None) { let _ = PostMessageW(Some(h), WM_COME, WPARAM(0), LPARAM(0)); } return }
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(pal_proc), hInstance: inst, lpszClassName: CLASS, ..Default::default() });
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(main_proc), hInstance: inst, lpszClassName: MAIN, ..Default::default() });
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(toy_proc), hInstance: inst, lpszClassName: toys::CLASS, ..Default::default() });
        let Ok(main) = CreateWindowExW(WS_EX_TOOLWINDOW, MAIN, w!("Chuck & Holly"), WS_POPUP, 0, 0, 0, 0, None, None, Some(inst), None) else { return };
        let keep = Keep::load();
        let (area, dpi) = work_area(0.0, 0.0);
        let mut pals = vec![];
        for girl in [true, false] {
            let Ok(win) = CreateWindowExW(WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST, CLASS, PCWSTR::null(), WS_POPUP, 0, 0, 0, 0, None, None, Some(inst), None) else { return };
            let kept = if girl { keep.holly_x } else { keep.chuck_x };
            let x = if kept == -1 { area.right as f32 - if girl { 590.0 } else { 350.0 } * keep.scale as f32 / 100.0 * dpi } else { kept as f32 };
            let (area, dpi) = work_area(x, area.bottom as f32 - 20.0);
            pals.push(Pal::new(girl, win, x.clamp(area.left as f32 + 40.0, area.right as f32 - 40.0), area, dpi));
        }
        let mut app = App::new(keep, main, pals);
        applied(&mut app);
        APP.with(|a| *a.borrow_mut() = Some(app));
        if !test { add_tray(main); let _ = WTSRegisterSessionNotification(main, NOTIFY_FOR_THIS_SESSION); }
        senses::start();
        // An ordinary timer of Windows only knows steps of 16 ms and waits for everything else, and that looked like stuttering.
        let Ok(clock) = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0).or_else(|_| CreateWaitableTimerExW(None, None, 0, TIMER_ALL_ACCESS.0)) else { return };
        let mut next = Instant::now();
        let mut m = MSG::default();
        loop {
            let left = next.saturating_duration_since(Instant::now());
            if !left.is_zero() {
                let _ = SetWaitableTimer(clock, &-((left.as_nanos() / 100).max(1) as i64), 0, None, None, false);
                MsgWaitForMultipleObjectsEx(Some(&[clock]), INFINITE, QUEUE_STATUS_FLAGS(QS_ALLINPUT.0 & !QS_RAWINPUT.0), MWMO_INPUTAVAILABLE);
            }
            // A mouse can say a thousand things a second: they still move in time.
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT { return }
                if crate::panel::key(&m) { continue }
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
                if Instant::now() >= next { break }
            }
            let now = Instant::now();
            if now < next { continue }
            let (step, behind) = with(|a| { a.tick(); (a.pace(), a.behind()) }).unwrap_or((0.05, false));
            let live = crate::panel::live();
            // Settings that are still open somewhere behind the game wait too.
            let step = Duration::from_secs_f32(if behind && live >= 0.5 { step } else { step.min(live) });
            next += step;
            if next < now { next = now + step }
        }
    }
}

/// Moods as a picture, to look at without putting anything on the screen. CH_NEW=1 are the newer ones.
/// All the animals, a pair in each row, in a few moods.
pub fn kinds(file: &str) {
    use Mood::*;
    let (words, s, moods) = (Words::new(), 0.62, [Idle, Dance, Love, Sleep, Angry, Laugh]);
    let (w, h) = ((ROOM.2 * s) as u32, ((ROOM.3 - 90.0) * s) as u32);
    let from = |n: &str, d: usize| std::env::var(n).ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(d);
    let (first, many, mouth, wear) = (from("CH_FIRST", puppet::MONSTERS), from("CH_MANY", 5), from("CH_MOUTH", 1), from("CH_WEAR", 0) as u32);
    let Some(mut big) = Pixmap::new(w * 12, h * many as u32) else { return };
    big.fill(tiny_skia::Color::from_rgba8(214, 236, 255, 255));
    for r in 0..many { let body = first + r; if body >= BODIES.len() { break } for (i, m) in moods.into_iter().enumerate() { for girl in [true, false] {
        let own = BODIES[body].own().unwrap_or((0, 6));
        let o = pose(m, if m == Angry { 0.12 } else { 0.4 }, 0.4, girl, body, Beat { at: 0.4, loud: 0.8, on: m == Dance, ..Default::default() }, if girl { 1.0 } else { -1.0 });
        let Some(mut px) = Pixmap::new(w, (ROOM.3 * s) as u32) else { return };
        puppet::draw(&mut px, 0.0, &puppet::Look { girl, body, skin: if girl { own.0 } else { own.1 }, mouth, wear, ..Default::default() }, &o, &[], None, None, 9, &words, s);
        big.draw_pixmap(((i as u32 * 2 + !girl as u32) * w) as i32, (r as u32 * h) as i32 - (90.0 * s) as i32, px.as_ref(), &Default::default(), Default::default(), None);
    } } }
    let _ = big.save_png(file);
}
pub fn sheet(file: &str) {
    let words = Words::new();
    let s = 0.7;
    let (w, h) = ((ROOM.2 * s) as u32, (ROOM.3 * s) as u32);
    let from = |n: &str| std::env::var(n).ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let (body, mouth, colours, wear) = (from("CH_BODY"), from("CH_MOUTH"), from("CH_COLOURS"), from("CH_WEAR") as u32);
    use Mood::*;
    let all: &[Mood] = if from("CH_NEW") == 2 { &[Catch, Toss, Rewind, Comfort, Shout, Knob, Zip, Spin, Blown, Peek, Sweep, Bag, Plug, TryOn, PowerUp, Worry, Search, Hot, Point, Munch, Bath, Paint, Show, Flip, Stand, Juggle, Bow, Shiver, Rain, Proud, Mope, Carry, Shoot, Block, Ready, Kick, Fish, Pull, Purr, Knock, Slide, Roar, Wag] } else if from("CH_NEW") == 1 { &[Hug, Five, Boo, Whisper, Angry, Sorry, Eat, Fist, Run, Fly, Cling, Dizzy, Sulk, Laugh, Ears, Nod, Clap, Photo, Amazed, Lonely, Think, Board, Focus, Breathe, Eyebreak, Cake, Sing, Idle] } else { &[Idle, Late, Dance, Quiet, Call, Sip, Sleep, Weak, Film, Cosy, Wave, Look, Hop, Yawn, Walk, Cheer, Love, Tickle, Giggle, Held, Land] };
    let across = 8;
    let Some(mut big) = Pixmap::new(w * 2 * across, h * (all.len() as u32).div_ceil(across)) else { return };
    big.fill(tiny_skia::Color::from_rgba8(214, 236, 255, 255));
    for (i, m) in all.iter().copied().enumerate() {
        for girl in [true, false] {
            let t = match m { Yawn => 1.3, Hop | Cheer => 0.28, Land => 0.05, Five => 0.62, Breathe => 3.9, Angry => 0.12, Catch | Zip | Paint | Kick => 1.6, Flip => 0.2, Spin => 0.1, Toss => 0.45, Shoot => 0.4, _ => 0.4 };
            let way = if girl { 1.0 } else { -1.0 };
            // Some have an answer of the other one.
            let m = match (m, girl) { (Boo, false) => Scared, (Whisper, false) => Listen, (Sorry, false) => Angry, _ => m };
            let mut o = pose(m, t, 0.4, girl, body, Beat { at: 0.4, loud: 0.8, on: m == Dance, ..Default::default() }, way);
            if m == Sulk { o.sink = BODIES[body].peek(); o.hole = 1.0; o.hearts = 2.0 }
            o.food = i as u8 % 12;
            if m == Cling || m == Idle && from("CH_NEW") == 1 { o.dangle = 1.0 }
            let Some(mut px) = Pixmap::new(w, h) else { return };
            let say = match (m, girl) { (Quiet, true) => Some(("Shh, I’ll be quiet", 1.0)), (Sip, true) => Some(("Sip time?", 1.0)), (Sorry, true) => Some(("Sorry…", 1.0)), (Cake, false) => Some(("We’re even better friends now, you and the two of us!", 1.0)), _ => None };
            let board = match (m, girl) { (Call, _) => Some(("On a call", true)), (Board, true) => Some(("Call mum", false)), (Board, _) => Some((if mouth == 3 { "माँ को फ़ोन करना ☕" } else { "Buy milk, eggs and a present for Mia" }, false)), _ => None };
            puppet::draw(&mut px, 0.0, &puppet::Look { girl, body, skin: colours + if girl { 0 } else { 6 }, mouth, wear, ..Default::default() }, &o, &[], say, board, 9, &words, s);
            let (x, y) = ((i as u32 % across) * 2 * w + if girl { 0 } else { w }, (i as u32 / across) * h);
            big.draw_pixmap(x as i32, y as i32, px.as_ref(), &Default::default(), Default::default(), None);
        }
    }
    let _ = big.save_png(file);
}
/// How they sit, hang at the edges and look as you design them.
pub fn poses(file: &str) {
    use Mood::*;
    let (words, s) = (Words::new(), 0.62);
    let (w, h) = ((ROOM.2 * s) as u32, (ROOM.3 * s) as u32);
    let body = std::env::var("CH_BODY").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let Some(mut big) = Pixmap::new(w * 10, h * 4) else { return };
    big.fill(tiny_skia::Color::from_rgba8(214, 236, 255, 255));
    let mut put = |n: u32, look: puppet::Look, o: Pose, say: Option<(&str, f32)>| {
        let Some(mut px) = Pixmap::new(w, h) else { return };
        puppet::draw(&mut px, 0.0, &look, &o, &[], say, None, 9, &words, s);
        big.draw_pixmap((n % 10 * w) as i32, (n / 10 * h) as i32, px.as_ref(), &Default::default(), Default::default(), None);
    };
    let me = |girl: bool| puppet::Look { girl, body, skin: if body >= puppet::MONSTERS { BODIES[body].own().map_or(0, |o| if girl { o.0 } else { o.1 }) } else if girl { 0 } else { 6 }, ..Default::default() };
    for (i, m) in [Idle, Sleep, Wave, Cling, Slip].into_iter().enumerate() { for girl in [true, false] { let mut o = pose(m, 0.6, 0.4, girl, body, Beat::default(), 1.0); if m != Slip { crate::act::seat(&mut o, m, body, 0.7) } put(i as u32 * 2 + !girl as u32, me(girl), o, None) } }
    for (i, (side, m, say)) in [(1, Idle, None), (2, Idle, None), (3, Idle, None), (1, Wave, Some("Peekaboo! It’s me")), (2, Wave, Some("Hi!")), (3, Wave, Some("Hello down there, how are you?")), (1, Sleep, None), (2, Laugh, None), (3, Love, None), (1, Angry, Some("Hmph!"))].into_iter().enumerate() { let girl = i % 2 == 0; let mut o = pose(m, 0.6, 0.4, girl, body, Beat::default(), 1.0); { let e = crate::act::hang(&mut o, m, side, body); o.edge = e }; put(10 + i as u32, me(girl), o, say.map(|t| (t, 1.0))) }
    for (i, m) in [Sway, Near, Lift, Water, Near].into_iter().enumerate() { for girl in [true, false] { let o = pose(m, if i == 4 { 0.6 } else { 2.6 }, 0.6, girl, body, Beat::default(), if girl { 1.0 } else { -1.0 }); put(20 + i as u32 * 2 + !girl as u32, me(girl), o, None) } }
    for i in 0..10u8 { let girl = i % 2 == 0; let o = pose(Idle, 0.6, 0.4, girl, body, Beat::default(), 1.0); put(30 + i as u32, puppet::Look { skin: if i < 5 { puppet::mixed(i as i32 * 72, 20 + i as i32 * 18) } else { me(girl).skin }, own: Own { ears: i % 8, marks: i % 7, ink: [0, 1, 2, 3, 4, 5, 0, 6, 7, 0][i as usize], cheeks: i % 6 }, ..me(girl) }, o, None) }
    let _ = big.save_png(file);
}
/// Holly's face, for the icon.
pub fn face(file: &str) {
    let words = Words::new();
    let Some(mut px) = Pixmap::new((ROOM.2 * 2.0) as u32, (ROOM.3 * 2.0) as u32) else { return };
    let o = pose(Mood::Idle, 0.0, 0.0, true, 0, Beat::default(), 1.0);
    puppet::draw(&mut px, 0.0, &Look { girl: true, body: 0, skin: 0, ..Default::default() }, &o, &[], None, None, 0, &words, 2.0);
    let _ = px.save_png(file);
}
