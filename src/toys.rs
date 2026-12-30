//! Things on the screen that aren't one of them: a ball, a hoop, a sofa. Each is a small window that exists only while it's needed.
use crate::desk::{hidden_test, UP};
use crate::puppet::*;
use crate::show::{layer, Paper};
use tiny_skia::*;
use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const CLASS: PCWSTR = windows::core::w!("ChuckAndHollyToy");
pub struct Toy { pub win: HWND, px: Pixmap, paper: Option<Paper>, key: Vec<i32>, at: (i32, i32), shown: bool, mid: (f32, f32), name: &'static str }
impl Drop for Toy { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.win); } } }
impl Toy {
    /// One that you can take or press, or one that the mouse goes through.
    pub fn new(name: &'static str, press: bool) -> Option<Toy> {
        unsafe {
            let inst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            let ex = WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | if press { Default::default() } else { WS_EX_TRANSPARENT };
            let title: Vec<u16> = name.encode_utf16().chain([0]).collect();
            let win = CreateWindowExW(ex, CLASS, PCWSTR(title.as_ptr()), WS_POPUP, 0, 0, 0, 0, None, None, Some(inst), None).ok()?;
            Some(Toy { win, px: Pixmap::new(1, 1)?, paper: None, key: vec![], at: (0, 0), shown: false, mid: (0.0, 0.0), name })
        }
    }
    /// Draws it if anything changed, and moves it if only its place did. `o` is where its own middle is in the window.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, x: f32, y: f32, o: (f32, f32), size: (f32, f32), s: f32, key: &[i32], f: impl FnOnce(&mut Pixmap, Transform)) {
        let (w, h) = ((size.0 * s).ceil().max(1.0) as u32, (size.1 * s).ceil().max(1.0) as u32);
        let at = ((x - o.0 * s).round() as i32, (y - o.1 * s).round() as i32 - if hidden_test() { UP } else { 0 });
        let mut k = key.to_vec();
        k.extend([w as i32, h as i32]);
        let same = k == self.key;
        self.mid = o;
        if same && self.shown && at == self.at { return }
        unsafe {
            if same && self.shown { let _ = SetWindowPos(self.win, None, at.0, at.1, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER); self.at = at; return }
            if (self.px.width(), self.px.height()) != (w, h) { let Some(n) = Pixmap::new(w, h) else { return }; self.px = n } else { self.px.fill(Color::TRANSPARENT) }
            f(&mut self.px, Transform::from_translate(o.0, o.1).post_scale(s, s));
            #[cfg(debug_assertions)]
            if let Some(d) = std::env::var_os("CH_SHOT") { let f = std::path::Path::new(&d).join(format!("toy-{}.png", self.name)); let _ = self.px.save_png(f.with_extension("new")); let _ = std::fs::rename(f.with_extension("new"), f); }
            let _ = self.name;
            layer(self.win, &self.px, &mut self.paper, POINT { x: at.0, y: at.1 });
            if !self.shown { let _ = SetWindowPos(self.win, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); }
        }
        (self.key, self.at, self.shown) = (k, at, true);
    }
    /// Where its own middle is on the screen. `s` is how big it was drawn.
    pub fn middle(&self, s: f32) -> (f32, f32) { (self.at.0 as f32 + self.mid.0 * s, self.at.1 as f32 + if hidden_test() { UP as f32 } else { 0.0 } + self.mid.1 * s) }
    pub fn hide(&mut self) { if self.shown { self.shown = false; self.key.clear(); let _ = unsafe { ShowWindow(self.win, SW_HIDE) }; } }
    /// Behind the two of them.
    pub fn below(&self, w: HWND) { unsafe { let _ = SetWindowPos(self.win, Some(w), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } }
}
const WOOD: Rgb = (214, 146, 84);
const STEEL: Rgb = (90, 78, 128);

/// The hoop, with the pole at x = 0 and the rim's middle at `side` * 108, at y = 0.
pub fn hoop(px: &mut Pixmap, t: Transform, side: f32, swing: f32) {
    let mut p = Pen { px, t };
    p.fill(boxy(if side > 0.0 { 8.0 } else { -22.0 }, -128.0, 14.0, 150.0, 6.0), (208, 200, 230));
    p.fill(boxy(if side > 0.0 { 10.0 } else { -20.0 }, -128.0, 10.0, 150.0, 5.0), WHITE);
    p.line(&format!("M{0} -72L{0} -26", 15.0 * side), HOT, 6.0);
    p.line(&format!("M{} 2L{} 2", 20.0 * side, 62.0 * side), STEEL, 9.0);
    for i in 0..6 { let x = 108.0 * side - 42.0 + i as f32 * 16.8; let k = 108.0 * side + (x - 108.0 * side) * 0.55 + swing * 10.0; p.line(&format!("M{x} 4L{k} 74"), WHITE, 4.0) }
    for (y, k) in [(26.0, 0.86f32), (50.0, 0.7)] { p.line(&format!("M{} {y}Q{} {} {} {y}", 108.0 * side - 42.0 * k + swing * y * 0.1, 108.0 * side, y + 9.0, 108.0 * side + 42.0 * k + swing * y * 0.1), WHITE, 3.6) }
    p.line(&format!("M{} 0L{} 0", 108.0 * side - 47.0, 108.0 * side + 47.0), (232, 84, 24), 11.0);
    p.line(&format!("M{} -2L{} -2", 108.0 * side - 44.0, 108.0 * side + 44.0), (255, 140, 60), 4.0);
}
/// The rubber band you pull, and where the ball will go.
pub fn aim(px: &mut Pixmap, t: Transform, from: (f32, f32), pull: (f32, f32), way: &[(f32, f32)]) {
    let mut p = Pen { px, t };
    let l = pull.0.hypot(pull.1).max(1.0);
    let (nx, ny) = (-pull.1 / l * 24.0, pull.0 / l * 24.0);
    for k in [-1.0, 1.0] { p.line(&format!("M{} {}L{} {}", from.0 + nx * k, from.1 + ny * k, from.0 + pull.0, from.1 + pull.1), HOT, 7.0) }
    p.dot(from.0 + pull.0, from.1 + pull.1, 9.0, HOT);
    for (i, (x, y)) in way.iter().enumerate() { let r = 8.5 - i as f32 * 0.5; p.dot(*x, *y + 1.5, r + 2.0, VIOLET); p.dot(*x, *y, r, WHITE) }
}
pub fn goal(px: &mut Pixmap, t: Transform, side: f32) {
    let mut p = Pen { px, t };
    let x = |v: f32| v * side;
    for i in 0..9 { let y = -400.0 + i as f32 * 50.0; p.line(&format!("M{} {y}L{} {}", x(0.0), x(150.0), y.min(-6.0).max(-330.0 + i as f32 * 41.0)), (214, 206, 236), 3.0) }
    for i in 0..5 { let u = i as f32 * 36.0; p.line(&format!("M{} {}L{} 0", x(u), -400.0 + u * 0.48, x(u)), (214, 206, 236), 3.0) }
    for (w, c) in [(17.0, (196, 184, 224)), (11.0, WHITE)] { p.line(&format!("M{0} -2L{0} -404", x(0.0)), c, w); p.line(&format!("M{} -404L{} -330L{} -2", x(0.0), x(150.0), x(150.0)), c, w * 0.6) }
}
/// A little hill of grass for the ball.
pub fn tee(px: &mut Pixmap, t: Transform, h: f32) { let mut p = Pen { px, t }; p.fill(path(&format!("M-58 0C-40 -20 -26 -{0} -16 -{h}Q0 -{1} 16 -{h}C26 -{0} 40 -20 58 0Z", h * 0.6, h + 4.0)), (62, 168, 92)); p.fill(path(&format!("M-50 0C-34 -20 -22 -{0} -14 -{h}Q-2 -{1} 10 -{h}C16 -{0} 22 -20 30 0Z", h * 0.6, h + 3.0)), (96, 208, 116)); p.dot(-18.0, -34.0, 5.0, WHITE); p.dot(-18.0, -34.0, 2.2, SUN); p.dot(4.0, -72.0, 4.4, WHITE); p.dot(4.0, -72.0, 2.0, SUN) }
/// Football's own ball.
pub fn football(p: &mut Pen, turn: f32) {
    p.dot(0.0, 0.0, 30.0, (196, 184, 224)); p.dot(-1.0, -1.5, 28.0, WHITE);
    let mut q = p.at(0.0, 0.0, turn, 1.0);
    let five = |r: f32, o: f32| (0..5).map(|i| { let a = (i as f32 * 72.0 + o).to_radians(); format!("{}{} {}", if i == 0 { "M" } else { "L" }, r * a.cos(), r * a.sin()) }).collect::<String>() + "Z";
    q.fill(path(&five(11.0, -90.0)), INK);
    for i in 0..5 { let a = (i as f32 * 72.0 - 90.0).to_radians(); q.line(&format!("M{} {}L{} {}", 11.0 * a.cos(), 11.0 * a.sin(), 20.0 * a.cos(), 20.0 * a.sin()), INK, 2.6); q.dot(24.0 * a.cos(), 24.0 * a.sin(), 5.4, INK) }
}
/// Pins, each fallen as far as its number says: 0 stands and 1 lies.
pub fn pins(px: &mut Pixmap, t: Transform, all: &[(f32, f32)], way: f32) {
    for (x, k) in all { let mut p = Pen { px, t }; let mut p = p.at(*x, 0.0, 88.0 * k * way, 1.0);
        p.fill(path("M-15 0C-28 -34 -16 -54 -11 -72C-20 -98 20 -98 11 -72C16 -54 28 -34 15 0Z"), (208, 200, 230)); p.fill(path("M-13 -2C-25 -34 -14 -54 -9 -72C-17 -95 15 -95 9 -72C14 -54 24 -34 12 -2Z"), WHITE);
        for y in [-64.0, -56.0] { p.line(&format!("M-9 {y}L9 {y}"), HOT, 4.0) } }
}
pub fn balloon(px: &mut Pixmap, t: Transform, lean: f32) {
    let mut p = Pen { px, t }; let mut p = p.at(0.0, 0.0, lean, 1.0);
    p.line("M0 50Q14 74 0 92Q-12 108 2 126", (150, 136, 186), 3.0);
    p.fill(path("M0 50C-56 24 -50 -56 0 -56C50 -56 56 24 0 50Z"), (222, 38, 98)); p.fill(path("M-1 46C-52 22 -47 -54 -1 -54C45 -54 50 22 -1 46Z"), HOT); p.fill(path("M-9 56L9 56L0 44Z"), HOT);
    p.at(-20.0, -24.0, 24.0, 1.0).fill(oval(0.0, 0.0, 8.0, 15.0), (255, 170, 198));
}
/// Nine fields. 1 is yours, a heart, and 2 is theirs, a star. `line` are the three that won.
pub fn tic(px: &mut Pixmap, t: Transform, at: &[u8; 9], line: Option<[usize; 3]>) {
    let mut p = Pen { px, t };
    p.fill(boxy(-150.0, -146.0, 300.0, 300.0, 30.0), (196, 180, 236)); p.fill(boxy(-150.0, -150.0, 300.0, 300.0, 30.0), WHITE);
    for i in [-1.0, 1.0] { p.line(&format!("M{0} -122L{0} 122", i * 45.0), (222, 212, 246), 9.0); p.line(&format!("M-122 {0}L122 {0}", i * 45.0), (222, 212, 246), 9.0) }
    for (i, v) in at.iter().enumerate() {
        let (x, y) = ((i % 3) as f32 * 90.0 - 90.0, (i / 3) as f32 * 90.0 - 90.0);
        if line.is_some_and(|l| l.contains(&i)) { p.fill(boxy(x - 40.0, y - 40.0, 80.0, 80.0, 16.0), (255, 232, 160)) }
        match v { 1 => p.heart(x, y, 1.35, 0.0, HOT), 2 => p.star(x, y + 2.0, 32.0, VIOLET), _ => {} }
    }
}
pub fn holes(px: &mut Pixmap, t: Transform, n: usize, gap: f32) { let mut p = Pen { px, t }; for i in 0..n { let x = (i as f32 - (n as f32 - 1.0) / 2.0) * gap; p.fill(oval(x, 0.0, 104.0, 16.0), (120, 92, 190)); p.fill(oval(x, 2.0, 94.0, 12.0), DEEP) } }
/// Something that falls: a food, or a hot chilli that nobody should eat.
pub fn snack(px: &mut Pixmap, t: Transform, what: u8, turn: f32) {
    let mut p = Pen { px, t }; let mut p = p.at(0.0, 0.0, turn, 1.0);
    if what < 12 { return food(&mut p, what) }
    p.line("M12 -24Q16 -34 26 -36", (82, 190, 96), 7.0); p.fill(path("M2 -22Q16 -30 26 -18C30 10 10 34 -26 36C-6 22 -4 4 2 -22Z"), (232, 48, 48)); p.line("M10 -12Q14 4 4 16", (255, 150, 140), 4.0)
}
/// From one hand to the other, with a ribbon in the middle.
pub fn rope(px: &mut Pixmap, t: Transform, a: (f32, f32), b: (f32, f32), knot: f32, held: bool) {
    let mut p = Pen { px, t };
    let (mx, my) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0 + if held { 2.0 } else { 26.0 });
    for (w, c) in [(14.0, (184, 128, 66)), (9.0, (238, 194, 128))] { p.line(&format!("M{} {}Q{mx} {my} {} {}", a.0, a.1, b.0, b.1), c, w) }
    let q = (knot - a.0) / (b.0 - a.0); let y = a.1 * (1.0 - q) * (1.0 - q) + 2.0 * my * q * (1.0 - q) + b.1 * q * q;
    p.fill(path(&format!("M{0} {1}L{2} {3}L{4} {3}Z", knot, y, knot - 13.0, y + 34.0, knot + 13.0)), HOT); p.dot(knot, y, 9.0, HOT);
    p.dot(b.0, b.1 + 2.0, 27.0, (222, 38, 98)); p.dot(b.0, b.1, 27.0, HOT); p.dot(b.0, b.1, 15.0, WHITE);
}
/// What hangs on a fishing line. 0 is nothing yet.
pub const CATCH: [&str; 7] = ["", "a little fish", "an old boot", "a starfish", "a treasure", "a heart", "a rubber duck"];
pub fn line(px: &mut Pixmap, t: Transform, long: f32, bob: f32, got: u8) {
    let mut p = Pen { px, t };
    p.line(&format!("M0 0L0 {}", long + bob), (120, 108, 160), 3.0);
    let mut q = p.at(0.0, long + bob, 0.0, 1.0);
    match got {
        0 => { q.dot(0.0, 0.0, 13.0, WHITE); q.fill(path("M-13 0C-13 -17 13 -17 13 0Z"), HOT); q.line("M0 14L0 30Q0 40 -8 36", STEEL, 3.4) }
        1 => { let mut q = q.at(0.0, 30.0, -70.0, 1.0); food(&mut q, 2) }
        2 => { q.fill(path("M-14 6L12 6L12 34Q34 36 34 50L-14 50Z"), (150, 98, 62)); q.fill(boxy(-17.0, 48.0, 54.0, 8.0, 3.0), INK); q.fill(boxy(-17.0, 2.0, 32.0, 9.0, 3.0), (190, 134, 90)) }
        3 => q.star(0.0, 28.0, 28.0, ORANGE),
        4 => { q.fill(boxy(-30.0, 16.0, 60.0, 40.0, 7.0), WOOD); q.fill(path("M-30 26C-30 -2 30 -2 30 26Z"), (184, 118, 60)); q.fill(boxy(-7.0, 18.0, 14.0, 16.0, 3.0), SUN); for x in [-16.0, -4.0, 9.0] { q.dot(x, 8.0, 6.0, SUN) } }
        5 => q.heart(0.0, 30.0, 1.3, 0.0, HOT),
        _ => { q.fill(path("M-28 34Q-34 14 -14 22Q-20 -2 4 -2Q24 -2 20 20Q40 30 22 46Q-16 56 -28 34Z"), SUN); q.dot(6.0, 11.0, 3.6, INK); q.fill(path("M20 12L36 17L20 22Z"), ORANGE) }
    }
}
/// A sign with words on it, and a cross to close it.
pub fn sign(px: &mut Pixmap, t: Transform, words: &Words, a: &str, b: &str, wide: f32, s: f32) {
    let mut p = Pen { px, t };
    let h = if b.is_empty() { 58.0 } else { 92.0 };
    p.fade(boxy(-wide / 2.0, 5.0, wide, h, 26.0), INK, 0.2); p.fill(boxy(-wide / 2.0, 0.0, wide, h, 26.0), WHITE);
    let x = wide / 2.0 - 34.0;
    p.dot(x, 29.0, 16.0, (236, 226, 255)); p.line(&format!("M{} 23L{} 35", x - 6.0, x + 6.0), VIOLET, 5.0); p.line(&format!("M{} 23L{} 35", x + 6.0, x - 6.0), VIOLET, 5.0);
    let mut put = |t: &str, y: f32, size: f32, c: Rgb| { let f = size * s; let w = words.wide(t, f); let mut at = Point::from_xy(-17.0, y); p.t.map_point(&mut at); words.write(p.px, t, f, at.x - w / 2.0, at.y, c, 1.0) };
    put(a, 39.0, 30.0, INK);
    if !b.is_empty() { put(b, 72.0, 21.0, VIOLET) }
}
pub fn sign_wide(words: &Words, a: &str, b: &str) -> f32 { words.wide(a, 30.0).max(words.wide(b, 21.0)) + 118.0 }

pub fn sofa(px: &mut Pixmap, t: Transform) {
    let mut p = Pen { px, t };
    let (c, d) = ((122, 200, 236), (72, 158, 204));
    for x in [-206.0, 192.0] { p.fill(boxy(x, -16.0, 16.0, 18.0, 5.0), WOOD) }
    p.fill(boxy(-214.0, -204.0, 428.0, 180.0, 44.0), d); p.fill(boxy(-214.0, -208.0, 428.0, 178.0, 44.0), c);
    p.line("M0 -188L0 -84", d, 5.0);
    p.fill(boxy(-196.0, -84.0, 392.0, 68.0, 22.0), d); p.fill(boxy(-196.0, -88.0, 392.0, 62.0, 22.0), (146, 214, 244));
    for x in [-238.0, 178.0] { p.fill(boxy(x, -134.0, 60.0, 122.0, 28.0), d); p.fill(boxy(x, -138.0, 60.0, 120.0, 28.0), c) }
    p.at(-148.0, -122.0, -14.0, 1.0).fill(boxy(-30.0, -30.0, 60.0, 60.0, 14.0), SUN); p.at(146.0, -122.0, 12.0, 1.0).fill(boxy(-30.0, -30.0, 60.0, 60.0, 14.0), PINK); p.heart(146.0, -122.0, 0.7, 12.0, WHITE);
}
pub fn plant(px: &mut Pixmap, t: Transform) {
    let mut p = Pen { px, t };
    for (a, l, c) in [(-52.0, 96.0, (64, 176, 96)), (52.0, 96.0, (64, 176, 96)), (-26.0, 124.0, (92, 204, 116)), (28.0, 120.0, (92, 204, 116)), (0.0, 138.0, (118, 222, 130))] { let mut q = p.at(0.0, -74.0, a, 1.0); q.fill(path(&format!("M0 0C-34 {0} -26 {1} 0 -{l}C26 {1} 34 {0} 0 0Z", -l * 0.4, -l * 0.8)), c); q.line(&format!("M0 -8L0 {}", -l * 0.8), (52, 150, 84), 3.0) }
    p.fill(path("M-40 -78L40 -78L30 0L-30 0Z"), (238, 120, 80)); p.fill(boxy(-46.0, -86.0, 92.0, 20.0, 8.0), (255, 146, 104));
    for s in [-1.0, 1.0] { p.dot(s * 13.0, -44.0, 4.6, INK) } p.line("M-7 -34Q0 -26 7 -34", INK, 4.0);
}
/// Fairy lights between two poles. `on` says which of them shine brighter now.
pub fn lights(px: &mut Pixmap, t: Transform, wide: f32, on: i32) {
    let mut p = Pen { px, t };
    let h = wide / 2.0;
    for s in [-1.0, 1.0] { p.line(&format!("M{0} 0L{0} -330", s * h), WOOD, 8.0); p.dot(s * h, -332.0, 8.0, SUN) }
    p.line(&format!("M-{h} -326Q0 -236 {h} -326"), STEEL, 4.0);
    for i in 0..9 { let q = (i as f32 + 0.5) / 9.0; let (x, y) = (-h + wide * q, -326.0 + 180.0 * q * (1.0 - q)); let c = [HOT, SUN, (72, 210, 160), BLUE, VIOLET][i % 5]; if (i as i32 + on) % 3 == 0 { p.fade(oval(x, y + 15.0, 24.0, 24.0), c, 0.28) } p.fill(oval(x, y + 14.0, 9.0, 12.0), c); p.fill(boxy(x - 5.0, y - 1.0, 10.0, 7.0, 2.0), STEEL) }
}
/// What they painted for you: always another one.
pub fn picture(px: &mut Pixmap, t: Transform, seed: u32, a: Rgb, b: Rgb) {
    let mut p = Pen { px, t };
    let r = |i: u32| { let mut v = seed.wrapping_mul(2654435761).wrapping_add(i.wrapping_mul(0x9E3779B9)); v ^= v >> 15; v = v.wrapping_mul(0x85EBCA6B); v ^= v >> 13; (v >> 8) as f32 / (1u32 << 24) as f32 };
    p.fill(boxy(-150.0, -112.0, 300.0, 232.0, 8.0), (184, 118, 60)); p.fill(boxy(-150.0, -116.0, 300.0, 232.0, 8.0), WOOD);
    let night = r(1) < 0.3;
    p.fill(boxy(-136.0, -102.0, 272.0, 204.0, 2.0), if night { (74, 72, 150) } else { [(190, 230, 255), (255, 226, 200), (214, 244, 226)][(r(2) * 3.0) as usize % 3] });
    if night { p.dot(84.0, -62.0, 22.0, (255, 244, 200)); p.dot(75.0, -68.0, 19.0, (74, 72, 150)); for i in 0..9 { p.star(-120.0 + 240.0 * r(20 + i), -92.0 + 90.0 * r(40 + i), 5.0, SUN) } } else { let x = if r(3) < 0.5 { -96.0 } else { 96.0 }; for i in 0..8 { let k = (i as f32 * 45.0).to_radians(); p.line(&format!("M{} {}L{} {}", x + 28.0 * k.cos(), -64.0 + 28.0 * k.sin(), x + 38.0 * k.cos(), -64.0 + 38.0 * k.sin()), SUN, 6.0) } p.dot(x, -64.0, 21.0, SUN) }
    p.fill(path("M-136 52Q-60 18 0 46Q70 76 136 40L136 102L-136 102Z"), (116, 206, 112));
    match (r(4) * 4.0) as i32 {
        0 => { p.fill(boxy(-122.0, 2.0, 62.0, 54.0, 3.0), (255, 238, 200)); p.fill(path("M-130 4L-91 -34L-52 4Z"), HOT); p.fill(boxy(-98.0, 28.0, 17.0, 28.0, 3.0), VIOLET) }
        1 => { for (x, c) in [(-112.0, HOT), (-90.0, SUN), (-68.0, VIOLET)] { p.line(&format!("M{x} 72L{x} 46"), (52, 150, 84), 5.0); for i in 0..5 { let k = (i as f32 * 72.0).to_radians(); p.dot(x + 9.0 * k.cos(), 40.0 + 9.0 * k.sin(), 7.0, c) } p.dot(x, 40.0, 5.5, WHITE) } }
        2 => { p.line("M-92 62L-92 14", (160, 104, 60), 13.0); for (x, y) in [(-112.0, 4.0), (-72.0, 4.0), (-92.0, -16.0)] { p.dot(x, y, 24.0, (82, 190, 96)) } for (x, y) in [(-104.0, -4.0), (-80.0, 8.0), (-88.0, -24.0)] { p.dot(x, y, 5.0, HOT) } }
        _ => { for (i, c) in [HOT, ORANGE, SUN, (82, 200, 120), BLUE, VIOLET].into_iter().enumerate() { let q = 92.0 - i as f32 * 9.0; p.line(&format!("M{} 44C{} {} {} {} {} 44", -q - 20.0, -q - 20.0, 44.0 - q * 1.3, q - 20.0, 44.0 - q * 1.3, q - 20.0), c, 9.0) } }
    }
    // The two of them, as they see themselves, and you between them.
    for (x, c, bow) in [(18.0, a, true), (104.0, b, false)] {
        for s in [-1.0, 1.0] { p.line(&format!("M{} 74L{0} 86", x + s * 8.0), INK, 5.0) }
        p.fill(boxy(x - 20.0, 24.0, 40.0, 52.0, 19.0), c);
        for s in [-1.0, 1.0] { p.dot(x + s * 7.0, 42.0, 5.5, WHITE); p.dot(x + s * 7.0, 42.0, 2.8, INK) } p.line(&format!("M{} 54Q{x} 62 {} 54", x - 7.0, x + 7.0), INK, 3.2);
        if bow { p.at(x + 10.0, 24.0, 16.0, 0.4).fill(path(BOW), HOT) }
    }
    p.dot(61.0, 40.0, 10.0, (255, 214, 176)); p.line("M61 50L61 70M61 70L54 84M61 70L68 84M61 56L40 58M61 56L82 58", INK, 4.0); for s in [-1.0, 1.0] { p.dot(61.0 + s * 3.6, 39.0, 1.6, INK) }
    for i in 0..4 { p.heart(28.0 + 70.0 * r(60 + i), 4.0 - 34.0 * r(70 + i), 0.24 + 0.2 * r(80 + i), 0.0, HOT) }
}
pub fn present(px: &mut Pixmap, t: Transform, open: f32) { let mut p = Pen { px, t }; p.fade(oval(0.0, 2.0, 42.0, 6.0), INK, 0.18); gift(&mut p, open) }
