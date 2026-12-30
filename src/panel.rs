//! The settings: one small window that's drawn like they are. It exists only while it's open, and takes no memory after that.
use crate::act::Mood;
use crate::days;
use crate::desk::{hidden_test, work_area, UP};
use crate::ear;
use crate::feel;
use crate::guide::{self, Card, Go, Pic, GROUPS};
use crate::home;
use crate::keep::Keep;
use crate::life::{self, App, Feels};
use crate::notes;
use crate::puppet::{self, *};
use crate::show::{applied, choose, set_starts, starts, with, Paper};
use crate::sky;
use std::cell::RefCell;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Instant;
use tiny_skia::*;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("ChuckAndHollySettings");
const W: f32 = 960.0;
const H: f32 = 700.0;
const LEFT: f32 = 236.0;
const X: f32 = 264.0;
const WIDE: f32 = W - X - 36.0;
/// Where the page begins, under its name.
const TOP: f32 = 68.0;
const PAGES: [&str; 12] = ["All features", "How they look", "What they do", "Reactions", "Games", "Look after them", "At home", "Sound and ears", "Helpers", "Notes and habits", "You and them", "Diary"];
const WHITE_: Rgb = (255, 255, 255);
const HOT: Rgb = (255, 63, 122);
/// The colours of this window, by day and by night.
#[derive(Clone, Copy)]
struct Shades { back: Rgb, side: Rgb, card: Rgb, over: Rgb, line: Rgb, ink: Rgb, soft: Rgb, violet: Rgb, off: Rgb, sky: Rgb, press: Rgb, tile: Rgb }
const DAY: Shades = Shades { back: (252, 250, 255), side: (236, 226, 255), card: WHITE_, over: (246, 240, 255), line: (226, 216, 244), ink: INK, soft: (104, 92, 134), violet: (124, 77, 240), off: (208, 200, 224), sky: (202, 232, 255), press: (222, 208, 252), tile: (232, 243, 255) };
const NIGHT: Shades = Shades { back: (27, 23, 40), side: (38, 32, 57), card: (48, 41, 70), over: (60, 52, 88), line: (74, 64, 104), ink: (246, 242, 255), soft: (186, 176, 212), violet: (146, 104, 255), off: (92, 82, 122), sky: (72, 86, 150), press: (76, 66, 110), tile: (48, 41, 70) };
/// Does Windows show its apps in the dark?
fn windows_dark() -> bool { let (mut v, mut n) = (1u32, 4u32); unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), w!("AppsUseLightTheme"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as _), Some(&mut n)).is_ok() && v == 0 } }
fn is_dark(theme: i32) -> bool { match theme { 0 => false, 1 => true, _ => windows_dark() } }

type Num = fn(&mut Keep) -> &mut i32;
#[derive(Clone, Copy)]
enum Do { Page(usize), Who(bool), Set(Num, i32), Flip(Num, Mood), Slide(Num, i32, i32), Wear(u32), Start, Focus, Breathe, Ask, AddRemind, DropRemind(usize), AddTask, Tick(usize), DropTask(usize), AddWord, DropWord(usize), Home,
    /// Both of them as these animals, or a cat and a dog.
    Pair(usize), Mix, Bit(Num, i32, Mood), React(usize), AllReact(bool), Show(Go), Scroll(f32), Bar, Feed(u8), Teach(usize), Menu(i32), Forget, Locked, Mic(usize), AddStick, DoneStick(usize), DropStick(usize), AddHabit, DropHabit(usize), Habit(usize) }
/// `page` is on the page, which moves under its name. The others stay where they are.
struct Hit { x: f32, y: f32, w: f32, h: f32, what: Do, page: bool }
struct Text { t: String, x: f32, y: f32, w: f32, h: f32, size: f32, bold: bool, c: Rgb, how: DRAW_TEXT_FORMAT, page: bool }
/// A field to write in: which, and where.
#[derive(Clone, Copy)]
struct Field { id: u16, x: f32, y: f32, w: f32 }
/// A small moving scene, where it is on the window now.
struct Scene { pic: Pic, x: f32, y: f32, w: f32, h: f32 }
struct Panel { win: HWND, k: f32, px: Pixmap, paper: Paper, page: usize, girl: bool, hits: Vec<Hit>, texts: Vec<Text>, spec: Vec<Field>, fields: Vec<(u16, HWND)>, fonts: Vec<(i32, bool, HFONT)>, hover: Option<usize>, drag: Option<usize>, born: Instant, demo: (Mood, f32), live: String, said: String, drawn: f32,
    c: Shades, dark: Option<bool>, brush: HBRUSH, on_page: bool, scroll: f32, tall: f32, scenes: Vec<Scene>, turn: usize, tiles: Vec<(Look, u8, u32, Pixmap)>, sure: bool, grab: f32, sizes: Vec<(String, i32, f32)> }
impl Drop for Panel { fn drop(&mut self) { unsafe { for f in &self.fonts { let _ = DeleteObject(f.2.into()); } let _ = DeleteObject(self.brush.into()); } } }
thread_local!(static PANEL: RefCell<Option<Panel>> = const { RefCell::new(None) });
fn mine<R>(f: impl FnOnce(&mut Panel) -> R) -> Option<R> { PANEL.with(|p| p.try_borrow_mut().ok().and_then(|mut p| p.as_mut().map(f))) }

fn paint(c: Rgb, a: f32) -> Paint<'static> { let mut p = Paint::default(); p.set_color_rgba8(c.0, c.1, c.2, (a * 255.0) as u8); p.anti_alias = true; p }
impl Panel {
    /// How far the page is moved, for what's on it.
    fn up(&self) -> f32 { if self.on_page { self.scroll } else { 0.0 } }
    fn tr(&self) -> Transform { Transform::from_translate(0.0, -self.up()).post_scale(self.k, self.k) }
    /// Can any of it be seen?
    fn seen(&self, y: f32, h: f32) -> bool { !self.on_page || y + h > self.scroll + TOP && y < self.scroll + H }
    fn shape(&mut self, p: Option<Path>, c: Rgb, a: f32) { if let Some(p) = p { let b = p.bounds(); if self.seen(b.top(), b.height()) { self.px.fill_path(&p, &paint(c, a), FillRule::Winding, self.tr(), None) } } }
    fn stroke(&mut self, p: Option<Path>, c: Rgb, t: f32) { if let Some(p) = p { let b = p.bounds(); if self.seen(b.top(), b.height()) { self.px.stroke_path(&p, &paint(c, 1.0), &Stroke { width: t, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, self.tr(), None) } } }
    fn boxy(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Rgb) { self.shape(puppet::boxy(x, y, w, h, r), c, 1.0) }
    fn ring(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Rgb, t: f32) { self.stroke(puppet::boxy(x, y, w, h, r), c, t) }
    fn dot(&mut self, x: f32, y: f32, r: f32, c: Rgb) { self.shape(PathBuilder::from_circle(x, y, r), c, 1.0) }
    /// Never an empty one: that has no address, and Windows would look there.
    #[allow(clippy::too_many_arguments)]
    fn text(&mut self, t: &str, x: f32, y: f32, w: f32, h: f32, size: f32, bold: bool, c: Rgb, how: DRAW_TEXT_FORMAT) { if !t.is_empty() && self.seen(y, h) { let y = y - self.up(); self.texts.push(Text { t: t.into(), x, y, w, h, size, bold, c, how, page: self.on_page }) } }
    fn label(&mut self, t: &str, x: f32, y: f32) { let c = self.c.ink; self.text(t, x, y, WIDE, 20.0, 13.5, true, c, DT_SINGLELINE | DT_VCENTER) }
    fn title(&mut self, t: &str, y: f32) { let c = self.c.ink; self.text(t, X, y, WIDE, 24.0, 16.5, true, c, DT_SINGLELINE | DT_VCENTER) }
    fn small(&mut self, t: &str, x: f32, y: f32, w: f32, h: f32) { let c = self.c.soft; self.text(t, x, y, w, h, 12.0, false, c, DT_WORDBREAK) }
    fn head(&mut self, words: &Words, t: &str, x: f32, y: f32, size: f32, c: Rgb) { let k = self.k; words.write(&mut self.px, t, size * k, x * k, y * k, c, 1.0) }
    /// What's there: on the page only where the page can be seen.
    fn find(&self, x: f32, y: f32) -> Option<usize> { self.hits.iter().position(|h| x >= h.x && x < h.x + h.w && y >= h.y && y < h.y + h.h && (!h.page || y >= TOP && x > LEFT)) }
    fn over(&self) -> bool { self.hover == Some(self.hits.len()) }
    fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, what: Do) { let y = y - self.up(); self.hits.push(Hit { x, y, w, h, what, page: self.on_page }) }
    /// Little pills to choose from. Gives back how far down it got.
    fn chips(&mut self, x: f32, mut y: f32, wide: f32, all: &[(String, bool, Do)]) -> f32 {
        let c = self.c;
        let mut at = x;
        for (t, on, what) in all {
            let w = self.measure(t, 13.0) + 28.0;
            if at + w > x + wide { at = x; y += 38.0 }
            let over = self.over();
            self.boxy(at, y, w, 31.0, 15.5, if *on { c.violet } else if over { c.over } else { c.card });
            if !*on { self.ring(at + 0.5, y + 0.5, w - 1.0, 30.0, 15.0, c.line, 1.2) }
            self.text(t, at, y, w, 30.0, 13.0, *on, if *on { WHITE_ } else { c.ink }, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            self.hit(at, y, w, 31.0, *what);
            at += w + 8.0;
        }
        y + 31.0
    }
    fn button(&mut self, t: &str, x: f32, y: f32, w: f32, main: bool, what: Do) { self.small_button(t, x, y, w, 34.0, main, what) }
    #[allow(clippy::too_many_arguments)]
    fn small_button(&mut self, t: &str, x: f32, y: f32, w: f32, h: f32, main: bool, what: Do) {
        let (over, c) = (self.over(), self.c);
        self.boxy(x, y, w, h, h / 2.0, match (main, over) { (true, false) => HOT, (true, true) => (232, 38, 98), (false, false) => c.side, _ => c.press });
        self.text(t, x, y, w, h - 1.0, if h < 30.0 { 12.0 } else { 13.0 }, true, if main { WHITE_ } else { c.ink }, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
        self.hit(x, y, w, h, what);
    }
    fn toggle(&mut self, x: f32, y: f32, w: f32, t: &str, sub: &str, on: bool, what: Do) {
        let (over, c) = (self.over(), self.c);
        let h = 50.0;
        self.boxy(x, y, w, h, 14.0, if over { c.over } else { c.card });
        self.ring(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 14.0, c.line, 1.0);
        self.boxy(x + w - 54.0, y + 13.0, 42.0, 24.0, 12.0, if on { HOT } else { c.off });
        self.dot(x + w - if on { 24.0 } else { 42.0 }, y + 25.0, 9.0, WHITE_);
        if sub.is_empty() { self.text(t, x + 14.0, y, w - 74.0, h, 13.5, true, c.ink, DT_SINGLELINE | DT_VCENTER) }
        else { self.text(t, x + 14.0, y + 6.0, w - 74.0, 20.0, 13.5, true, c.ink, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS); self.text(sub, x + 14.0, y + 25.0, w - 74.0, 18.0, 11.5, false, c.soft, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS) }
        self.hit(x, y, w, h, what);
    }
    #[allow(clippy::too_many_arguments)]
    fn slider(&mut self, x: f32, y: f32, w: f32, now: i32, a: i32, z: i32, what: Do) {
        let c = self.c.side;
        let q = (now - a) as f32 / (z - a) as f32;
        self.boxy(x, y + 9.0, w, 8.0, 4.0, c);
        self.boxy(x, y + 9.0, (w * q).max(8.0), 8.0, 4.0, HOT);
        self.dot(x + w * q, y + 13.0, 12.0, HOT);
        self.dot(x + w * q, y + 13.0, 7.0, WHITE_);
        self.hit(x, y, w, 26.0, what);
    }
    /// A slider that shows what you get at each place.
    #[allow(clippy::too_many_arguments)]
    fn mixer(&mut self, x: f32, y: f32, w: f32, now: i32, most: i32, at: &dyn Fn(i32) -> usize, what: Do) {
        const N: i32 = 40;
        let one = w / N as f32;
        self.dot(x + 6.0, y + 13.0, 6.0, puppet::skin(at(0))); self.dot(x + w - 6.0, y + 13.0, 6.0, puppet::skin(at(most)));
        for i in 0..N { let c = puppet::skin(at(most * i / (N - 1))); let l = (x + i as f32 * one).max(x + 6.0); let r = (x + (i + 1) as f32 * one + 0.6).min(x + w - 6.0); self.boxy(l, y + 7.0, r - l, 12.0, 0.01, c) }
        let q = now as f32 / most as f32;
        self.dot(x + w * q, y + 13.0, 12.5, WHITE_); self.dot(x + w * q, y + 13.0, 9.5, puppet::skin(at(now)));
        self.ring(x + w * q - 12.5, y + 0.5, 25.0, 25.0, 12.5, self.c.off, 1.0);
        self.hit(x, y, w, 26.0, what);
    }
    fn field(&mut self, id: u16, x: f32, y: f32, w: f32) { let c = self.c; self.boxy(x, y, w, 34.0, 10.0, c.card); self.ring(x + 0.5, y + 0.5, w - 1.0, 33.0, 10.0, c.line, 1.4); let y = y - self.up(); self.spec.push(Field { id, x, y, w }) }
    fn font(&mut self, size: f32, bold: bool) -> HFONT {
        let px = (size * self.k * 1.12).round() as i32;
        if let Some(f) = self.fonts.iter().find(|f| f.0 == px && f.1 == bold) { return f.2 }
        let f = unsafe { CreateFontW(-px, 0, 0, 0, if bold { 600 } else { 400 }, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Segoe UI")) };
        self.fonts.push((px, bold, f));
        f
    }
    fn measure(&mut self, t: &str, size: f32) -> f32 {
        if let Some(m) = self.sizes.iter().find(|m| m.0 == t && m.1 == (size * 10.0) as i32) { return m.2 }
        let w = self.asked(t, size);
        self.sizes.push((t.into(), (size * 10.0) as i32, w));
        w
    }
    fn asked(&mut self, t: &str, size: f32) -> f32 {
        let f = self.font(size, true);
        let v: Vec<u16> = t.encode_utf16().collect();
        let mut s = SIZE::default();
        unsafe { let old = SelectObject(self.paper.dc, f.into()); let _ = GetTextExtentPoint32W(self.paper.dc, &v, &mut s); SelectObject(self.paper.dc, old); }
        s.cx as f32 / self.k
    }

    fn all(&mut self, a: &App) {
        let k = a.keep.clone();
        self.c = if is_dark(k.theme) { NIGHT } else { DAY };
        let c = self.c;
        self.hits.clear(); self.texts.clear(); self.spec.clear(); self.scenes.clear();
        self.live = live_text(self.page, a);
        self.px.fill(Color::from_rgba8(c.back.0, c.back.1, c.back.2, 255));
        // What stays where it is comes first, so that it's found first.
        self.on_page = false;
        for i in 0..PAGES.len() { self.hit(14.0, 230.0 + i as f32 * 31.0, LEFT - 28.0, 29.0, Do::Page(i)) }
        for i in 0..3 { self.hit(24.0 + i as f32 * 64.0, 612.0, 60.0, 28.0, Do::Set(|k| &mut k.theme, i)) }
        let tall = self.tall;
        if tall > H { let (y, h) = self.bar(); self.hits.push(Hit { x: W - 20.0, y, w: 20.0, h, what: Do::Bar, page: false }) }
        self.on_page = true;
        let low = match self.page { 0 => self.features(), 1 => self.looks(&k, a), 2 => self.does(&k), 3 => self.reacts(&k), 4 => self.games(&k, a), 5 => self.care(&k, a), 6 => self.at_home(&k, a), 7 => self.sounds(&k), 8 => self.helps(&k, a), 9 => self.tasks(&k, a), 10 => self.friends(&k, a), _ => self.diary(&k) };
        self.scenes_now(a, None);
        self.on_page = false;
        self.tall = low + 26.0;
        // The page goes under its own name.
        self.boxy(LEFT, 0.0, W, TOP, 0.01, c.back);
        if self.scroll > 1.0 { self.boxy(LEFT, TOP - 1.0, W, 1.0, 0.01, c.line) }
        self.shape(Rect::from_xywh(0.0, 0.0, LEFT, H).map(PathBuilder::from_rect), c.side, 1.0);
        for (i, t) in PAGES.iter().enumerate() {
            let y = 230.0 + i as f32 * 31.0;
            let on = i == self.page;
            if on { self.boxy(14.0, y, LEFT - 28.0, 29.0, 10.0, c.card); self.boxy(21.0, y + 7.0, 4.5, 15.0, 2.2, HOT) } else if self.hover == Some(i) { self.boxy(14.0, y, LEFT - 28.0, 29.0, 10.0, c.over) }
            self.text(t, 38.0, y, LEFT - 60.0, 28.0, 13.5, on, c.ink, DT_SINGLELINE | DT_VCENTER);
        }
        // Light, dark, or like Windows.
        self.boxy(22.0, 610.0, LEFT - 44.0, 32.0, 16.0, c.press);
        for (i, t) in ["Light", "Dark", "Auto"].iter().enumerate() { let x = 24.0 + i as f32 * 64.0; let on = k.theme == i as i32; if on { self.boxy(x, 612.0, 60.0, 28.0, 14.0, c.card) } else if self.hover == Some(PAGES.len() + i) { self.boxy(x, 612.0, 60.0, 28.0, 14.0, c.over) } self.text(t, x, 612.0, 60.0, 27.0, 12.0, on, c.ink, DT_CENTER | DT_SINGLELINE | DT_VCENTER) }
        self.button(if a.bed { "Wake them up" } else { "Send them home" }, 24.0, H - 48.0, LEFT - 48.0, false, Do::Home);
        self.ring(24.5, H - 47.5, LEFT - 49.0, 33.0, 16.5, c.violet, 1.4);
        self.head(&a.words, PAGES[self.page], X, 48.0, 28.0, c.ink);
        if self.tall > H { let (y, h) = self.bar(); self.boxy(W - 13.0, y, 7.0, h, 3.5, if self.grab > 0.0 { c.violet } else { c.off }) }
        self.preview(a);
    }
    /// The bar beside a long page: from where, and how long.
    fn bar(&self) -> (f32, f32) { let room = H - TOP - 12.0; let h = (room * (H - TOP) / (self.tall - TOP)).max(40.0); (TOP + 4.0 + (room - h) * self.scroll / (self.tall - H).max(1.0), h) }
    fn move_to(&mut self, y: f32) { self.scroll = y.clamp(0.0, (self.tall - H).max(0.0)).round() }
    /// One of them in a small tile. They're drawn once, and then only copied.
    fn tile_of(&mut self, a: &App, look: Look, x: f32, y: f32, s: f32, m: Mood) {
        if !self.seen(y - 340.0 * s, 380.0 * s) { return }
        let (z, id) = ((s * self.k * 1000.0) as u32, m as u8);
        if !self.tiles.iter().any(|t| t.0 == look && t.1 == id && t.2 == z) {
            let q = s * self.k;
            let Some(mut px) = Pixmap::new((ROOM.2 * q).ceil() as u32, (ROOM.3 * q).ceil() as u32) else { return };
            let mut o = guide::moment(m, 0.9, look.girl, look.body, 1.0);
            o.blink = 0.0;
            puppet::draw(&mut px, 0.0, &look, &o, &[], None, None, 9, &a.words, q);
            if self.tiles.len() > 160 { self.tiles.clear() }
            self.tiles.push((look, id, z, px));
        }
        let up = self.up();
        if let Some(t) = self.tiles.iter().find(|t| t.0 == look && t.1 == id && t.2 == z) { self.px.draw_pixmap(((x + ROOM.0 * s) * self.k).round() as i32, ((y - up + ROOM.1 * s) * self.k).round() as i32, t.3.as_ref(), &Default::default(), Transform::identity(), None) }
    }
    /// A tile to choose: its box and its name. Whatever is in it comes after.
    #[allow(clippy::too_many_arguments)]
    fn tile(&mut self, t: &str, x: f32, y: f32, w: f32, h: f32, on: bool, what: Do) {
        let (over, c) = (self.over(), self.c);
        self.boxy(x, y, w, h, 14.0, if over { c.over } else { c.tile });
        self.ring(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 13.0, if on { HOT } else { c.line }, if on { 2.6 } else { 1.0 });
        self.text(t, x + 3.0, y + h - 22.0, w - 6.0, 18.0, 11.5, on, c.ink, DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        self.hit(x, y, w, h, what);
    }
    /// A card with a moving scene, how to make it happen, and a button to see it.
    #[allow(clippy::too_many_arguments)]
    fn card(&mut self, d: &Card, x: f32, y: f32, w: f32, h: f32) {
        let c = self.c;
        if self.seen(y, h) {
            self.boxy(x, y, w, h, 16.0, c.card);
            self.ring(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 16.0, c.line, 1.0);
            let up = self.up();
            self.scenes.push(Scene { pic: d.pic, x: x + 7.0, y: y - up + 7.0, w: w - 14.0, h: 118.0 });
            self.text(d.name, x + 13.0, y + 130.0, w - 26.0, 20.0, 13.5, true, c.ink, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
            self.text(d.how, x + 13.0, y + 151.0, w - 26.0, 50.0, 11.5, false, c.soft, DT_WORDBREAK | DT_END_ELLIPSIS | DT_EDITCONTROL);
        }
        let (t, main) = match d.go { Go::Menu(100..=199) => ("Play", true), Go::Page(_) => ("Go there", false), _ => ("Show me", true) };
        self.small_button(t, x + 12.0, y + h - 36.0, 84.0, 26.0, main, Do::Show(d.go));
    }
    fn cards(&mut self, all: &[Card], mut y: f32) -> f32 {
        let (w, h) = ((WIDE - 24.0) / 3.0, 244.0);
        for (i, d) in all.iter().enumerate() { if i > 0 && i % 3 == 0 { y += h + 12.0 } self.card(d, X + (i % 3) as f32 * (w + 12.0), y, w, h) }
        y + h
    }
    fn features(&mut self) -> f32 {
        let n: usize = GROUPS.iter().map(|g| g.1.len()).sum();
        self.small(&format!("{n} things, each with how you make it happen. “Show me” plays it on your screen."), X, 72.0, WIDE, 20.0);
        // Where each part begins is known before it's drawn: every row is as high as the others.
        let h = 244.0 + 12.0;
        let (mut at, mut spots) = (222.0, vec![]);
        for g in GROUPS { spots.push(at); at += 34.0 + g.1.len().div_ceil(3) as f32 * h + 14.0 }
        let all: Vec<_> = GROUPS.iter().zip(&spots).map(|(g, y)| (g.0.to_string(), false, Do::Scroll(*y - TOP - 6.0))).collect();
        self.chips(X, 96.0, WIDE, &all);
        for (g, y) in GROUPS.iter().zip(&spots) { self.title(g.0, *y); self.cards(g.1, y + 34.0); }
        at
    }
    fn looks(&mut self, k: &Keep, a: &App) -> f32 {
        let g = self.girl;
        let c = self.c;
        let w = (WIDE - 50.0) / 6.0;
        let spot = |i: usize| (X + (i % 6) as f32 * (w + 10.0), (i / 6) as f32);
        self.title("Both of them at once", 74.0);
        let mut y = 104.0;
        let kinds: Vec<usize> = [0].into_iter().chain(puppet::MONSTERS..BODIES.len()).collect();
        for (i, b) in kinds.iter().enumerate() {
            let (x, r) = spot(i);
            let on = k.h_body as usize == *b && k.c_body as usize == *b;
            self.tile(if *b == 0 { "Monsters" } else { BODIES[*b].name }, x, y + r * 104.0, w, 96.0, on, Do::Pair(*b));
            for girl in [true, false] { self.tile_of(a, guide::natural(*b, girl), x + w / 2.0 + if girl { -21.0 } else { 21.0 }, y + r * 104.0 + 68.0, 0.158, Mood::Idle) }
        }
        let (x, r) = spot(kinds.len());
        self.tile("Mix them", x, y + r * 104.0, w, 96.0, k.h_body != k.c_body, Do::Mix);
        for (girl, b) in [(true, 7), (false, 8)] { self.tile_of(a, guide::natural(b, girl), x + w / 2.0 + if girl { -21.0 } else { 21.0 }, y + r * 104.0 + 68.0, 0.158, Mood::Idle) }
        y += 2.0 * 104.0 + 14.0;
        self.title("One by one", y);
        self.chips(X + 118.0, y - 3.0, 330.0, &[(k.holly.clone(), g, Do::Who(true)), (k.chuck.clone(), !g, Do::Who(false))]);
        self.text("Name", W - 36.0 - 232.0, y, 48.0, 24.0, 13.0, true, c.ink, DT_SINGLELINE | DT_VCENTER);
        self.field(if g { 1 } else { 2 }, W - 36.0 - 180.0, y - 5.0, 180.0);
        y += 42.0;
        let (body, skin, mouth, wear) = if g { (k.h_body, k.h_skin, k.h_mouth, k.h_wear) } else { (k.c_body, k.c_skin, k.c_mouth, k.c_wear) };
        let me = Look { girl: g, body: body as usize, skin: k.colour(g), mouth: mouth as usize, wear: 0, own: k.own(g) };
        for (i, b) in BODIES.iter().enumerate() {
            let (x, r) = spot(i);
            self.tile(b.name, x, y + r * 112.0, w, 104.0, body == i as i32, Do::Set(if g { |k| &mut k.h_body } else { |k| &mut k.c_body }, i as i32));
            self.tile_of(a, Look { body: i, ..me }, x + w / 2.0, y + r * 112.0 + 77.0, 0.19, Mood::Idle);
        }
        y += 3.0 * 112.0 + 10.0;
        self.title("Colour", y);
        for i in 0..puppet::SKINS {
            let (x, u) = (X + 20.0 + (i % 11) as f32 * 58.0, y + 52.0 + (i / 11) as f32 * 46.0);
            if skin == i as i32 { self.dot(x, u, 20.0, HOT); self.dot(x, u, 17.0, c.back) } else if self.over() { self.dot(x, u, 19.0, c.off) }
            self.dot(x, u, 15.0, puppet::skin(i));
            self.hit(x - 20.0, u - 20.0, 40.0, 40.0, Do::Set(if g { |k| &mut k.h_skin } else { |k| &mut k.c_skin }, i as i32));
        }
        y += 124.0;
        // One that you mix yourself: which colour, and how light.
        let (hue, tone) = if g { (k.h_hue, k.h_tone) } else { (k.c_hue, k.c_tone) };
        self.boxy(X, y, WIDE, 86.0, 16.0, c.card); self.ring(X + 0.5, y + 0.5, WIDE - 1.0, 85.0, 16.0, c.line, 1.0);
        let on = skin == puppet::SKINS as i32;
        if on { self.dot(X + 40.0, y + 43.0, 27.0, HOT); self.dot(X + 40.0, y + 43.0, 23.5, c.card) } else if self.over() { self.dot(X + 40.0, y + 43.0, 26.0, c.off) }
        self.dot(X + 40.0, y + 43.0, 21.0, puppet::skin(puppet::mixed(hue, tone)));
        self.hit(X + 12.0, y + 15.0, 56.0, 56.0, Do::Set(if g { |k| &mut k.h_skin } else { |k| &mut k.c_skin }, puppet::SKINS as i32));
        self.text("Your own", X + 80.0, y + 14.0, 90.0, 24.0, 13.5, true, c.ink, DT_SINGLELINE | DT_VCENTER);
        self.text("Colour, and how light", X + 80.0, y + 36.0, 90.0, 40.0, 11.5, false, c.soft, DT_WORDBREAK);
        self.mixer(X + 190.0, y + 12.0, WIDE - 210.0, hue, 359, &|v| puppet::mixed(v, 50), Do::Slide(if g { |k| { k.h_skin = puppet::SKINS as i32; &mut k.h_hue } } else { |k| { k.c_skin = puppet::SKINS as i32; &mut k.c_hue } }, 0, 359));
        self.mixer(X + 190.0, y + 46.0, WIDE - 210.0, tone, 100, &|v| puppet::mixed(hue, v), Do::Slide(if g { |k| { k.h_skin = puppet::SKINS as i32; &mut k.h_tone } } else { |k| { k.c_skin = puppet::SKINS as i32; &mut k.c_tone } }, 0, 100));
        y += 106.0;
        // Every one of these on themselves, so that you see what it is.
        let (ears, marks, ink, cheeks) = if g { (k.h_ears, k.h_marks, k.h_ink, k.h_cheeks) } else { (k.c_ears, k.c_marks, k.c_ink, k.c_cheeks) };
        self.title("Ears", y); y += 32.0;
        for (i, t) in puppet::EARS.iter().enumerate() { let (x, r) = spot(i); self.tile(t, x, y + r * 112.0, w, 104.0, ears == i as i32, Do::Set(if g { |k| &mut k.h_ears } else { |k| &mut k.c_ears }, i as i32)); self.tile_of(a, Look { own: Own { ears: i as u8, ..me.own }, ..me }, x + w / 2.0, y + r * 112.0 + 78.0, 0.182, Mood::Idle) }
        y += 2.0 * 112.0 + 10.0;
        self.title("Pattern", y);
        for i in 0..puppet::INKS.len() {
            let (x, u) = (X + 118.0 + i as f32 * 34.0, y + 12.0);
            if ink == i as i32 { self.dot(x, u, 14.5, HOT); self.dot(x, u, 12.0, c.back) } else if self.over() { self.dot(x, u, 13.5, c.off) }
            self.dot(x, u, 10.0, if i == 0 { deeper(puppet::skin(me.skin)) } else { puppet::INKS[i] });
            if i == 1 { self.ring(x - 10.0, u - 10.0, 20.0, 20.0, 10.0, c.off, 1.0) }
            self.hit(x - 15.0, u - 15.0, 30.0, 30.0, Do::Set(if g { |k| &mut k.h_ink } else { |k| &mut k.c_ink }, i as i32));
        }
        y += 34.0;
        for (i, t) in puppet::MARKS.iter().enumerate() { let (x, r) = spot(i); self.tile(t, x, y + r * 112.0, w, 104.0, marks == i as i32, Do::Set(if g { |k| &mut k.h_marks } else { |k| &mut k.c_marks }, i as i32)); self.tile_of(a, Look { own: Own { marks: i as u8, ..me.own }, ..me }, x + w / 2.0, y + r * 112.0 + 78.0, 0.182, Mood::Idle) }
        y += 2.0 * 112.0 + 10.0;
        self.title("Cheeks", y); y += 32.0;
        for (i, t) in puppet::CHEEKS.iter().enumerate() { let (x, _) = spot(i); self.tile(t, x, y, w, 104.0, cheeks == i as i32, Do::Set(if g { |k| &mut k.h_cheeks } else { |k| &mut k.c_cheeks }, i as i32)); self.tile_of(a, Look { own: Own { cheeks: i as u8, ..me.own }, ..me }, x + w / 2.0, y + 78.0, 0.182, Mood::Idle) }
        y += 122.0;
        self.title("Clothes", y); y += 32.0;
        let level = k.level();
        let all: Vec<(&str, u32, i32)> = puppet::WEAR.iter().map(|w| (w.0, w.1, 0)).chain(puppet::GIFTS).collect();
        for (i, (t, b, need)) in all.iter().enumerate() {
            let (x, r) = spot(i);
            let y = y + r * 112.0;
            let locked = level < *need;
            let n = if locked { format!("{need} hearts") } else { t.to_string() };
            self.tile(&n, x, y, w, 104.0, wear as u32 & b != 0 && !locked, if locked { Do::Locked } else { Do::Wear(*b) });
            self.tile_of(a, Look { wear: *b, ..me }, x + w / 2.0, y + 78.0, 0.182, Mood::Idle);
            // A small lock on what they haven't got yet.
            if locked { self.dot(x + w - 17.0, y + 17.0, 11.0, c.violet); self.boxy(x + w - 22.0, y + 15.5, 10.0, 7.5, 2.0, WHITE_); let p = puppet::boxy(x + w - 20.0, y + 10.5, 6.0, 9.0, 3.0); self.stroke(p, WHITE_, 1.6) }
        }
        y += all.len().div_ceil(6) as f32 * 112.0;
        self.small("New clothes come with friendship: be kind to them, and the hearts fill up.", X, y, WIDE, 18.0);
        y += 34.0;
        self.title("Mouth", y);
        y = self.chips(X, y + 32.0, WIDE, &MOUTHS.iter().enumerate().map(|(i, t)| (t.to_string(), mouth == i as i32, Do::Set(if g { |k| &mut k.h_mouth } else { |k| &mut k.c_mouth }, i as i32))).collect::<Vec<_>>()) + 22.0;
        self.title("Size of both", y);
        self.text("Who’s here", X + 330.0, y, 200.0, 24.0, 16.5, true, c.ink, DT_SINGLELINE | DT_VCENTER);
        self.slider(X + 8.0, y + 34.0, 250.0, k.scale, 26, 90, Do::Slide(|k| &mut k.scale, 26, 90));
        self.chips(X + 330.0, y + 32.0, 320.0, &["Both", k.holly.as_str(), k.chuck.as_str()].iter().enumerate().map(|(i, t)| (t.to_string(), k.who == i as i32, Do::Set(|k| &mut k.who, i as i32))).collect::<Vec<_>>())
    }
    fn reacts(&mut self, k: &Keep) -> f32 {
        self.label("How much they react", X, 78.0);
        self.slider(X + 184.0, 75.0, WIDE - 330.0, k.react, 0, 100, Do::Slide(|k| &mut k.react, 0, 100));
        let c = self.c;
        self.text(match k.react { 0 => "Not at all", 1..=30 => "Seldom", 31..=60 => "Sometimes", 61..=88 => "Often", _ => "To everything!" }, X + WIDE - 140.0, 78.0, 140.0, 20.0, 13.0, true, c.violet, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
        self.small("They notice that you press Ctrl + C, not what you copy. They never read what you write, and nothing of it is kept.", X, 112.0, WIDE - 210.0, 34.0);
        self.small_button("All on", X + WIDE - 188.0, 112.0, 90.0, 28.0, false, Do::AllReact(true));
        self.small_button("All off", X + WIDE - 90.0, 112.0, 90.0, 28.0, false, Do::AllReact(false));
        let w = (WIDE - 12.0) / 2.0;
        let mut y = 158.0;
        for (i, (t, sub)) in feel::KINDS.iter().enumerate() { self.toggle(X + (i % 2) as f32 * (w + 12.0), y, w, t, sub, k.off & 1 << i == 0, Do::React(i)); if i % 2 == 1 || i + 1 == feel::KINDS.len() { y += 57.0 } }
        y
    }
    fn games(&mut self, k: &Keep, a: &App) -> f32 {
        let playing = a.play.is_some();
        self.small("Or right-click one of them, and Play. A click on the cross of the sign ends a game.", X, 74.0, WIDE - 130.0, 20.0);
        if playing { self.small_button("Stop playing", X + WIDE - 120.0, 70.0, 120.0, 28.0, true, Do::Menu(45)) }
        let mut y = self.cards(&guide::GAMES, 104.0) + 16.0;
        self.toggle(X, y, (WIDE - 12.0) / 2.0, "The hoop always moves", "Harder, from the first throw", k.hoop_moves == 1, Do::Flip(|k| &mut k.hoop_moves, Mood::Shoot));
        y += 72.0;
        self.title("Your best", y); y += 34.0;
        let w = (WIDE - 60.0) / 6.0;
        let c = self.c;
        for (i, (t, n)) in [("In one minute", k.best_hoop), ("Balloon", k.best_balloon), ("Snacks", k.best_snack), ("Whacked", k.best_holes), ("Fished out", k.fish), ("Duels won", k.duels)].into_iter().enumerate() {
            let x = X + i as f32 * (w + 12.0);
            self.boxy(x, y, w, 68.0, 14.0, c.card); self.ring(x + 0.5, y + 0.5, w - 1.0, 67.0, 14.0, c.line, 1.0);
            self.text(&if n > 0 { n.to_string() } else { "–".into() }, x, y + 8.0, w, 30.0, 21.0, true, if n > 0 { HOT } else { c.soft }, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            self.text(t, x, y + 40.0, w, 18.0, 11.5, false, c.soft, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
        }
        y + 68.0
    }
    /// Draws into the page with the pen that they're drawn with: `x` and `y` are where its middle comes.
    fn draw_in(&mut self, x: f32, y: f32, z: f32, h: f32, f: impl FnOnce(&mut Pixmap, Transform)) { if self.seen(y - h, h * 2.0) { let t = Transform::from_scale(z, z).post_translate(x, y - self.up()).post_scale(self.k, self.k); f(&mut self.px, t) } }
    fn care(&mut self, k: &Keep, a: &App) -> f32 {
        let c = self.c;
        self.title("Feed them", 74.0);
        let w = (WIDE - 50.0) / 6.0;
        let best = [favourite(a.look(true).body, true), favourite(a.look(false).body, false)];
        for (i, t) in FOODS.iter().enumerate() {
            let (x, y) = (X + (i % 6) as f32 * (w + 10.0), 106.0 + (i / 6) as f32 * 98.0);
            self.tile(t, x, y, w, 90.0, false, Do::Feed(i as u8));
            self.draw_in(x + w / 2.0, y + 36.0, 0.78, 40.0, |px, t| puppet::food(&mut Pen { px, t }, i as u8));
            for (n, b) in best.iter().enumerate() { if *b == i as u8 && k.level() > 0 { let to = skin(k.colour(n == 0)); self.draw_in(x + w - 16.0 - n as f32 * 18.0, y + 16.0, 0.32, 10.0, |px, t| Pen { px, t }.heart(0.0, 0.0, 1.0, 0.0, to)) } }
        }
        let mut y = 106.0 + 196.0;
        self.small(if k.level() > 0 { "A heart marks what each of them likes best." } else { "Everybody has a favourite. Once they like you, a heart here tells you which." }, X, y, WIDE, 18.0);
        y += 32.0;
        self.title("Teach them a trick", y); y += 32.0;
        let w = (WIDE - 40.0) / 5.0;
        for (i, (t, (m, _))) in life::TRICKS.iter().enumerate() {
            let (x, n) = (X + i as f32 * (w + 10.0), k.tricks >> (i * 2) & 3);
            let up = self.up();
            self.tile(t, x, y, w, 154.0, n == 3, Do::Teach(i));
            if self.seen(y, 154.0) { self.scenes.push(Scene { pic: Pic::One(*m), x: x + 7.0, y: y - up + 7.0, w: w - 14.0, h: 106.0 }) }
            for q in 0..3 { self.dot(x + w / 2.0 + (q as f32 - 1.0) * 14.0, y + 123.0, 4.5, if q < n { HOT } else { c.off }) }
        }
        y += 160.0;
        self.small("The third time it works, and then they do it by themselves too.", X, y, WIDE, 18.0);
        y += 34.0;
        self.title("Do something nice", y); y += 34.0;
        let w = (WIDE - 36.0) / 4.0;
        for (i, (t, n)) in [("Give them a bath", 40), ("Paint me a picture", 41), ("Take a photo", 42), ("Make a clip", 43)].into_iter().enumerate() { self.button(t, X + i as f32 * (w + 12.0), y, w, i == 0, Do::Menu(n)) }
        y += 42.0;
        self.small("Pictures and clips are kept in your Pictures folder, under “Chuck and Holly”.", X, y, WIDE, 18.0);
        y += 32.0;
        let w = (WIDE - 12.0) / 2.0;
        self.toggle(X, y, w, "Presents", "One stands there now and then", k.gifts == 1, Do::Flip(|k| &mut k.gifts, Mood::Amazed));
        self.toggle(X + w + 12.0, y, w, "Pictures by themselves", "Now and then one of them paints", k.paints == 1, Do::Flip(|k| &mut k.paints, Mood::Paint));
        y + 50.0
    }
    fn at_home(&mut self, k: &Keep, a: &App) -> f32 {
        let c = self.c;
        self.title("Their things", 74.0);
        let w = (WIDE - 24.0) / 3.0;
        for (i, t) in ["Sofa", "Plant", "Fairy lights"].iter().enumerate() {
            let x = X + i as f32 * (w + 12.0);
            self.tile(t, x, 106.0, w, 118.0, k.decor & 1 << i != 0, Do::Bit(|k| &mut k.decor, 1 << i, Mood::Hop));
            self.draw_in(x + w / 2.0, 190.0, [0.34, 0.36, 0.215][i], 90.0, |px, t| match i { 0 => crate::toys::sofa(px, t), 1 => crate::toys::plant(px, t), _ => crate::toys::lights(px, t, 620.0, 0) });
        }
        self.small("Take the sofa or the plant with your mouse, and put it where you like. They sit down when nothing’s going on.", X, 232.0, WIDE, 18.0);
        let mut y = 264.0;
        self.title("A baby", y); y += 32.0;
        let w = (WIDE - 80.0) / 9.0;
        for i in 0..=BODIES.len() {
            let (x, y) = (X + (i % 9) as f32 * (w + 10.0), y + (i / 9) as f32 * 90.0);
            self.tile(match i { 0 => "None", 1..=7 => "Monster", 16 => "Dino", _ => BODIES[i - 1].name }, x, y, w, 82.0, k.pet == i as i32, Do::Set(|k| &mut k.pet, i as i32));
            if i > 0 { self.tile_of(a, Look { mouth: 1, ..guide::natural(i - 1, i % 2 == 0) }, x + w / 2.0, y + 58.0, 0.125, Mood::Idle) } else { let p = puppet::boxy(x + w / 2.0 - 11.0, y + 20.0, 22.0, 22.0, 11.0); self.stroke(p, c.off, 2.4); let mut b = PathBuilder::new(); b.move_to(x + w / 2.0 - 7.0, y + 38.0); b.line_to(x + w / 2.0 + 7.0, y + 24.0); self.stroke(b.finish(), c.off, 2.4) }
        }
        y += 190.0;
        self.title("The weather outside", y); y += 32.0;
        self.label("Your town", X, y + 7.0); self.field(11, X + 84.0, y, 250.0);
        let t = self.live.clone();
        self.text(&t, X + 346.0, y, WIDE - 346.0, 34.0, 13.0, true, c.violet, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        y += 42.0;
        self.small("When it rains where you live they have an umbrella, in the snow a scarf, and in the sun sunglasses. For that the name of your town goes to Open-Meteo.com, whose free weather data this is, every 45 minutes. Leave it empty, and nothing is sent.", X, y, WIDE, 52.0);
        y += 60.0;
        self.title("Quiet", y); y += 32.0;
        self.toggle(X, y, (WIDE - 12.0) / 2.0, "Cosy day", "A blanket and hot chocolate", k.cosy == 1, Do::Flip(|k| &mut k.cosy, Mood::Cosy));
        self.button(if a.rest.is_some() { "Come back now" } else { "Leave me alone for an hour" }, X + (WIDE + 12.0) / 2.0, y + 8.0, (WIDE - 12.0) / 2.0, false, Do::Menu(44));
        y + 54.0
    }
    fn diary(&mut self, k: &Keep) -> f32 {
        let c = self.c;
        self.toggle(X, 74.0, (WIDE - 12.0) / 2.0, "Keep a diary", "Only on this PC, 300 lines at most", k.diary == 1, Do::Flip(|k| &mut k.diary, Mood::Proud));
        let all = home::pages();
        if !all.is_empty() { let t = if self.sure { "Really empty it?" } else { "Empty it" }; let on = self.sure; self.button(t, X + WIDE - 150.0, 82.0, 150.0, on, Do::Forget) }
        let mut y = 146.0;
        if all.is_empty() { self.small("Nothing yet. They write down what you do together: games, presents, tricks and films.", X, y, WIDE, 20.0); return y + 20.0 }
        let mut last = String::new();
        for (day, time, what) in all.iter().take(120) {
            if *day != last { if !last.is_empty() { y += 14.0 } let v: Vec<i32> = day.split('-').filter_map(|v| v.parse().ok()).collect(); let t = if let [q, m, d] = v[..] { let n = days::now(); if (q, m, d) == (n.y, n.m, n.d) { "Today".into() } else { format!("{d} {} {q}", MONTHS[(m - 1).clamp(0, 11) as usize]) } } else { day.clone() }; self.title(&t, y); y += 30.0; last = day.clone() }
            self.dot(X + 8.0, y + 12.0, 3.5, HOT);
            self.text(time, X + 22.0, y, 50.0, 24.0, 12.0, false, c.soft, DT_SINGLELINE | DT_VCENTER);
            self.text(what, X + 74.0, y, WIDE - 74.0, 24.0, 13.5, false, c.ink, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
            y += 26.0;
        }
        y
    }
    fn grid(&mut self, mut y: f32, all: &[(&str, &str, i32, Num, Mood)]) -> f32 {
        let w = (WIDE - 12.0) / 2.0;
        for (i, (t, sub, on, f, m)) in all.iter().enumerate() { self.toggle(X + (i % 2) as f32 * (w + 12.0), y, w, t, sub, *on == 1, Do::Flip(*f, *m)); if i % 2 == 1 || i + 1 == all.len() { y += 57.0 } }
        y
    }
    fn does(&mut self, k: &Keep) -> f32 {
        self.label("How lively", X, 78.0);
        self.chips(X + 100.0, 72.0, WIDE, &["Calm", "Normal", "Cheeky, and up all night"].iter().enumerate().map(|(i, t)| (t.to_string(), k.lively == i as i32, Do::Set(|k| &mut k.lively, i as i32))).collect::<Vec<_>>());
        let y = self.grid(118.0, &[
            ("Play with each other", "Hugs, tag, cookies, small quarrels", k.play, |k| &mut k.play, Mood::Hug),
            ("Climb onto windows", "Now and then, by themselves", k.climb, |k| &mut k.climb, Mood::Hop),
            ("Peek from the edges", "Now and then, by themselves", k.peeks, |k| &mut k.peeks, Mood::Giggle),
            ("Visit your other screen", "They walk over, and come back", k.visit, |k| &mut k.visit, Mood::Wave),
            ("Sulk when they fall", "Stroke them until they forgive you", k.grumpy, |k| &mut k.grumpy, Mood::Angry),
            ("Run after your mouse", "Only for a few steps", k.chase, |k| &mut k.chase, Mood::Run),
            ("Walk around", "", k.walk, |k| &mut k.walk, Mood::Walk),
            ("Pose for screenshots", "", k.pose, |k| &mut k.pose, Mood::Photo),
            ("Dance to music", "", k.dance, |k| &mut k.dance, Mood::Dance),
            ("Sing along", "With a microphone, sometimes", k.sing, |k| &mut k.sing, Mood::Sing),
            ("Hush while you type", "", k.hush, |k| &mut k.hush, Mood::Quiet),
            ("Headsets in calls", "First a sign, and then not a sound", k.call, |k| &mut k.call, Mood::Call),
            ("Cheer for downloads", "", k.files, |k| &mut k.files, Mood::Cheer),
            ("Watch films with you", "In browsers and players, not in games", k.film, |k| &mut k.film, Mood::Film),
            ("Dress up on special days", "Birthday, Christmas and more", k.fest, |k| &mut k.fest, Mood::Cake),
            ("Save power", "Moves a little less smoothly", k.saver, |k| &mut k.saver, Mood::Sleep),
        ]);
        self.toggle(X, y, (WIDE - 12.0) / 2.0, "Start with Windows", "", starts(), Do::Start);
        self.toggle(X + (WIDE - 12.0) / 2.0 + 12.0, y, (WIDE - 12.0) / 2.0, "Update by themselves", &if k.updates == 1 { crate::update::words() } else { format!("{}. It stays as it is", crate::update::VERSION) }, k.updates == 1, Do::Flip(|k| &mut k.updates, Mood::Proud));
        y + 50.0
    }
    fn sounds(&mut self, k: &Keep) -> f32 {
        let c = self.c;
        self.toggle(X, 80.0, WIDE, "Little voices", "Giggles, yawns, boings and a “hmph!”", k.sound == 1, Do::Flip(|k| &mut k.sound, Mood::Giggle));
        self.label("How loud", X, 150.0);
        self.slider(X + 96.0, 147.0, WIDE - 104.0, k.volume, 0, 100, Do::Slide(|k| &mut k.volume, 0, 100));
        self.toggle(X, 190.0, WIDE, "Silent at night", "From eleven until seven. In calls and films they’re always silent", k.night == 1, Do::Flip(|k| &mut k.night, Mood::Sleep));
        self.toggle(X, 274.0, WIDE, "Listen to me", "You laugh, they laugh. You talk, they nod. You clap, they clap", k.mic == 1, Do::Flip(|k| &mut k.mic, Mood::Laugh));
        self.small("This uses your microphone, and Windows shows its microphone sign meanwhile. They only notice how loud it is and in what rhythm: laughing, talking, humming, sighing, clapping or noise. No words are understood, nothing is recorded, and nothing leaves this PC.", X + 4.0, 334.0, WIDE - 8.0, 60.0);
        if k.mic == 0 { return 400.0 }
        // How loud you are now, and what they made of it.
        let t = self.live.split('\n').next().unwrap_or("").to_string();
        self.boxy(X, 398.0, WIDE, 92.0, 16.0, c.card); self.ring(X + 0.5, 398.5, WIDE - 1.0, 91.0, 16.0, c.line, 1.0);
        let up = self.up();
        self.scenes.push(Scene { pic: Pic::Meter, x: X + 8.0, y: 406.0 - up, w: WIDE - 16.0, h: 42.0 });
        self.text(&t, X + 18.0, 452.0, WIDE - 36.0, 32.0, 13.5, true, c.ink, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        let w = (WIDE - 12.0) / 2.0;
        self.toggle(X, 504.0, w, "Sway when I hum", "You hum or sing, and they join in", k.sway == 1, Do::Flip(|k| &mut k.sway, Mood::Sway));
        self.toggle(X + w + 12.0, 504.0, w, "Come when I sigh", "With a hug, every two minutes at most", k.sigh == 1, Do::Flip(|k| &mut k.sigh, Mood::Near));
        self.title("Which microphone", 570.0);
        let mics = ear::MICS.lock().map(|m| m.clone()).unwrap_or_default();
        let mut all = vec![("The one Windows uses".to_string(), k.ear.is_empty(), Do::Mic(usize::MAX))];
        all.extend(mics.iter().take(8).enumerate().map(|(i, m)| (m.1.chars().take(60).collect(), m.0 == k.ear, Do::Mic(i))));
        self.small("If the bar doesn’t move when you talk, it’s the wrong one: choose another.", X, 596.0, WIDE, 18.0);
        self.chips(X, 622.0, WIDE, &all)
    }
    fn helps(&mut self, k: &Keep, a: &App) -> f32 {
        self.label("Focus time", X, 79.0);
        self.chips(X + 92.0, 72.0, 420.0, &[15, 25, 45, 60].map(|m| (format!("{m} min"), k.focus == m, Do::Set(|k| &mut k.focus, m))));
        self.button(if a.focus.is_some() { "Stop" } else { "Start" }, X + WIDE - 104.0, 70.0, 104.0, true, Do::Focus);
        if !self.live.is_empty() { let t = self.live.clone(); self.small(&t, X + 92.0, 108.0, 300.0, 18.0) }
        let mut y = self.grid(130.0, &[("Bring me water", "Every 50 minutes", k.breaks, |k| &mut k.breaks, Mood::Sip), ("Rest my eyes", "20 seconds, every 20 minutes", k.eyes, |k| &mut k.eyes, Mood::Eyebreak)]);
        y += 8.0;
        self.button("Breathe with them for a minute", X, y, 262.0, false, Do::Breathe);
        self.button("Ask them, yes or no", X + 274.0, y, 190.0, false, Do::Ask);
        y += 50.0;
        self.label("Remind me", X, y);
        y += 24.0;
        self.field(8, X, y, 104.0); self.field(9, X + 112.0, y, WIDE - 112.0 - 84.0); self.button("Add", X + WIDE - 76.0, y, 76.0, true, Do::AddRemind);
        y += 38.0;
        let said = if self.said.is_empty() { "A time like 17:30, 5 pm or “in 20” minutes, and then what".to_string() } else { self.said.clone() };
        self.small(&said, X + 2.0, y, WIDE, 18.0);
        y += 20.0;
        for (i, r) in Keep::list(&k.remind).iter().take(12).enumerate() {
            let (t, what) = r.split_once(' ').unwrap_or((r, ""));
            self.line(y, &format!("{}   {what}", clock(t)), Do::DropRemind(i));
            y += 28.0;
        }
        y += 14.0;
        self.label("A note they hold up until you clear it", X, y);
        self.field(4, X, y + 24.0, WIDE);
        y += 72.0;
        self.label("Counting down to", X, y); self.label("on this day", X + WIDE - 170.0, y);
        self.field(5, X, y + 24.0, WIDE - 182.0); self.field(6, X + WIDE - 170.0, y + 24.0, 170.0);
        let now = days::now();
        let t = if k.event_day.is_empty() { "A day like 24/12/2027".into() } else { days::day(&k.event_day, now).map_or("That’s no day I know. Try 24/12/2027".into(), |d| days::until(&k.event, d, now).unwrap_or("That day is over".into())) };
        self.small(&t, X + 2.0, y + 62.0, WIDE, 18.0);
        y + 80.0
    }
    fn line(&mut self, y: f32, t: &str, gone: Do) {
        let c = self.c;
        self.text(t, X + 8.0, y, WIDE - 50.0, 26.0, 13.0, false, c.ink, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        let over = self.over();
        self.text("✕", X + WIDE - 34.0, y, 26.0, 26.0, 12.0, true, if over { HOT } else { c.soft }, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
        self.hit(X + WIDE - 34.0, y, 26.0, 26.0, gone);
    }
    fn tasks(&mut self, k: &Keep, a: &App) -> f32 {
        let c = self.c;
        // Notes, as they look on your screen.
        self.title("Sticky notes", 74.0);
        self.field(12, X, 106.0, WIDE - 84.0); self.button("Add", X + WIDE - 76.0, 106.0, 76.0, true, Do::AddStick);
        let all = notes::sticks(&k.sticks);
        self.small(if all.len() >= notes::STICKS { "That’s as many as fit. Finish one first." } else { "They hold it up. Drag it wherever you want it, or onto one of them. A click on the tick, and it’s done." }, X + 2.0, 144.0, WIDE, 18.0);
        let mut y = 172.0;
        let w = (WIDE - 36.0) / 4.0;
        for (i, n) in all.iter().enumerate() {
            let (x, y) = (X + (i % 4) as f32 * (w + 12.0), y + (i / 4) as f32 * 134.0);
            let lines = a.words.lines(&n.text, 19.0, 160.0, 3);
            let k = self.k;
            self.draw_in(x + w / 2.0, y + 8.0, 0.8, 130.0, |px, t| notes::sticky(px, t, &a.words, &lines, n.colour, 0.8 * k));
            let h = 0.8 * (76.0 + 23.0 * lines.len().max(2) as f32);
            self.hit(x + w / 2.0 + 40.0, y + h - 32.0, 36.0, 36.0, Do::DoneStick(i));
            self.dot(x + w / 2.0 + 72.0, y + 12.0, 10.0, c.off);
            let over = self.over();
            self.text("✕", x + w / 2.0 + 62.0, y + 2.0, 20.0, 19.0, 10.0, true, if over { HOT } else { c.ink }, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            self.hit(x + w / 2.0 + 60.0, y, 24.0, 24.0, Do::DropStick(i));
        }
        y += all.len().div_ceil(4) as f32 * 134.0 + 12.0;
        // Habits, each with its flower.
        self.title("Habits", y); y += 32.0;
        let all = notes::habits(&k.habits);
        if all.len() < notes::HABITS { self.field(13, X, y, WIDE - 84.0); self.button("Add", X + WIDE - 76.0, y, 76.0, true, Do::AddHabit); y += 38.0 }
        self.small(if all.is_empty() { "Something you want to do every day, like “Read” or “Go for a walk”. It gets a flower, and grows a little with each day." } else { "Click its pot on your screen, or here, when you’ve done it today. A flower that’s dry only needs a new start." }, X + 2.0, y, WIDE, 18.0);
        y += 26.0;
        let day = notes::today();
        for (i, h) in all.iter().enumerate() {
            let x = X + i as f32 * (w + 12.0);
            let (over, done, k) = (self.over(), h.done(day), self.k);
            self.boxy(x, y, w, 208.0, 16.0, if over { c.over } else { c.tile }); self.ring(x + 1.0, y + 1.0, w - 2.0, 206.0, 15.0, if done { HOT } else { c.line }, if done { 2.4 } else { 1.0 });
            let one = [notes::Pot::of(h, i, day)];
            self.draw_in(x + w / 2.0, y + 164.0, 0.68, 230.0, |px, t| notes::pots(px, t, &a.words, &one, 0.68 * k));
            self.text(&match (h.streak, h.total) { (_, 0) => "Not yet".to_string(), (s, n) if h.last >= day - 1 && s > 1 => { let _ = n; format!("{s} days in a row") }, (_, 1) => "1 day".into(), (_, n) => format!("{n} days in all") }, x + 4.0, y + 168.0, w - 8.0, 18.0, 11.5, true, c.ink, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            self.text(&if done { notes::next(h.total).map_or("Done today".to_string(), |n| if n == 1 { "Done. It grows tomorrow".into() } else { format!("Done. It grows in {n} days") }) } else { "Click when it’s done".into() }, x + 4.0, y + 185.0, w - 8.0, 16.0, 11.0, false, c.soft, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            self.hit(x + w - 28.0, y + 4.0, 24.0, 24.0, Do::DropHabit(i));
            let gone = self.hover == Some(self.hits.len() - 1);
            self.text("✕", x + w - 28.0, y + 4.0, 24.0, 24.0, 11.0, true, if gone { HOT } else { c.soft }, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            self.hit(x, y, w, 208.0, Do::Habit(i));
        }
        if !all.is_empty() { y += 224.0 }
        self.title("To do", y);
        let from = y - 44.0;
        self.field(10, X, from + 76.0, WIDE - 84.0); self.button("Add", X + WIDE - 76.0, from + 76.0, 76.0, true, Do::AddTask);
        let all = Keep::list(&k.tasks);
        if all.is_empty() { self.small("Write down what you want to do today. For everything you tick off, they throw confetti.", X + 2.0, from + 124.0, WIDE, 40.0) }
        for (i, t) in all.iter().enumerate() {
            let y = from + 126.0 + i as f32 * 37.0;
            let done = t.starts_with('+');
            let name = t.trim_start_matches(['+', '-']);
            let over = self.over();
            self.ring(X + 7.0, y + 7.0, 20.0, 20.0, 7.0, if done || over { HOT } else { c.soft }, 2.0);
            if done { self.boxy(X + 6.0, y + 6.0, 22.0, 22.0, 7.0, HOT); let mut p = PathBuilder::new(); p.move_to(X + 11.0, y + 17.5); p.line_to(X + 15.5, y + 22.0); p.line_to(X + 23.0, y + 12.5); self.stroke(p.finish(), WHITE_, 2.8) }
            self.text(name, X + 40.0, y, WIDE - 90.0, 34.0, 14.0, false, if done { c.soft } else { c.ink }, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
            self.hit(X, y, WIDE - 46.0, 34.0, Do::Tick(i));
            let over = self.over();
            self.text("✕", X + WIDE - 34.0, y + 3.0, 26.0, 26.0, 12.0, true, if over { HOT } else { c.soft }, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            self.hit(X + WIDE - 34.0, y + 3.0, 26.0, 26.0, Do::DropTask(i));
        }
        from + 126.0 + all.len().max(1) as f32 * 37.0
    }
    fn friends(&mut self, k: &Keep, a: &App) -> f32 {
        let (level, c) = (k.level(), self.c);
        self.boxy(X, 76.0, WIDE, 92.0, 18.0, c.card); self.ring(X + 0.5, 76.5, WIDE - 1.0, 91.0, 18.0, c.line, 1.0);
        self.label("Your friendship", X + 20.0, 90.0);
        for i in 0..5 { let to = if i < level { HOT } else { c.off }; self.draw_in(X + 38.0 + i as f32 * 48.0, 138.0, 0.82, 30.0, |px, t| Pen { px, t }.heart(0.0, 0.0, 1.0, 0.0, to)) }
        let next = puppet::GIFTS.iter().find(|g| g.2 > level).map_or(String::new(), |g| format!(" With the next heart comes: {}.", g.0.to_lowercase()));
        self.small(&(["You’ve just met. Stroke their heads now and then.", "They like you.", "They’re happy when you come.", "Good friends.", "Very good friends.", "Best friends for ever."][level as usize].to_string() + &next), X + 290.0, 118.0, WIDE - 310.0, 40.0);
        let w = (WIDE - 12.0) / 2.0;
        for i in 0..2 {
            let x = X + i as f32 * (w + 12.0);
            self.boxy(x, 180.0, w, 72.0, 16.0, c.card); self.ring(x + 0.5, 180.5, w - 1.0, 71.0, 16.0, c.line, 1.0);
            let f = a.pals[i].feels.as_ref();
            let m = f.map_or(Mood::Idle, |f| match f.0 { Feels::Happy => Mood::Love, Feels::Proud => Mood::Proud, Feels::Sad => Mood::Mope, Feels::Grumpy => Mood::Angry });
            self.tile_of(a, a.look(i == 0), x + 38.0, 243.0, 0.15, m);
            self.text(&format!("{} is {}", a.name(i), f.map_or("fine", |f| match f.0 { Feels::Happy => "happy", Feels::Proud => "proud", Feels::Sad => "a little sad", Feels::Grumpy => "grumpy" })), x + 78.0, 192.0, w - 88.0, 20.0, 13.5, true, c.ink, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
            self.text(&f.map_or("Nothing special today".to_string(), |f| format!("because {}", f.2)), x + 78.0, 213.0, w - 88.0, 32.0, 12.0, false, c.soft, DT_WORDBREAK | DT_END_ELLIPSIS);
        }
        self.label("Your birthday", X, 274.0); self.field(7, X, 298.0, 150.0);
        let t = if k.birthday > 0 { format!("On {} {} there’s cake.", k.birthday % 100, MONTHS[(k.birthday / 100 - 1).clamp(0, 11) as usize]) } else if self.said.is_empty() { "Day and month, like 24/12".into() } else { self.said.clone() };
        self.small(&t, X + 164.0, 307.0, WIDE - 164.0, 20.0);
        self.label("Words they say to you, now and then", X, 352.0);
        self.field(3, X, 376.0, WIDE - 84.0); self.button("Add", X + WIDE - 76.0, 376.0, 76.0, true, Do::AddWord);
        let all = Keep::list(&k.words);
        if all.is_empty() { self.small("“Drink some water, love.” “You’re my favourite person.” Until you add some, they use their own.", X + 2.0, 418.0, WIDE, 36.0) }
        for (i, t) in all.iter().enumerate() { self.line(418.0 + i as f32 * 28.0, t, Do::DropWord(i)) }
        let y = (418.0 + all.len().max(1) as f32 * 28.0 + 22.0).max(H - 70.0);
        self.small(&format!("Chuck & Holly {}. What you write here, and what they notice, stays on this PC. Only the name of your town leaves it, if you give one, to ask Open-Meteo.com for the weather.", env!("CARGO_PKG_VERSION")), X + 2.0, y, WIDE, 40.0);
        y + 36.0
    }
    /// Copies a picture into this one, and gives back which part of the window that was. What's on the page stays under its name.
    fn lay(&mut self, from: &Pixmap, x: f32, y: f32, page: bool) -> RECT {
        let (w, h) = (self.px.width() as i32, self.px.height() as i32);
        let (l, t) = ((x * self.k).round() as i32, (y * self.k).round() as i32);
        let top = if page { (TOP * self.k).ceil() as i32 } else { 0 };
        let r = RECT { left: l.max(0), top: t.max(top), right: (l + from.width() as i32).min(w), bottom: (t + from.height() as i32).min(h) };
        if r.right <= r.left || r.bottom <= r.top { return RECT::default() }
        let n = (r.right - r.left) as usize * 4;
        for y in r.top..r.bottom { let a = ((y - t) as usize * from.width() as usize + (r.left - l) as usize) * 4; let b = (y as usize * w as usize + r.left as usize) * 4; self.px.data_mut()[b..b + n].copy_from_slice(&from.data()[a..a + n]) }
        r
    }
    /// The scenes that can be seen, one moment further. With `turn` only every third of them: that's smooth enough for so many.
    fn scenes_now(&mut self, a: &App, turn: Option<usize>) -> Vec<RECT> {
        let (t, c, k) = (self.born.elapsed().as_secs_f32(), self.c, self.k);
        let all = std::mem::take(&mut self.scenes);
        let mut out = vec![];
        for (i, s) in all.iter().enumerate() {
            if turn.is_some_and(|n| i % 3 != n % 3) { continue }
            let Some(mut px) = Pixmap::new((s.w * k).round() as u32, (s.h * k).round() as u32) else { continue };
            px.fill(Color::from_rgba8(c.card.0, c.card.1, c.card.2, 255));
            guide::scene(&mut px, k, s.pic, t + i as f32 * 0.37, a, c.sky);
            let r = self.lay(&px, s.x, s.y, true);
            if r.right > r.left { out.push(r) }
        }
        self.scenes = all;
        out
    }
    /// Both of them, alive, as they look now. What you switch on they show you.
    fn preview(&mut self, a: &App) -> RECT {
        let (t, c, k) = (self.born.elapsed().as_secs_f32(), self.c, self.k);
        self.drawn = t;
        let (x, y, w, h) = (14.0, 14.0, LEFT - 28.0, 206.0);
        let Some(mut px) = Pixmap::new((w * k).round() as u32, (h * k).round() as u32) else { return RECT::default() };
        px.fill(Color::from_rgba8(c.side.0, c.side.1, c.side.2, 255));
        if let Some(p) = puppet::boxy(0.0, 0.0, w, h, 20.0) { px.fill_path(&p, &paint(c.sky, 1.0), FillRule::Winding, Transform::from_scale(k, k), None) }
        let since = t - self.demo.1;
        let m = if since < 2.6 { self.demo.0 } else { Mood::Idle };
        let s = 0.41 * k;
        for girl in [true, false] {
            let look = a.look(girl);
            let Some(mut one) = Pixmap::new((ROOM.2 * s) as u32, (ROOM.3 * s) as u32) else { continue };
            let way = if girl { 1.0 } else { -1.0 };
            let o = guide::moment(m, if m == Mood::Idle { t } else { since.max(0.0) }, girl, look.body, way);
            puppet::draw(&mut one, 0.0, &look, &o, &[], None, if m == Mood::Call { Some(("On a call", true)) } else { None }, 9, &a.words, s);
            let mid = (w / 2.0 - way * if m == Mood::Hug { 26.0 } else { 45.0 }) * k;
            px.draw_pixmap((mid + ROOM.0 * s) as i32, ((h - 16.0) * k + ROOM.1 * s) as i32, one.as_ref(), &Default::default(), Transform::identity(), None);
        }
        self.lay(&px, x, y, false)
    }
    /// The picture, and the words on it: Windows writes those, in every language.
    fn finish(&mut self, only: Option<RECT>) {
        let (w, h) = (self.px.width() as i32, self.px.height() as i32);
        let r = only.unwrap_or(RECT { left: 0, top: 0, right: w, bottom: h });
        unsafe {
            let _ = GdiFlush();
            for y in r.top..r.bottom.min(h) {
                let n = (r.right.min(w) - r.left) as usize * 4;
                let at = (y * w + r.left) as usize * 4;
                let to = std::slice::from_raw_parts_mut(self.paper.bits.add(at), n);
                for (d, s) in to.chunks_exact_mut(4).zip(self.px.data()[at..at + n].chunks_exact(4)) { d.copy_from_slice(&[s[2], s[1], s[0], 255]) }
            }
            if only.is_none() {
                SetBkMode(self.paper.dc, TRANSPARENT);
                let page = CreateRectRgn((LEFT * self.k) as i32, (TOP * self.k).ceil() as i32, w, h);
                for t in std::mem::take(&mut self.texts) {
                    SelectClipRgn(self.paper.dc, if t.page { Some(page) } else { None });
                    let f = self.font(t.size, t.bold);
                    let old = SelectObject(self.paper.dc, f.into());
                    SetTextColor(self.paper.dc, COLORREF(t.c.0 as u32 | (t.c.1 as u32) << 8 | (t.c.2 as u32) << 16));
                    let k = self.k;
                    let mut r = RECT { left: (t.x * k) as i32, top: (t.y * k) as i32, right: ((t.x + t.w) * k) as i32, bottom: ((t.y + t.h) * k) as i32 };
                    let mut v: Vec<u16> = t.t.encode_utf16().collect();
                    DrawTextW(self.paper.dc, &mut v, &mut r, t.how | DT_NOPREFIX);
                    SelectObject(self.paper.dc, old);
                }
                SelectClipRgn(self.paper.dc, None);
                let _ = DeleteObject(page.into());
            }
            let _ = InvalidateRect(Some(self.win), Some(&r), false);
        }
        #[cfg(debug_assertions)]
        if let (Some(d), None) = (std::env::var_os("CH_SHOT"), only) {
            if let Some(mut out) = Pixmap::new(w as u32, h as u32) {
                unsafe { let _ = GdiFlush(); let from = std::slice::from_raw_parts(self.paper.bits, (w * h * 4) as usize); for (d, s) in out.data_mut().chunks_exact_mut(4).zip(from.chunks_exact(4)) { d.copy_from_slice(&[s[2], s[1], s[0], 255]) } }
                let f = std::path::Path::new(&d).join("panel.png");
                let _ = out.save_png(f.with_extension("new")); let _ = std::fs::rename(f.with_extension("new"), f);
            }
        }
    }
}
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/// A reminder's time, as you'd read it: today only the time.
fn clock(t: &str) -> String {
    let v: i64 = t.parse().unwrap_or(0);
    let n = days::now();
    let time = format!("{:02}:{:02}", v / 100 % 100, v % 100);
    if v / 10000 == days::stamp(n) / 10000 { time } else { format!("{} {}, {time}", v / 10000 % 100, &MONTHS[(v / 1000000 % 100 - 1).clamp(0, 11) as usize][..3]) }
}
/// What changes while you look at it.
fn live_text(page: usize, a: &App) -> String {
    match page {
        7 if a.keep.mic == 1 => match ear::STATE.load(Relaxed) {
            1 => if a.pals.iter().any(|p| p.mood == Mood::Laugh) { "They heard you laugh!" } else if a.hums.is_some() || ear::HUM.load(Relaxed) { "You’re humming, how nice!" } else if a.pals.iter().any(|p| p.mood == Mood::Clap) { "They heard you clap!" } else if a.sighed > 0.0 && a.now - a.sighed < 5.0 { "They heard you sigh" } else if a.pals.iter().any(|p| p.mood == Mood::Ears) { "That was loud!" } else if ear::TALK.load(Relaxed) { "They’re listening to you talk" } else { "Listening… try a laugh, or clap twice" },
            2 => "No microphone found, or Windows doesn’t allow it (Settings, Privacy, Microphone)",
            3 => "Your microphone is a Bluetooth one. Listening would make your music sound bad, so they don’t",
            4 => "It’s completely silent. Is it muted, or switched off? Or choose another one below",
            _ => "One moment…",
        }.to_string() + "\n" + &ear::MICS.lock().map_or(0, |m| m.len()).to_string(),
        6 => match sky::STATE.load(Relaxed) { 1 => "Asking…".into(), 3 => "I don’t know that town".into(), 4 => "No answer. They’ll ask again".into(), 2 => format!("{}, {}°", ["", "Sunny", "Cloudy", "Raining", "Snowing", "A thunderstorm"][sky::SKY.load(Relaxed).clamp(0, 5) as usize], sky::WARM.load(Relaxed)), _ => String::new() },
        10 => a.pals.iter().map(|p| p.feels.as_ref().map_or(String::new(), |f| f.2.clone())).collect(),
        4 => format!("{}{}", a.play.is_some(), a.keep.best_hoop + a.keep.best_balloon + a.keep.best_snack + a.keep.best_holes + a.keep.fish + a.keep.duels),
        5 => a.keep.tricks.to_string(),
        2 => crate::update::words(),
        9 => format!("{}{}", a.keep.habits, a.keep.sticks.len()),
        8 => a.focus.map_or(String::new(), |t| { let s = (t - a.now).max(0.0) as i32; format!("{}:{:02} left", s / 60, s % 60) }),
        _ => String::new(),
    }
}

/// Draws all of it again.
fn refresh() {
    let new = with(|a| mine(|p| {
        p.all(a);
        // It got shorter: not further than its end.
        if p.scroll > (p.tall - H).max(0.0) { p.move_to(p.scroll); p.all(a) }
        p.finish(None);
        let dark = is_dark(a.keep.theme);
        if p.dark != Some(dark) { p.dark = Some(dark); unsafe { let _ = DeleteObject(p.brush.into()); p.brush = CreateSolidBrush(ink(p.c.card)); let v = dark as i32; let _ = DwmSetWindowAttribute(p.win, DWMWA_USE_IMMERSIVE_DARK_MODE, &v as *const i32 as _, 4); } return true }
        p.spec.iter().map(|f| f.id).ne(p.fields.iter().map(|f| f.0))
    })).flatten();
    if new == Some(true) { fields() } else { place() }
}
fn ink(c: Rgb) -> COLORREF { COLORREF(c.0 as u32 | (c.1 as u32) << 8 | (c.2 as u32) << 16) }
/// The fields go where the page goes, and aren't there where it can't be seen.
fn place() {
    let Some((k, all)) = mine(|p| (p.k, p.spec.iter().filter_map(|s| p.fields.iter().find(|f| f.0 == s.id).map(|f| (f.1, *s))).collect::<Vec<_>>())) else { return };
    for (w, f) in all { unsafe {
        let on = f.y >= TOP - 2.0 && f.y + 30.0 < H;
        let (x, y) = (((f.x + 10.0) * k) as i32, ((f.y + 7.0) * k) as i32);
        let _ = SetWindowPos(w, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | if on { SWP_SHOWWINDOW } else { SWP_HIDEWINDOW });
    } }
}
/// The page goes up or down, and what's under the mouse now isn't what was there before.
fn scroll(to: f32) {
    let win = mine(|p| { p.move_to(to); p.win });
    if let Some(w) = win { unsafe { let mut m = POINT::default(); let _ = GetCursorPos(&mut m); let _ = ScreenToClient(w, &mut m); let i = if hidden_test() { None } else { mine(|p| p.find(m.x as f32 / p.k, m.y as f32 / p.k)).flatten() }; mine(|p| p.hover = i.filter(|i| !p.hits[*i].page)); } }
    refresh();
}
pub fn is_open() -> bool { PANEL.with(|p| p.try_borrow().map_or(true, |p| p.is_some())) }
/// How soon it wants to move again, in seconds.
pub fn live() -> f32 {
    let want = mine(|p| unsafe { if IsIconic(p.win).as_bool() { None } else { Some((p.born.elapsed().as_secs_f32() - p.drawn, GetForegroundWindow() == p.win || hidden_test())) } }).flatten();
    let Some((ago, front)) = want else { return f32::MAX };
    // It only moves while you're using it.
    if !front { return 0.5 }
    if ago < 0.030 { return 0.034 - ago }
    let again = with(|a| mine(|p| {
        let new = live_text(p.page, a);
        if new != p.live { return true }
        let r = p.preview(a);
        p.finish(Some(r));
        p.turn += 1;
        for r in p.scenes_now(a, Some(p.turn)) { p.finish(Some(r)) }
        false
    })).flatten();
    if again == Some(true) { refresh() }
    0.034
}
/// Enter adds what you wrote, and Escape closes.
pub fn key(m: &MSG) -> bool {
    if m.message != WM_KEYDOWN { return false }
    let Some((win, fields)) = mine(|p| (p.win, p.fields.clone())) else { return false };
    if m.hwnd != win && !fields.iter().any(|f| f.1 == m.hwnd) { return false }
    match VIRTUAL_KEY(m.wParam.0 as u16) {
        VK_ESCAPE => { close(); true }
        v @ (VK_PRIOR | VK_NEXT | VK_UP | VK_DOWN | VK_HOME | VK_END) if m.hwnd == win => { let s = mine(|p| p.scroll).unwrap_or(0.0); scroll(match v { VK_PRIOR => s - 560.0, VK_NEXT => s + 560.0, VK_UP => s - 70.0, VK_DOWN => s + 70.0, VK_HOME => 0.0, _ => 1.0e6 }); true }
        VK_RETURN => { match fields.iter().find(|f| f.1 == m.hwnd).map(|f| f.0) { Some(8 | 9) => act(Do::AddRemind), Some(10) => act(Do::AddTask), Some(12) => act(Do::AddStick), Some(13) => act(Do::AddHabit), Some(3) => act(Do::AddWord), _ => {} } true }
        VK_TAB => { if let Some(i) = fields.iter().position(|f| f.1 == m.hwnd).or(fields.len().checked_sub(1)) { unsafe { let n = fields[(i + 1) % fields.len()].1; let _ = SetFocus(Some(n)); SendMessageW(n, 0x00B1, Some(WPARAM(0)), Some(LPARAM(-1))); } } true }
        _ => false,
    }
}
fn read(w: HWND) -> String { let mut b = [0u16; 300]; let n = unsafe { GetWindowTextW(w, &mut b) } as usize; String::from_utf16_lossy(&b[..n]).trim().to_string() }
fn read_id(id: u16) -> (String, Option<HWND>) { let w = mine(|p| p.fields.iter().find(|f| f.0 == id).map(|f| f.1)).flatten(); (w.map_or(String::new(), read), w) }
fn text_of(k: &Keep, id: u16) -> String {
    match id { 1 => k.holly.clone(), 2 => k.chuck.clone(), 4 => k.note.clone(), 5 => k.event.clone(), 6 => k.event_day.clone(), 11 => k.town.clone(), 7 if k.birthday > 0 => format!("{}/{}", k.birthday % 100, k.birthday / 100), _ => String::new() }
}
/// The fields of this page, instead of those of the one before.
fn fields() {
    let Some((win, k, spec, old)) = mine(|p| (p.win, p.k, p.spec.clone(), std::mem::take(&mut p.fields))) else { return };
    let Some(keep) = with(|a| a.keep.clone()) else { return };
    unsafe {
        for (_, w) in old { let _ = DestroyWindow(w); }
        let font = mine(|p| p.font(13.5, false)).unwrap_or_default();
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let mut new = vec![];
        for f in spec {
            let t: Vec<u16> = text_of(&keep, f.id).encode_utf16().chain([0]).collect();
            let Ok(w) = CreateWindowExW(Default::default(), w!("EDIT"), PCWSTR(t.as_ptr()), WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32), ((f.x + 10.0) * k) as i32, ((f.y + 7.0) * k) as i32, ((f.w - 20.0) * k) as i32, (20.0 * k) as i32, Some(win), Some(HMENU(f.id as usize as _)), Some(inst), None) else { continue };
            SendMessageW(w, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
            // Long enough for all of them, and short enough for a bubble.
            SendMessageW(w, 0x00C5, Some(WPARAM(match f.id { 1 | 2 => 16, 13 => 24, _ => 80 })), None);
            new.push((f.id, w));
        }
        mine(|p| p.fields = new);
    }
    place();
}
fn act(what: Do) {
    let mut again = false;
    let empty = |w: Option<HWND>| if let Some(w) = w { unsafe { let _ = SetWindowTextW(w, w!("")); let _ = SetFocus(Some(w)); } };
    let show = |m: Mood| { mine(|p| p.demo = (m, p.born.elapsed().as_secs_f32())); };
    let change = |f: &mut dyn FnMut(&mut App)| { with(|a| { f(a); applied(a) }); };
    match what {
        Do::Page(i) => { if i == guide::P_SOUND { ear::look() } with(applied); mine(|p| { p.page = i; p.said.clear(); p.hover = None; p.scroll = 0.0; p.sure = false }); again = true }
        Do::Pair(b) => { change(&mut |a| { let (h, c) = (guide::natural(b, true), guide::natural(b, false)); let k = &mut a.keep; (k.h_body, k.c_body, k.h_skin, k.c_skin, k.h_mouth, k.c_mouth) = (b as i32, b as i32, h.skin as i32, c.skin as i32, h.mouth as i32, c.mouth as i32) }); show(Mood::Hop) }
        Do::Mix => {
            // Another two each time, and never the same animal twice.
            let n = mine(|p| { p.turn += 1; p.born.elapsed().as_millis() as usize }).unwrap_or(0);
            let all: Vec<usize> = (puppet::MONSTERS..BODIES.len()).collect();
            change(&mut |a| { let i = n % all.len(); let j = (i + 1 + n / 16 % (all.len() - 1)) % all.len(); let k = &mut a.keep; let first = k.h_body == k.c_body; let (b, d) = if first && k.h_body != 7 { (7, 8) } else { (all[i], all[j]) }; let (h, c) = (guide::natural(b, true), guide::natural(d, false)); (k.h_body, k.c_body, k.h_skin, k.c_skin, k.h_mouth, k.c_mouth) = (b as i32, d as i32, h.skin as i32, c.skin as i32, 1, 1) });
            show(Mood::Hop)
        }
        Do::Bit(f, b, m) => { let mut on = false; change(&mut |a| { let v = f(&mut a.keep); *v ^= b; on = *v & b != 0 }); if on { show(m) } }
        Do::React(i) => { let mut on = false; change(&mut |a| { a.keep.off ^= 1 << i; on = a.keep.off & 1 << i == 0; if on && a.keep.react == 0 { a.keep.react = 60 } }); if on { show(guide::MOODS[i]) } }
        Do::AllReact(on) => { change(&mut |a| { a.keep.off = if on { 0 } else { (1 << feel::KINDS.len()) - 1 }; if on && a.keep.react == 0 { a.keep.react = 60 } }); if on { show(Mood::Cheer) } }
        Do::Show(Go::Page(i)) => return act(Do::Page(i)),
        Do::Show(Go::Menu(i)) | Do::Menu(i) => { if let Some(m) = with(|a| a.main) { choose(m, i) } }
        Do::Show(g) => { with(|a| a.show_me(g)); }
        Do::Feed(f) => { with(|a| a.feed(f)); show(Mood::Munch) }
        Do::Teach(i) => { with(|a| a.teach(i)); show(life::TRICKS[i].1 .0) }
        Do::Scroll(y) => return scroll(y),
        Do::Bar => {}
        Do::Locked => show(Mood::Mope),
        Do::Forget => if mine(|p| { let was = p.sure; p.sure = !was; was }) == Some(true) { home::forget() },
        Do::Who(g) => { mine(|p| p.girl = g); again = true }
        Do::Set(f, v) => { change(&mut |a| *f(&mut a.keep) = v); show(Mood::Hop) }
        Do::Flip(f, m) => { let mut on = false; change(&mut |a| { let v = f(&mut a.keep); *v ^= 1; on = *v == 1 }); if on { show(m) } if on && m == Mood::Giggle { with(|a| a.sample()); } }
        Do::Wear(b) => { let g = mine(|p| p.girl).unwrap_or(true); change(&mut |a| { let w = if g { &mut a.keep.h_wear } else { &mut a.keep.c_wear }; *w = put_on(*w as u32, b) as i32 }); show(Mood::Hop) }
        Do::Slide(..) => {}
        Do::Start => if !hidden_test() { set_starts(!starts()) },
        Do::Focus => { with(|a| a.begin_focus()); show(Mood::Focus) }
        Do::Breathe => { with(|a| a.breathe = if a.breathe.is_some() { None } else { Some(a.now) }); show(Mood::Breathe) }
        Do::Ask => { with(|a| a.ask()); show(Mood::Think) }
        Do::Home => { with(|a| { a.bed = !a.bed; a.rest = None }); }
        Do::AddRemind => {
            let ((t, a), (text, b)) = (read_id(8), read_id(9));
            let said = match (days::when(&t, days::now()), text.is_empty()) {
                (None, _) => { unsafe { if let Some(a) = a { let _ = SetFocus(Some(a)); } } "I don’t know that time. Try 17:30, 5 pm or “in 20”".to_string() }
                (_, true) => { unsafe { if let Some(b) = b { let _ = SetFocus(Some(b)); } } "And what should they remind you of?".to_string() }
                (Some(at), _) => { change(&mut |a| { let line = format!("{at} {}", text.replace('|', "/")); let mut all = Keep::list(&a.keep.remind); all.push(line); all.sort(); a.keep.remind = all.join("|") }); empty(b); empty(a); show(Mood::Nod); format!("Okay, at {}", clock(&at.to_string())) }
            };
            mine(|p| p.said = said);
        }
        Do::DropRemind(i) => change(&mut |a| a.keep.remind = without(&a.keep.remind, i)),
        Do::Mic(i) => { let id = ear::MICS.lock().ok().and_then(|m| m.get(i).map(|m| m.0.clone())).unwrap_or_default(); change(&mut |a| a.keep.ear = id.clone()) }
        Do::AddStick => { let (t, w) = read_id(12); if !t.is_empty() { with(|a| a.new_stick(&t)); show(Mood::Lift) } empty(w) }
        Do::DoneStick(i) => { with(|a| a.drop_stick(i, true)); show(Mood::Cheer) }
        Do::DropStick(i) => { with(|a| a.drop_stick(i, false)); }
        Do::AddHabit => { let (t, w) = read_id(13); if !t.is_empty() { with(|a| a.new_habit(&t)); show(Mood::Cheer) } empty(w) }
        Do::DropHabit(i) => { with(|a| a.drop_habit(i)); }
        Do::Habit(i) => { with(|a| a.tick_habit(i)); show(Mood::Water) }
        Do::AddTask => { let (t, w) = read_id(10); if !t.is_empty() { change(&mut |a| Keep::add(&mut a.keep.tasks, &format!("-{t}"))); } empty(w) }
        Do::DropTask(i) => change(&mut |a| a.keep.tasks = without(&a.keep.tasks, i)),
        Do::Tick(i) => { let mut done = false; change(&mut |a| { let mut all = Keep::list(&a.keep.tasks); if let Some(t) = all.get_mut(i) { done = !t.starts_with('+'); *t = format!("{}{}", if done { '+' } else { '-' }, t.trim_start_matches(['+', '-'])) } a.keep.tasks = all.join("|"); if done { a.praise() } }); if done { show(Mood::Cheer) } }
        Do::AddWord => { let (t, w) = read_id(3); if !t.is_empty() { change(&mut |a| Keep::add(&mut a.keep.words, &t)); show(Mood::Love) } empty(w) }
        Do::DropWord(i) => change(&mut |a| a.keep.words = without(&a.keep.words, i)),
    }
    let _ = again;
    refresh();
    if again { fields() }
}
fn without(t: &str, i: usize) -> String { Keep::list(t).into_iter().enumerate().filter(|(k, _)| *k != i).map(|v| v.1).collect::<Vec<_>>().join("|") }
fn slide(x: f32) {
    let Some(Some((f, a, z, q))) = mine(|p| p.drag.and_then(|i| p.hits.get(i)).and_then(|h| if let Do::Slide(f, a, z) = h.what { Some((f, a, z, ((x - h.x) / h.w).clamp(0.0, 1.0))) } else { None })) else { return };
    with(|app| { *f(&mut app.keep) = a + ((z - a) as f32 * q).round() as i32; });
    refresh();
}
/// Something was written: what's kept is kept at once.
fn wrote(id: u16, w: HWND) {
    let t = read(w);
    // Only filled in, not written by you.
    if with(|a| text_of(&a.keep, id) == t) != Some(false) { return }
    with(|a| match id {
        1 => a.keep.holly = t, 2 => a.keep.chuck = t, 4 => a.keep.note = t, 5 => a.keep.event = t,
        6 => { a.keep.event_day = t; a.keep.count_day = 0 }
        11 => a.keep.town = t,
        7 => { a.keep.birthday = days::day(&t, days::now()).map_or(0, |d| d.1 * 100 + d.2); a.keep.fest_day = 0 }
        _ => {}
    });
    if matches!(id, 1 | 2 | 5 | 6 | 7) { refresh() }
}
unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let at = || { let k = mine(|p| p.k).unwrap_or(1.0); ((lp.0 & 0xFFFF) as i16 as f32 / k, (lp.0 >> 16 & 0xFFFF) as i16 as f32 / k) };
    let find = |x: f32, y: f32| mine(|p| p.find(x, y)).flatten();
    match m {
        WM_PAINT => {
            let mut s = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut s);
            let r = s.rcPaint;
            mine(|p| { let _ = BitBlt(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, Some(p.paper.dc), r.left, r.top, SRCCOPY); });
            let _ = EndPaint(h, &s);
            return LRESULT(0);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEMOVE => {
            let (x, y) = at();
            if mine(|p| p.drag.is_some()) == Some(true) { slide(x); return LRESULT(0) }
            if let Some(to) = mine(|p| (p.grab > 0.0).then(|| { let long = p.bar().1; (y - p.grab - TOP - 4.0) / (H - TOP - 12.0 - long).max(1.0) * (p.tall - H) })).flatten() { scroll(to); return LRESULT(0) }
            let i = find(x, y);
            if mine(|p| std::mem::replace(&mut p.hover, i) != i) == Some(true) {
                refresh();
                let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
            }
            return LRESULT(0);
        }
        0x02A3 => { if mine(|p| p.hover.take().is_some()) == Some(true) { refresh() } return LRESULT(0) }
        WM_MOUSEWHEEL => { let s = mine(|p| p.scroll).unwrap_or(0.0); scroll(s - (wp.0 >> 16) as i16 as f32 / 120.0 * 96.0); return LRESULT(0) }
        // Windows went dark, or light.
        WM_SETTINGCHANGE => { if with(|a| a.keep.theme) == Some(2) { refresh() } }
        WM_LBUTTONDOWN => {
            let (x, y) = at();
            let _ = SetFocus(Some(h));
            if let Some(i) = find(x, y) {
                let what = mine(|p| p.hits[i].what);
                if let Some(Do::Bar) = what { mine(|p| p.grab = y - p.bar().0 + 0.01); SetCapture(h); } else if let Some(Do::Slide(..)) = what { mine(|p| p.drag = Some(i)); SetCapture(h); slide(x) } else if let Some(w) = what { act(w) }
            }
            return LRESULT(0);
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => { if mine(|p| std::mem::take(&mut p.grab) > 0.0) == Some(true) { if m == WM_LBUTTONUP { let _ = ReleaseCapture(); } refresh(); return LRESULT(0) } if mine(|p| p.drag.take().is_some()) == Some(true) { let _ = with(applied); if mine(|p| p.page) == Some(guide::P_SOUND) { with(|a| a.sample()); } if m == WM_LBUTTONUP { let _ = ReleaseCapture(); } } return LRESULT(0) }
        WM_SETCURSOR if lp.0 as u32 & 0xFFFF == HTCLIENT && wp.0 == h.0 as usize => { let i = mine(|p| p.hover.is_some()).unwrap_or(false); if let Ok(c) = LoadCursorW(None, if i { IDC_HAND } else { IDC_ARROW }) { SetCursor(Some(c)); } return LRESULT(1) }
        WM_COMMAND => { let (id, what) = (wp.0 as u16, (wp.0 >> 16) as u32); if what == EN_CHANGE { wrote(id, HWND(lp.0 as _)) } else if what == EN_KILLFOCUS && matches!(id, 1 | 2 | 4 | 5 | 6 | 7 | 11) { with(applied); } return LRESULT(0) }
        WM_CTLCOLOREDIT => { if let Some((c, b)) = mine(|p| (p.c, p.brush)) { SetTextColor(HDC(wp.0 as _), ink(c.ink)); SetBkColor(HDC(wp.0 as _), ink(c.card)); return LRESULT(b.0 as isize) } }
        WM_DPICHANGED => { let page = mine(|p| p.page); close(); open(); if let Some(i) = page { act(Do::Page(i)) } return LRESULT(0) }
        WM_CLOSE => { close(); return LRESULT(0) }
        _ => {}
    }
    DefWindowProcW(h, m, wp, lp)
}
/// To this page of it.
pub fn go(i: usize) { act(Do::Page(i)) }
pub fn close() {
    let Some(p) = PANEL.with(|p| p.try_borrow_mut().ok().and_then(|mut p| p.take())) else { return };
    with(applied);
    unsafe { let _ = DestroyWindow(p.win); }
}
pub fn open() {
    unsafe {
        if let Some(w) = mine(|p| p.win) { let _ = ShowWindow(w, SW_RESTORE); let _ = SetForegroundWindow(w); return }
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let icon = LoadIconW(Some(inst), PCWSTR(1 as _)).unwrap_or_default();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: CLASS, hIcon: icon, ..Default::default() });
        let mut m = POINT::default();
        let _ = GetCursorPos(&mut m);
        let (area, dpi) = work_area(m.x as f32, m.y as f32);
        // On a small screen it's smaller.
        let k = dpi.min((area.bottom - area.top - 60) as f32 / H).min((area.right - area.left - 40) as f32 / W);
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let mut r = RECT { left: 0, top: 0, right: (W * k) as i32, bottom: (H * k) as i32 };
        let _ = windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi(&mut r, style, false, Default::default(), (dpi * 96.0) as u32);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let away = hidden_test();
        let (x, y) = ((area.left + area.right - w) / 2, (area.top + area.bottom - h) / 2 - if away { UP } else { 0 });
        let Ok(win) = CreateWindowExW(if away { WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW } else { Default::default() }, CLASS, w!("Chuck & Holly"), style, x, y, w, h, None, None, Some(inst), None) else { return };
        let (Some(px), Some(paper)) = (Pixmap::new((W * k) as u32, (H * k) as u32), Paper::new((W * k) as i32, (H * k) as i32)) else { let _ = DestroyWindow(win); return };
        PANEL.with(|p| *p.borrow_mut() = Some(Panel { win, k, px, paper, page: 0, girl: true, hits: vec![], texts: vec![], spec: vec![], fields: vec![], fonts: vec![], hover: None, drag: None, born: Instant::now(), demo: (Mood::Wave, 0.0), live: String::new(), said: String::new(), drawn: 0.0, c: DAY, dark: None, brush: HBRUSH::default(), on_page: false, scroll: 0.0, tall: H, scenes: vec![], turn: 0, tiles: vec![], sure: false, grab: 0.0, sizes: vec![] }));
        refresh();
        let _ = ShowWindow(win, if away { SW_SHOWNOACTIVATE } else { SW_SHOW });
        if !away { let _ = SetForegroundWindow(win); }
    }
}
