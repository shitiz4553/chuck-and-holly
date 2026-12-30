//! The other windows: where one could sit, and what's in front.
use std::mem::size_of;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::BOOL;

/// For tests: far off the screen, and not beside the clock.
pub fn hidden_test() -> bool { std::env::var_os("CH_AWAY").is_some() }
/// How far up a test is moved.
pub const UP: i32 = 9000;

pub fn work_area(x: f32, y: f32) -> (RECT, f32) {
    unsafe {
        let m = MonitorFromPoint(POINT { x: x as i32, y: y as i32 }, MONITOR_DEFAULTTONEAREST);
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(m, &mut i);
        let (mut dx, mut dy) = (96, 96);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        (i.rcWork, dx as f32 / 96.0)
    }
}
/// All screens: where there's room on them.
pub fn screens() -> Vec<RECT> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(m, &mut i).as_bool() { (*(l.0 as *mut Vec<RECT>)).push(i.rcWork) }
        true.into()
    }
    let mut all: Vec<RECT> = vec![];
    unsafe { let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut all as *mut _ as isize)); }
    all
}
/// The screen beside this one, on the left or on the right, that one could simply walk to. Gives back which side that is.
pub fn beside(all: &[RECT], me: &RECT) -> Vec<(RECT, f32)> {
    all.iter().filter(|r| *r != me && (r.bottom - me.bottom).abs() < 600).filter_map(|r| if (r.left - me.right).abs() < 120 { Some((*r, 1.0)) } else if (r.right - me.left).abs() < 120 { Some((*r, -1.0)) } else { None }).collect()
}
/// How often the screen shows a new picture, in a second.
pub fn refresh() -> f32 {
    let n = unsafe { let d = GetDC(None); let n = GetDeviceCaps(Some(d), VREFRESH); ReleaseDC(None, d); n };
    if n < 24 { 60.0 } else { n as f32 }
}
fn class(w: HWND) -> String { let mut n = [0u16; 64]; let l = unsafe { GetClassNameW(w, &mut n) } as usize; String::from_utf16_lossy(&n[..l]) }
const SHELL: [&str; 7] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "XamlExplorerHostIslandWindow", "Windows.UI.Core.CoreWindow", "Windows.UI.Composition.DesktopWindowContentBridge"];
/// Would a window like this be a film or a game that fills its whole screen? Some games leave out a line of dots on purpose.
/// One that's only made as big as it gets still has its title, and doesn't count. A game without a border has none.
fn whole(r: &RECT, m: &RECT, zoomed: bool, style: u32, ex: u32) -> bool {
    // Our own kind of window covers the screen too, now and then: one you can click through isn't a film.
    r.left <= m.left + 2 && r.top <= m.top + 2 && r.right >= m.right - 2 && r.bottom >= m.bottom - 2 && !(zoomed && style & WS_CAPTION.0 == WS_CAPTION.0) && ex & (WS_EX_TRANSPARENT.0 | WS_EX_TOOLWINDOW.0) == 0
}
fn fills(w: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(w).as_bool() || IsIconic(w).as_bool() { return false }
        let mut r = RECT::default();
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetWindowRect(w, &mut r).is_err() || !GetMonitorInfoW(MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST), &mut i).as_bool() { return false }
        whole(&r, &i.rcMonitor, IsZoomed(w).as_bool(), GetWindowLongPtrW(w, GWL_STYLE) as u32, GetWindowLongPtrW(w, GWL_EXSTYLE) as u32) && !SHELL.contains(&class(w).as_str())
    }
}
/// The window in front, if it fills its whole screen like a film or a game.
pub fn full_screen() -> Option<HWND> { let f = unsafe { GetForegroundWindow() }; (!f.is_invalid() && fills(f)).then_some(f) }
/// Is this one still there, or another one like it? You may be writing to somebody on your other screen meanwhile:
/// it stays the one that counts as long as it fills the screen where they would be.
pub fn still_full(w: HWND, spots: &[(f32, f32)]) -> Option<HWND> {
    unsafe {
        let f = GetForegroundWindow();
        // Between two windows there's none in front for a moment.
        if f.is_invalid() { return Some(w) }
        if fills(f) { return Some(f) }
        let here = MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST);
        (f != w && fills(w) && MonitorFromWindow(f, MONITOR_DEFAULTTONEAREST) != here && spots.iter().any(|s| MonitorFromPoint(POINT { x: s.0 as i32, y: s.1 as i32 - 20 }, MONITOR_DEFAULTTONEAREST) == here)).then_some(w)
    }
}
/// Which program a window belongs to.
pub fn program(w: HWND) -> Option<String> {
    use windows::Win32::System::Threading::*;
    unsafe {
        let mut id = 0u32;
        GetWindowThreadProcessId(w, Some(&mut id));
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let (mut b, mut n) = ([0u16; 1024], 1024);
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(p);
        ok.then(|| String::from_utf16_lossy(&b[..n as usize]))
    }
}
/// Is Windows showing a message now, in its corner? Then where. It sees only that small window, not what's in it.
pub fn toast() -> Option<f32> {
    unsafe {
        let mut w = HWND::default();
        for _ in 0..24 {
            w = FindWindowExW(None, Some(w), windows::core::w!("Windows.UI.Core.CoreWindow"), None).ok()?;
            if !IsWindowVisible(w).as_bool() || cloaked(w) { continue }
            let mut r = RECT::default();
            let _ = GetWindowRect(w, &mut r);
            let (a, d) = work_area((r.left + r.right) as f32 / 2.0, (r.top + r.bottom) as f32 / 2.0);
            let (wide, tall) = ((r.right - r.left) as f32 / d, (r.bottom - r.top) as f32 / d);
            // The list of all messages is as tall as the screen, and a new one isn't.
            if !(250.0..520.0).contains(&wide) || !(50.0..380.0).contains(&tall) || (r.right as f32) < a.right as f32 - 90.0 * d { continue }
            if program(w).is_some_and(|p| p.to_ascii_lowercase().ends_with("shellexperiencehost.exe")) { return Some((r.left + r.right) as f32 / 2.0) }
        }
        None
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Seat { At(RECT), Small, Gone }
fn cloaked(w: HWND) -> bool { let mut c = 0u32; unsafe { DwmGetWindowAttribute(w, DWMWA_CLOAKED, &mut c as *mut u32 as _, 4) }.is_ok() && c != 0 }
/// Where a window is that somebody sits on.
pub fn seat(w: HWND) -> Seat {
    unsafe {
        if !IsWindow(Some(w)).as_bool() || !IsWindowVisible(w).as_bool() { return Seat::Gone }
        if IsIconic(w).as_bool() { return Seat::Small }
        let mut r = RECT::default();
        // Without the invisible edge that Windows has around it.
        if DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut RECT as _, size_of::<RECT>() as u32).is_err() && GetWindowRect(w, &mut r).is_err() { return Seat::Gone }
        if hidden_test() { r.top += UP; r.bottom += UP }
        Seat::At(r)
    }
}
/// All ordinary windows that can be seen, the one in front first.
pub fn windows() -> Vec<(HWND, RECT)> {
    unsafe extern "system" fn each(w: HWND, l: LPARAM) -> BOOL {
        let all = &mut *(l.0 as *mut Vec<(HWND, RECT)>);
        if !IsWindowVisible(w).as_bool() || IsIconic(w).as_bool() { return true.into() }
        let ex = GetWindowLongPtrW(w, GWL_EXSTYLE) as u32;
        if ex & (WS_EX_TOOLWINDOW.0 | WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0) != 0 { return true.into() }
        let name = class(w);
        if SHELL.contains(&name.as_str()) || hidden_test() && name != "ChTestWindow" || cloaked(w) { return true.into() }
        if let Seat::At(r) = seat(w) { if r.right - r.left > 160 && r.bottom - r.top > 60 { all.push((w, r)) } }
        true.into()
    }
    let mut all: Vec<(HWND, RECT)> = vec![];
    unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut all as *mut _ as isize)); }
    all
}
/// The window whose upper edge is here, if nothing is in front of it there.
pub fn edge(all: &[(HWND, RECT)], x: f32, y: f32, above: f32, below: f32) -> Option<(HWND, RECT)> {
    for (i, (w, r)) in all.iter().enumerate() {
        let top = r.top as f32;
        if y < top - above || y > top + below || x < r.left as f32 + 12.0 || x > r.right as f32 - 12.0 { continue }
        if !hidden(&all[..i], x, top) { return Some((*w, *r)) }
    }
    None
}
fn hidden(before: &[(HWND, RECT)], x: f32, top: f32) -> bool { before.iter().any(|(_, r)| (r.left as f32..r.right as f32).contains(&x) && r.top as f32 <= top + 5.0 && r.bottom as f32 > top + 5.0) }
/// Is something else in front of the place where it sits?
pub fn covered(all: &[(HWND, RECT)], w: HWND, x: f32) -> bool { all.iter().position(|v| v.0 == w).is_some_and(|i| hidden(&all[..i], x, all[i].1.top as f32)) }
#[cfg(test)]
mod tests {
    use super::*;
    fn w(n: isize, left: i32, top: i32, right: i32, bottom: i32) -> (HWND, RECT) { (HWND(n as _), RECT { left, top, right, bottom }) }
    #[test]
    fn a_game_fills_the_screen_and_a_big_window_does_not() {
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        let (m, all, title, bare) = (r(0, 0, 1920, 1080), r(0, 0, 1920, 1080), WS_OVERLAPPEDWINDOW.0, WS_POPUP.0);
        // Its place, whether it's as big as it gets, its style and its other style.
        for (w, zoomed, style, ex, yes, why) in [
            (all, false, bare, 0, true, "without a border"), (all, false, bare, WS_EX_TOPMOST.0, true, "exclusive"), (all, true, bare, 0, true, "without a border, and as big as it gets"),
            (r(0, 0, 1920, 1079), false, bare, 0, true, "one line short on purpose"), (r(-1, -1, 1921, 1081), false, bare, 0, true, "a little more than the screen"),
            (r(-8, -8, 1928, 1088), true, title, 0, false, "an ordinary window without a taskbar"), (r(0, 0, 1920, 1032), false, bare, 0, false, "the taskbar can be seen"),
            (r(200, 100, 1480, 820), false, title, 0, false, "a game in a window"), (all, false, bare, WS_EX_TRANSPARENT.0, false, "one you can click through"),
        ] { assert_eq!(whole(&w, &m, zoomed, style, ex), yes, "{why}") }
        assert!(whole(&r(1920, 0, 4480, 1440), &r(1920, 0, 4480, 1440), false, bare, 0));
    }
    #[test]
    fn it_sits_only_on_an_edge_you_can_see() {
        let all = [w(1, 0, 100, 300, 400), w(2, 100, 300, 900, 800)];
        assert_eq!(edge(&all, 150.0, 110.0, 40.0, 40.0).map(|v| v.0), Some(HWND(1 as _)));
        // The first one is in front of the second one's edge here, and not there.
        assert!(edge(&all, 200.0, 300.0, 40.0, 40.0).is_none());
        assert_eq!(edge(&all, 600.0, 300.0, 40.0, 40.0).map(|v| v.0), Some(HWND(2 as _)));
        assert!(covered(&all, HWND(2 as _), 200.0) && !covered(&all, HWND(2 as _), 600.0));
        assert!(edge(&all, 600.0, 500.0, 40.0, 40.0).is_none());
    }
}
