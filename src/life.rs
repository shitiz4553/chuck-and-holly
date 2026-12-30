//! What they do and when: alone, with each other, with you, and on your windows.
use crate::act::{self, pose, Beat, Mood};
use crate::days::{self, Fest};
use crate::desk::{self, work_area, Seat};
use crate::keep::Keep;
use crate::puppet::{self, *};
use crate::show::{layer, Paper};
use crate::sound::{self, Say};
use crate::feel::{self, Ev, Feel};
use crate::guide::Go;
use crate::home::Home;
use crate::play::Play;
use crate::{ear, senses, sky, update};
use std::sync::atomic::Ordering::Relaxed;
use std::time::Instant;
use tiny_skia::Pixmap;
use windows::Win32::Foundation::*;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const KIND: [&str; 12] = ["You’ve got this today", "Good to see you!", "You look lovely", "One thing at a time", "So proud of you", "Be kind to yourself", "Today will be good", "We missed you!", "You’re doing great", "Take it easy today", "Big hug!", "Smile, it’s you!"];
const ANSWERS: [&str; 12] = ["Yes!", "Yes, but eat first", "Oh, definitely", "Do it, do it!", "Hmm… no", "Not today", "Ask me tomorrow", "Only if you smile", "I’d say yes", "Nooo way", "Sleep on it", "Your heart knows"];
/// How long you work before they bring water, how long that waits, and when they come back if you don't answer. In seconds.
const WORK: f32 = 50.0 * 60.0;
const SIP: f32 = 40.0;
const AGAIN: f32 = 10.0 * 60.0;
const EYES: f32 = 20.0 * 60.0;

/// Where it sits on a window: which one, how far from its left side, where it likes to be there, and until when.
#[derive(Clone, Copy)]
pub struct Perch { win: HWND, dx: f32, home: f32, until: f32, looked: f32, bad: u8, shake: f32, /// Where that was before, how fast it moves, and how fast it was at most.
    last: Option<(f32, f32)>, v: (f32, f32), most: f32, /// Pulled away so quickly that only its hands still hold on: since when, and how far it has slipped.
    wild: f32, slips: Option<f32>, slip: f32 }
impl Perch { fn on(win: HWND, dx: f32, until: f32, now: f32) -> Self { Perch { win, dx, home: dx, until, looked: now, bad: 0, shake: 0.0, last: None, v: (0.0, 0.0), most: 0.0, wild: 0.0, slips: None, slip: 0.0 } } }
/// Where it hangs at the edge of a screen: 1 left, 2 right, 3 above, how far along it, until when, until when it hides behind it, and when it thinks about that again.
#[derive(Clone, Copy)]
pub struct Hang { pub side: u8, at: f32, until: f32, duck: f32, next: f32 }
/// On a visit to your other screen: where it lives, and until when.
#[derive(Clone, Copy)]
struct Trek { back: f32, until: f32 }
/// In a game or at a trick it isn't where it usually is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage { Free, /// In its hole since then.
    Hidden(f32), /// Out of a hole, from when until when.
    Pop(f32, f32), /// Behind a window, or in a hole with only its eyes out.
    Lurk(Option<HWND>, f32) }
/// How it feels for a while.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Feels { Happy, Proud, Sad, Grumpy }
#[derive(Clone, Copy)]
pub enum Spot { Floor(f32), On(HWND, f32, f32), Edge(u8, f32, f32), Screen(f32, f32) }
pub struct Pal {
    pub girl: bool,
    pub win: HWND,
    px: Pixmap,
    paper: Option<Paper>,
    /// Its middle and its feet on the screen, in dots, and how fast it flies.
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    floor: f32,
    area: RECT,
    pub dpi: f32,
    pub pose: Pose,
    pub mood: Mood,
    since: f32,
    /// Something short that it does, and until when. Then what comes after that.
    pub act: Option<(Mood, f32)>,
    queue: Vec<(Mood, f32)>,
    pub home: f32,
    walk_to: f32,
    speed: f32,
    chase: f32,
    pub held: Option<(f32, f32)>,
    /// Which way it was last shaken, how often, and when.
    shaken: (f32, u8, f32),
    moved: Instant,
    pub perch: Option<Perch>,
    cling: f32,
    trip: Option<Spot>,
    /// It fell because of you, and since when it hides for that. How many hearts of three it has got.
    mad: bool,
    pub sulk: Option<f32>,
    hearts: f32,
    low: f32,
    /// How far it's away in its hole: 0 is here, 1 is gone.
    away: f32,
    specks: Vec<Speck>,
    speck_at: f32,
    say: Option<(String, f32)>,
    say_a: f32,
    board: Option<(String, bool)>,
    fidget: f32,
    blink: f32,
    /// How far the mouse went over its head lately, and when it was last there.
    pub stroke: f32,
    pub stroke_at: f32,
    quick: f32,
    pub mouse_x: f32,
    loved: (f32, u8),
    drawn: Vec<i32>,
    shown: bool,
    stage: Stage,
    /// It jumped by itself, and how it looks meanwhile. Or it was knocked over in a game, and keeps its home.
    leaps: Option<Mood>,
    tumbles: bool,
    /// It walks with something in its hands.
    moves: bool,
    /// Which way it has to look for now, what it eats, and what its knob shows.
    aim: f32,
    food: u8,
    arg: f32,
    pub feels: Option<(Feels, f32, String)>,
    under: Option<HWND>,
    pub hang: Option<Hang>,
    trek: Option<Trek>,
    /// It walks to another screen now, whose floor may be higher or lower. And its next pose is there at once.
    tour: bool,
    snap: bool,
    rode: f32,
}
/// What you can teach them.
pub const TRICKS: [(&str, (Mood, f32)); 5] = [("A twirl", (Mood::Spin, 1.6)), ("A somersault", (Mood::Flip, 1.5)), ("A handstand", (Mood::Stand, 3.0)), ("Juggling", (Mood::Juggle, 3.6)), ("A bow", (Mood::Bow, 1.7))];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What { Hug, Five, Tag, Boo, Secret, Quarrel, Cookie, Rps, Pair, Lean }
/// Something they do together. Who began, when they stood where they should, and how far it has got.
struct Tale { what: What, lead: usize, from: f32, at: Option<f32>, step: u8, dice: [f32; 2] }
/// A game is in front and gets the whole PC: which window that is, when to look for it again, how often it wasn't there any more,
/// how often it has looked, and for how many reminders it rang.
#[derive(Clone, Copy)]
struct Behind { win: isize, look: f32, gone: u8, round: u32, rang: usize }
pub struct App {
    pub keep: Keep,
    pub main: HWND,
    pub pals: Vec<Pal>,
    pub words: Words,
    born: Instant,
    pub now: f32,
    rnd: u32,
    beat: Beat,
    beats: u32,
    /// How many beats a second, and how far theirs still has to move to be on the music's.
    tempo: f32,
    nudge: f32,
    /// How often the screen shows a new picture, in a second.
    hz: f32,
    felt: f32,
    sensed: f32,
    files: u32,
    // Typing is when something was pressed while the mouse stayed where it was. Which key, it doesn't know.
    last_input: u32,
    last_mouse: (i32, i32),
    mouse_at: f32,
    keys: Vec<f32>,
    fast_at: f32,
    working: f32,
    idle: f32,
    busy: f32,
    sip: Option<f32>,
    eye_busy: f32,
    eye: Option<f32>,
    pub breathe: Option<f32>,
    /// When a focus timer ends.
    pub focus: Option<f32>,
    remind: Option<(String, f32)>,
    full: bool,
    /// The last window that filled the screen, and whether films are watched in it.
    front: isize, film: bool,
    behind: Option<Behind>,
    low: Option<u8>,
    pub today: days::Now,
    day: i32,
    hushed: f32,
    slept: Option<f32>,
    slow: f32,
    pub bed: bool,
    tale: Option<Tale>,
    next_tale: f32,
    lines: Vec<(f32, usize, String, f32)>,
    heard: [u32; 4],
    /// Since when you hum, when they last came because you sighed, and when they last said something while you talked.
    pub hums: Option<f32>, pub sighed: f32, chatted: f32, next_visit: f32, wants: Option<(What, f32)>,
    pub notes: crate::notes::Notes,
    noise_at: f32,
    touched: f32,
    jealous: f32,
    warmed: f32,
    inhale: Option<bool>,
    photo: f32,
    script: String,
    // What happened at this PC, and when they last reacted to each kind of it.
    feel: Feel,
    happen: Vec<Ev>,
    reacted: [f32; feel::KINDS.len()],
    any: f32,
    turn: usize,
    /// What they're dressed for: 1 is a game, 2 is art, 3 is code.
    guise: u8,
    /// Until when they dance, or are dressed up, only to show you.
    demo: f32, undress: f32,
    call_at: Option<f32>,
    /// Until when they leave you alone.
    pub rest: Option<f32>,
    pub play: Option<Play>,
    pub homes: Home,
    pub painted: Option<(f32, usize)>,
    pub snap: Option<f32>,
    meals: Vec<(f32, u8)>,
    bath: Option<f32>,
    tops: (f32, Vec<(f32, f32, f32)>),
    sky: i32,
}

thread_local!(pub static MOUSE: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((700.0, 700.0)) });
/// For tests: a file that says what's going on, instead of the real PC.
fn script() -> Option<String> {
    static FILE: std::sync::LazyLock<Option<std::ffi::OsString>> = std::sync::LazyLock::new(|| std::env::var_os("CH_SCRIPT"));
    thread_local!(static READ: std::cell::RefCell<Option<(Instant, String)>> = const { std::cell::RefCell::new(None) });
    let f = FILE.as_ref()?;
    // Reading it for every picture would cost more than they do.
    READ.with(|r| { let mut r = r.borrow_mut(); if r.as_ref().is_none_or(|v| v.0.elapsed().as_millis() > 250) { *r = std::fs::read_to_string(f).ok().map(|t| (Instant::now(), t)) } r.as_ref().map(|v| v.1.clone()) })
}
#[cfg(debug_assertions)]
fn times(t: f32) {
    thread_local!(static ALL: std::cell::RefCell<Vec<f32>> = const { std::cell::RefCell::new(vec![]) });
    let Some(f) = std::env::var_os("CH_TIMES") else { return };
    ALL.with(|a| { let mut a = a.borrow_mut(); a.push(t); if a.len() % 100 == 0 { let _ = std::fs::write(f, a.iter().map(|t| format!("{t:.5}\n")).collect::<String>()); } });
}
/// For tests: what happened, line by line.
pub fn note(_t: f32, _s: &str) {
    #[cfg(debug_assertions)]
    if let Some(f) = std::env::var_os("CH_LOG") { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(f) { let _ = writeln!(f, "{_t:.1} {_s}"); } }
}
/// Has the time of this reminder come? It begins with that, and one that doesn't is shown at once.
fn ripe(r: &str, at: i64) -> bool { r.split_once(' ').and_then(|v| v.0.parse::<i64>().ok()).is_none_or(|t| t <= at) }
/// Every how many seconds they move: with every picture of the screen, or every second or third one, so that all steps are as long.
fn step(hz: f32, want: f32) -> f32 { (hz / want).round().max(1.0) / hz }

impl Pal {
    pub fn new(girl: bool, win: HWND, x: f32, area: RECT, dpi: f32) -> Self {
        let y = area.bottom as f32;
        Pal { girl, win, px: Pixmap::new(1, 1).expect("a dot"), paper: None, x, y, vx: 0.0, vy: 0.0, floor: y, area, dpi, pose: Pose::default(), mood: Mood::Idle, since: 0.0, act: Some((Mood::Wave, 2.8)), queue: vec![], home: x, walk_to: x, speed: 74.0, chase: 0.0, held: None, shaken: (0.0, 0, 0.0), moved: Instant::now(), perch: None, cling: 0.0, trip: None, mad: false, sulk: None, hearts: 0.0, low: 0.0, away: 0.999, specks: vec![], speck_at: 0.0, say: None, say_a: 0.0, board: None, fidget: if girl { 6.0 } else { 9.5 }, blink: 2.0, stroke: 0.0, stroke_at: 0.0, quick: 0.0, mouse_x: 0.0, loved: (-999.0, 0), drawn: vec![], shown: false, stage: Stage::Free, leaps: None, tumbles: false, moves: false, aim: 0.0, food: 0, arg: 0.0, feels: None, under: None, hang: None, trek: None, tour: false, snap: false, rode: -99.0 }
    }
    pub fn scale(&self, size: i32) -> f32 { size as f32 / 100.0 * self.dpi }
    pub fn start(&mut self, m: Mood, now: f32, long: f32) { self.act = Some((m, now + long)); self.mood = m; self.since = now; self.moves = false }
    pub fn then(&mut self, m: Mood, long: f32) { self.queue.push((m, long)) }
    pub fn keep(&mut self, m: Mood, now: f32) { self.keep_on(m, now) }
    pub fn quiet(&mut self) { self.act = None; self.queue.clear(); self.moves = false; self.aim = 0.0 }
    pub fn area(&self) -> RECT { self.area }
    pub fn floor(&self) -> f32 { self.floor }
    pub fn for_long(&self, now: f32) -> f32 { now - self.since }
    pub fn face(&mut self, way: f32) { self.aim = way }
    /// To there, and it may have something in its hands.
    pub fn go_to(&mut self, x: f32, speed: f32, now: f32) { self.go(x, speed, now) }
    pub fn walk_on(&mut self, x: f32) { self.walk_to = x }
    /// After something that moves away: faster if it gets further, never slower.
    pub fn hasten(&mut self, x: f32, speed: f32) { self.walk_to = x; self.speed = self.speed.max(speed) }
    pub fn carry_to(&mut self, x: f32, speed: f32, now: f32) { if self.hang.is_some() { return } self.start(Mood::Carry, now, 30.0); self.walk_to = x; self.speed = speed; self.moves = true }
    pub fn walks(&self) -> bool { self.act.is_some_and(|a| matches!(a.0, Mood::Walk | Mood::Run | Mood::Bag | Mood::Slide) || a.0 == Mood::Carry && self.moves) }
    pub fn slide_to(&mut self, x: f32, most: f32) { self.x += (x - self.x).clamp(-most, most) }
    pub fn act_is_game(&self) -> bool { self.act.is_some_and(|a| matches!(a.0, Mood::Carry | Mood::Shoot | Mood::Block | Mood::Ready | Mood::Fish | Mood::Pull | Mood::Zip | Mood::Walk | Mood::Run)) }
    /// Up in the air by itself.
    pub fn leap(&mut self, vx: f32, vy: f32, m: Mood, now: f32) { if self.perch.is_some() || self.hang.is_some() || self.held.is_some() || self.flies() { return } self.start(m, now, 3.0); self.leaps = Some(m); (self.vx, self.vy) = (vx, vy); self.y -= 1.0 }
    pub fn leaping(&self) -> bool { self.leaps.is_some() && self.flies() }
    pub fn tumble(&mut self, vx: f32, vy: f32) { if self.perch.is_some() { return } self.hang = None; self.quiet(); self.leaps = None; self.tumbles = true; self.shaken.1 = 6; (self.vx, self.vy) = (vx, vy); self.y -= 1.0 }
    pub fn hop_down(&mut self, x: f32) { self.trip = Some(Spot::Floor(x)) }
    /// Through a hole to another screen.
    pub fn come_to(&mut self, x: f32, y: f32) { self.quiet(); if let Some(t) = self.trek.take() { self.home = t.back } self.trip = Some(Spot::Screen(x, y)) }
    pub fn travels(&self) -> bool { self.trip.is_some() || self.away > 0.02 }
    pub fn is_away(&self) -> bool { self.away >= 1.0 }
    // For hiding and for holes.
    pub fn free_again(&mut self) { self.stage = Stage::Free; self.leaps = None }
    pub fn lurks(&self) -> bool { matches!(self.stage, Stage::Lurk(..)) }
    pub fn vanish(&mut self, _now: bool) { self.quiet(); self.perch = None; self.hang = None; self.stage = Stage::Hidden(f32::MAX) }
    pub fn hidden_for(&mut self, now: f32) -> f32 { match self.stage { Stage::Hidden(t) if self.away >= 1.0 => { if t == f32::MAX { self.stage = Stage::Hidden(now); return 0.0 } now - t } Stage::Free => { self.vanish(true); 0.0 } _ => 0.0 } }
    pub fn pop_up(&mut self, x: f32, now: f32, long: f32) { self.x = x; self.y = self.floor; self.stage = Stage::Pop(now, now + long); self.start(if (now * 3.0) as i32 % 2 == 0 { Mood::Wave } else { Mood::Giggle }, now, long + 1.0) }
    pub fn popped(&self, now: f32) -> bool { matches!(self.stage, Stage::Pop(_, z) if now < z) && self.mood != Mood::Dizzy && self.away < 0.8 }
    pub fn bonk(&mut self, now: f32) { self.start(Mood::Dizzy, now, 1.0); self.stage = Stage::Pop(now - 0.2, now + 0.42) }
    pub fn lurk(&mut self, w: Option<HWND>, x: f32, top: f32) { self.x = x; self.stage = Stage::Lurk(w, top); self.away = 0.6; self.drawn.clear() }
    pub fn drop_from_here(&mut self) { self.y = self.y.min(self.floor); self.tumbles = true; self.shaken.1 = 0 }
    pub fn picture(&self, look: Look) -> (Look, Pose, &[Speck]) { let mut o = self.pose; if self.away > 0.0 { o.sink = 0.0; o.hole = 0.0 } (look, o, &self.specks) }
    /// Over to another screen, however far that is: without running, and without giving up on the way.
    fn wander(&mut self, to: f32, now: f32, s: f32) { let far = (to - self.x).abs() / s; let speed = (far / 20.0).clamp(120.0, 420.0); self.go(to, speed, now); self.act = Some((if speed > 150.0 { Mood::Run } else { Mood::Walk }, now + far / speed + 8.0)); self.tour = true }
    /// The same as before goes on instead of beginning again.
    fn keep_on(&mut self, m: Mood, now: f32) { if self.act.map(|a| a.0) == Some(m) { self.act = Some((m, now + 0.4)) } else { self.start(m, now, 0.4) } }
    pub fn speak(&mut self, t: &str, now: f32, long: f32) { self.say = Some((t.into(), now + long)); note(now, &format!("{} says {t}", if self.girl { "holly" } else { "chuck" })) }
    fn go(&mut self, to: f32, speed: f32, now: f32) { if self.hang.is_some() { return } self.walk_to = to; self.speed = speed; self.start(if speed > 150.0 { Mood::Run } else { Mood::Walk }, now, 30.0) }
    fn throw(&mut self, what: Bit, n: usize, peak: f32) { for i in 0..n { let a = i as f32 / n as f32 * std::f32::consts::TAU; self.specks.push(Speck { what, x: 40.0 * a.cos(), y: peak + 50.0 + 30.0 * a.sin(), vx: 130.0 * a.cos(), vy: 110.0 * a.sin() - 30.0, age: 0.0, life: 0.8, size: 0.9, turn: a * 40.0 }) } }
    /// From its window, or your hand.
    /// Back to where it lives, out of a hole, wherever it is now.
    pub fn drop_in(&mut self) { if self.hang.take().is_none() { return } self.quiet(); self.trip = None; (self.x, self.y) = (self.home, self.floor); self.away = 0.99; self.snap = true }
    /// The same, if it went to that edge by itself. Where you put it, it stays.
    fn end_peek(&mut self) { if matches!(self.trip, Some(Spot::Edge(_, _, t)) if t < 1.0e8) { self.trip = None; self.away = 0.0; self.drawn.clear() } if self.hang.as_ref().is_some_and(|h| h.until < 1.0e8) { self.drop_in() } }
    /// How many letters it says now.
    pub fn says(&self) -> usize { self.say.as_ref().map_or(0, |s| s.0.chars().count()) }
    pub fn room(&self) -> f32 { self.pose.room() }
    fn on_edge(&self) -> bool { self.perch.is_some() || self.hang.is_some() }
    fn fall(&mut self, mad: bool) { self.perch = None; self.mad = mad; self.act = None; self.queue.clear() }
    /// Until it has really landed: the last bit of a bounce can end less than a dot above the floor.
    fn flies(&self) -> bool { self.stage == Stage::Free && self.held.is_none() && self.perch.is_none() && self.hang.is_none() && !self.tour && (self.y < self.floor - 1.0 || self.vy != 0.0) }
    pub fn touch_off(&mut self) { self.drawn.clear() }
    /// Gone at once, without a hole and without keeping its picture.
    fn vanish_now(&mut self) {
        self.quiet();
        self.free_again();
        (self.say, self.say_a, self.board, self.tour, self.cling, self.chase) = (None, 0.0, None, false, 0.0, 0.0);
        self.specks.clear();
        self.drawn.clear();
        self.away = 1.0;
        if self.shown { self.shown = false; let _ = unsafe { ShowWindow(self.win, SW_HIDE) }; }
        (self.px, self.paper) = (Pixmap::new(1, 1).expect("a dot"), None);
    }
}
impl App {
    pub fn new(keep: Keep, main: HWND, mut pals: Vec<Pal>) -> Self {
        for p in &mut pals { let (side, at) = if p.girl { (keep.h_side, keep.h_at) } else { (keep.c_side, keep.c_at) }; if side > 0 { p.hang = Some(Hang { side: side as u8, at: at as f32, until: f32::INFINITY, duck: 0.0, next: 20.0 }); p.snap = true; p.act = None } }
        App { keep, main, pals, words: Words::new(), born: Instant::now(), now: 0.0, rnd: unsafe { GetTickCount() } | 1, beat: Beat::default(), beats: 0, tempo: 1.95, nudge: 0.0, hz: desk::refresh(), felt: 0.0, sensed: 0.0, files: 0, last_input: 0, last_mouse: (0, 0), mouse_at: 0.0, keys: vec![], fast_at: -999.0, working: -99.0, idle: 0.0, busy: 0.0, sip: None, eye_busy: 0.0, eye: None, breathe: None, focus: None, remind: None, full: false, front: 0, film: false, behind: None, low: None, today: days::now(), day: 0, hushed: -9999.0, slept: None, slow: 0.0, bed: false, tale: None, next_tale: 25.0, lines: vec![], heard: [0; 4], hums: None, sighed: -999.0, chatted: 0.0, next_visit: 900.0, wants: None, notes: Default::default(), noise_at: -99.0, touched: 0.0, jealous: -999.0, warmed: -9.0, inhale: None, photo: -99.0, script: String::new(), feel: Feel::default(), happen: vec![], reacted: [-999.0; feel::KINDS.len()], any: -9.0, turn: 0, guise: 0, demo: 0.0, undress: 0.0, call_at: None, rest: None, play: None, homes: Home::default(), painted: None, snap: None, meals: vec![], bath: None, tops: (-9.0, vec![]), sky: 0 }
    }
    pub fn dice(&mut self) -> f32 { self.rnd ^= self.rnd << 13; self.rnd ^= self.rnd >> 17; self.rnd ^= self.rnd << 5; (self.rnd >> 8) as f32 / (1u32 << 24) as f32 }
    pub fn here_i(&self, i: usize) -> bool { match self.keep.who { 1 => i == 0, 2 => i == 1, _ => true } }
    pub fn clock(&self) -> f32 { self.born.elapsed().as_secs_f32() }
    pub fn beat(&self) -> Beat { self.beat }
    pub fn name(&self, i: usize) -> String { if i == 0 { self.keep.holly.clone() } else { self.keep.chuck.clone() } }
    pub fn asleep_or_full(&self) -> bool { self.bed || self.full }
    pub fn panel_window(&self) -> HWND { HWND::default() }
    pub fn end_tale(&mut self) { self.tale = None; self.lines.clear(); for p in &mut self.pals { p.queue.clear() } }
    pub fn next_tale_in(&mut self, s: f32) { self.next_tale = self.now + s }
    pub fn walk_home(&mut self, now: f32) { for i in 0..2 { let home = self.home(i); let p = &mut self.pals[i]; if p.perch.is_none() && p.held.is_none() && p.sulk.is_none() && (home - p.x).abs() > 40.0 { if home < p.area.left as f32 || home > p.area.right as f32 { let y = p.floor - 20.0; p.come_to(home, y) } else { p.go(home, 200.0, now) } } } }
    pub fn mouse(&self) -> (f32, f32) { if desk::hidden_test() { return MOUSE.with(|m| m.get()) } let mut p = POINT::default(); let _ = unsafe { GetCursorPos(&mut p) }; (p.x as f32, p.y as f32) }
    /// Near its place in a game: it walks there if it isn't.
    pub fn stand(&mut self, i: usize, x: f32, now: f32, s: f32) { if !self.here_i(i) { return } let (a, z) = (self.pals[i].area.left as f32 + 80.0 * s, self.pals[i].area.right as f32 - 80.0 * s); let x = x.clamp(a, z.max(a)); let p = &mut self.pals[i]; if (p.x - x).abs() > 46.0 * s && !p.walks() && p.act.is_none_or(|a| matches!(a.0, Mood::Ready | Mood::Zip)) && !p.flies() { let fast = ((p.x - x).abs() / s / 2.2).clamp(250.0, 760.0); p.go(x, fast, now) } }
    pub fn climb_now(&mut self, i: usize) { self.climb(i) }
    /// The upper edges of your windows that can be seen: from where to where, and how high.
    pub fn window_tops(&mut self, now: f32) -> Vec<(f32, f32, f32)> {
        if now - self.tops.0 > 0.25 {
            let (all, area) = (desk::windows(), self.pals[0].area);
            let mut out = vec![];
            for (i, (_, r)) in all.iter().enumerate() {
                if r.top < area.top + 40 { continue }
                let mut parts = vec![(r.left as f32, r.right as f32)];
                for (_, q) in &all[..i] { if q.top <= r.top + 5 && q.bottom > r.top + 5 { parts = parts.into_iter().flat_map(|(a, z)| [(a, z.min(q.left as f32)), (a.max(q.right as f32), z)]).filter(|(a, z)| z - a > 4.0).collect() } }
                out.extend(parts.into_iter().map(|(a, z)| (a, z, r.top as f32)));
            }
            self.tops = (now, out);
        }
        self.tops.1.clone()
    }
    /// It feels like that for a while, and it knows why.
    pub fn feel_like(&mut self, i: usize, f: Feels, minutes: f32, why: &str) { let until = self.now + minutes * 60.0; self.pals[i].feels = Some((f, until, why.into())); note(self.now, &format!("{} feels {f:?} because {why}", if i == 0 { "holly" } else { "chuck" })) }
    /// After a game: you won or they did.
    pub fn like(&mut self, i: usize, you: bool, why: &str) { self.feel_like(i, if you { Feels::Sad } else { Feels::Proud }, 6.0, why) }
    fn here(&self, girl: bool) -> bool { !self.bed && match self.keep.who { 1 => girl, 2 => !girl, _ => true } }
    pub fn speaker(&self) -> usize { if self.keep.who == 2 { 1 } else { 0 } }
    pub fn look(&self, girl: bool) -> Look {
        let k = &self.keep;
        let (body, mouth, mut wear) = if girl { (k.h_body, k.h_mouth, k.h_wear) } else { (k.c_body, k.c_mouth, k.c_wear) };
        if k.fest == 1 { if let Some(hat) = match days::fest(self.today, k.birthday) { Some(Fest::Birthday | Fest::NewYear) => Some(PARTY), Some(Fest::Halloween) => Some(WITCH), Some(Fest::Christmas) => Some(SANTA), _ => None } { wear = wear & !(8 | 16 | 32) | hat as i32 } }
        let mut wear = wear as u32;
        if k.off & 1 << 18 == 0 { match self.guise { 1 => wear |= HEADSET, 2 if wear & HATS == 0 => wear |= BERET, 3 if wear & (3 | LOVELY) == 0 => wear |= 1, _ => {} } }
        if senses::CALL.load(Relaxed) && k.call == 1 { wear |= HEADSET }
        if self.sky == 1 && wear & (3 | LOVELY) == 0 && (9..17).contains(&self.today.hour) { wear |= 2 }
        if self.sky == 4 && wear & (4 | 64 | MEDAL) == 0 { wear |= 4 }
        Look { girl, body: body as usize, skin: k.colour(girl), mouth: mouth as usize, wear, own: k.own(girl) }
    }
    /// How it sounds, when you set it: also at night.
    pub fn sample(&mut self) { let i = self.speaker(); self.noise_at = self.now; note(self.now, "sample"); if self.keep.sound == 1 && !desk::hidden_test() { sound::play(Say::Giggle, self.pals[i].girl, self.keep.volume) } }
    pub fn loud(&mut self, what: Say, i: usize) {
        let (k, late) = (&self.keep, self.today.hour >= 23 || self.today.hour < 7);
        // Not over a call, a film or the night, and only a few over your music.
        if k.sound == 0 || self.full || senses::CALL.load(Relaxed) || k.night == 1 && late || self.beat.on && !matches!(what, Say::Chime | Say::Ouch | Say::Hmph | Say::Love | Say::Laugh | Say::Boing) { return }
        note(self.now, &format!("sound {what:?} {}", if self.pals[i].girl { "holly" } else { "chuck" }));
        self.noise_at = self.now;
        if !desk::hidden_test() { sound::play(what, self.pals[i].girl, k.volume) }
    }
    /// Later, if nothing else comes between.
    pub fn later(&mut self, wait: f32, i: usize, t: &str, long: f32) { let at = self.now + wait; self.lines.push((at, i, t.into(), long)) }
    pub fn closer(&mut self, n: i32) {
        let was = self.keep.level();
        self.keep.warm += n;
        if self.keep.level() > was {
            self.keep.save();
            let (now, i) = (self.now, self.speaker());
            for p in &mut self.pals { if p.sulk.is_none() { p.start(Mood::Cheer, now, 2.8) } }
            let new = GIFTS.iter().find(|g| g.2 == self.keep.level()).map(|g| g.0);
            self.pals[i].speak(&new.map_or("We’re even better friends now!".into(), |g| format!("Better friends! New: {}", g.to_lowercase())), now, 5.0);
            self.log_day("We became even better friends");
            self.homes.next_gift = now + 30.0;
            self.loud(Say::Tada, i);
        }
    }

    /// What's going on at this PC.
    fn sense(&mut self, dt: f32) {
        if let Some(s) = script() {
            let has = |k: &str| s.split_whitespace().any(|w| w == k);
            (self.beat.on, self.full, self.film, self.bed) = (has("music"), has("full"), has("movie"), has("bed"));
            self.working = if has("type") { self.now } else { -99.0 };
            self.idle = if has("idle") { 999.0 } else { 0.0 };
            self.low = has("low").then_some(9);
            senses::CALL.store(has("call"), Relaxed);
            if has("sip") { self.sip.get_or_insert(self.now); } else { self.sip = None }
            self.today = days::Now { hour: if has("late") { 0 } else { 14 }, m: if has("xmas") { 12 } else { 6 }, d: if has("xmas") { 24 } else { 10 }, ..self.today };
            if has("real") { self.today = days::now() }
            self.beat.loud = 0.6;
            self.sky = if has("rain") { 3 } else if has("snow") { 4 } else if has("sun") { 1 } else { 0 };
            self.beat.at += dt * 2.0;
            ear::TALK.store(has("talk"), Relaxed);
            ear::HUM.store(has("hum"), Relaxed);
            // Once each: something that you'd choose, or that would happen by chance.
            if s != self.script {
                for w in s.split_whitespace() { match w {
                    "laugh" => { ear::LAUGHS.fetch_add(1, Relaxed); }
                    "clap" => { ear::CLAPS.fetch_add(1, Relaxed); }
                    "shout" => { ear::SHOUTS.fetch_add(1, Relaxed); }
                    "sigh" => { ear::SIGHS.fetch_add(1, Relaxed); }
                    "visit" => { self.visit(0); }
                    "stick" => self.new_stick("Buy milk, eggs and a present for Mia"), "tick" => self.drop_stick(0, true), "habit" => self.tick_habit(0),
                    "peek1" => self.peek(0, 1), "peek2" => self.peek(0, 2), "peek3" => self.peek(0, 3),
                    "photo" => self.photo = self.now,
                    "ask" => self.ask(), "breathe" => self.breathe = Some(self.now), "focus" => self.focus = Some(self.now + 4.0), "eyes" => self.eye = Some(self.now), "climb" => self.climb(0), "chase" => { let now = self.now; self.pals[0].chase = now + 5.0; self.pals[0].go(700.0, 300.0, now) }
                    "hug" => self.tell(What::Hug, 0), "five" => self.tell(What::Five, 0), "tag" => self.tell(What::Tag, 0), "boo" => self.tell(What::Boo, 0), "secret" => self.tell(What::Secret, 0), "quarrel" => self.tell(What::Quarrel, 0), "cookie" => self.tell(What::Cookie, 0), "rps" => self.tell(What::Rps, 0), "pair" => self.tell(What::Pair, 0),
                    w => { if let Some(e) = w.strip_prefix("ev:").and_then(feel::named) { self.happen.push(e) } else if let Some(n) = w.strip_prefix("game:").and_then(|n| n.parse::<usize>().ok()) { self.begin(crate::play::GAMES[n].0) } else if let Some(n) = w.strip_prefix("feed:").and_then(|n| n.parse().ok()) { self.feed(n) } else if let Some(n) = w.strip_prefix("teach:").and_then(|n| n.parse().ok()) { self.teach(n) } else if let Some(n) = w.strip_prefix("own:").and_then(|n| n.parse().ok()) { self.own_way(n) } else if let Some((g, i)) = w.strip_prefix("show:").and_then(|n| n.split_once(':')) { if let Some(c) = g.parse::<usize>().ok().and_then(|g| crate::guide::GROUPS.get(g)).zip(i.parse::<usize>().ok()).and_then(|(g, i)| g.1.get(i)) { note(self.now, &format!("shows {}", c.name)); self.show_me(c.go) } } else { match w { "bath" => self.wash(), "paint" => self.paint_for_you(), "gift" => self.give_gift(), "snap" => self.take_photo(), "film" => self.film_them(), "rest" => self.leave_alone(), "stop" => self.stop(), _ => {} } } }
                } }
                self.script = s;
            }
        } else {
            // Often enough to notice typing, and no more often when they move faster.
            if self.now - self.felt >= 0.045 { unsafe {
                self.felt = self.now;
                let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
                let _ = GetLastInputInfo(&mut l);
                let mut p = POINT::default();
                let _ = GetCursorPos(&mut p);
                let down = |k: VIRTUAL_KEY| GetAsyncKeyState(k.0 as i32) < 0;
                let button = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].into_iter().any(down);
                if l.dwTime != self.last_input && (p.x, p.y) == self.last_mouse && !button { self.keys.push(self.now) }
                if (p.x, p.y) != self.last_mouse { self.mouse_at = self.now }
                self.last_input = l.dwTime;
                self.last_mouse = (p.x, p.y);
                self.idle = GetTickCount().wrapping_sub(l.dwTime) as f32 / 1000.0;
                // The only keys it knows: the ones that take a picture of the screen.
                if self.keep.pose == 1 && (down(VK_SNAPSHOT) || down(VK_LWIN) && down(VK_SHIFT) && down(VK_S)) && self.now - self.photo > 4.0 { self.photo = self.now }
                let (now, dpi) = (self.now, self.pals[0].dpi);
                self.feel.quick(now, now - self.sensed, p.x, dpi, &mut self.happen);
                self.sensed = now;
                self.keys.retain(|t| now - t < 7.0);
                if self.keys.len() > 9 { self.working = now }
            } }
            self.beat.on = senses::MUSIC.load(Relaxed) && self.keep.dance == 1;
            self.beat.loud += (senses::loud() - self.beat.loud) * (1.0 - (-dt * 12.0).exp());
            if self.beat.on {
                let some = self.nudge * (1.0 - (-dt * 7.0).exp());
                self.nudge -= some;
                self.beat.at += dt * self.tempo + some;
                let n = senses::BEATS.load(Relaxed);
                // On a beat that can be heard, theirs moves a little closer to it, and gets a little faster or slower. Never at once: that looks like a hitch.
                // Slow, ordinary or fast, and it doesn't change its mind at every beat.
                self.beat.kind = if self.tempo < 1.66 { -1 } else if self.tempo > 2.16 { 1 } else if (1.74..2.08).contains(&self.tempo) { 0 } else { self.beat.kind };
                if n != self.beats { self.beats = n; let off = self.beat.at.round() - self.beat.at; self.nudge = off * 0.4; self.tempo = (self.tempo + off * 0.05).clamp(1.4, 2.5) }
            } else if self.now < self.demo || self.tale.as_ref().is_some_and(|t| t.what == What::Pair) { self.beat.at += dt * 1.9; self.beat.loud = 0.5 }
            // Without a break, and with one: five minutes away is a break.
            if self.idle > 300.0 { (self.busy, self.eye_busy) = (0.0, 0.0) } else { self.busy += dt; self.eye_busy += dt }
        }
        if self.now >= self.slow { self.slow = self.now + 0.7; self.slowly() }
        let n = senses::FILES.load(Relaxed);
        if n != self.files {
            self.files = n;
            if self.keep.files == 1 && !self.full && !senses::CALL.load(Relaxed) { let (i, now) = (self.speaker(), self.now); self.pals[i].speak("Your file is here!", now, 3.2); self.cheer(3.0); self.loud(Say::Tada, i) }
        }
    }
    fn cheer(&mut self, long: f32) { let now = self.now; for p in &mut self.pals { if p.sulk.is_none() { p.start(Mood::Cheer, now, long) } } }
    /// What needs no hurry: a few times every three seconds.
    fn slowly(&mut self) {
        self.hz = desk::refresh();
        if update::waits() && self.spare() { let ok = update::install(); note(self.now, if ok { "a new version is put in" } else { "the new version didn't start" }) }
        self.beat.more = match self.keep.level() { 0 | 1 => 0, 2 => 1, 3 | 4 => 2, _ => 3 };
        senses::away(self.bed);
        senses::DANCING.store(self.pals.iter().any(|p| matches!(p.mood, Mood::Dance | Mood::Sing | Mood::Quiet)), Relaxed);
        for p in &mut self.pals { if p.tour { continue } let in_ = match p.hang.map(|h| h.side) { Some(1) => 60.0, Some(2) => -60.0, _ => 0.0 }; let (r, d) = work_area(p.x + in_, p.y - 20.0); p.area = r; p.dpi = d; p.floor = r.bottom as f32 }
        if script().is_some() { self.day = 1; return }
        let f = desk::full_screen();
        self.full = f.is_some();
        if let Some(w) = f { if w.0 as isize != self.front { (self.front, self.film) = (w.0 as isize, desk::program(w).is_some_and(|p| feel::film(&p))) } }
        let mut b = SYSTEM_POWER_STATUS::default();
        let ok = unsafe { GetSystemPowerStatus(&mut b) }.is_ok();
        let was = self.low;
        self.low = (ok && b.ACLineStatus == 0 && b.BatteryLifePercent <= 15).then_some(b.BatteryLifePercent);
        if was.is_some() && self.low.is_none() { let (i, now) = (self.speaker(), self.now); self.pals[i].speak("Yum, power!", now, 3.0); self.cheer(2.6) }
        self.today = days::now();
        self.day = days::count(self.today.y, self.today.m, self.today.d);
        if self.undress > 0.0 && self.now > self.undress { self.undress = 0.0; self.guise = self.feel.dress() }
        self.reminders();
        self.sky = sky::SKY.load(Relaxed);
        if !self.full && !self.bed { let now = self.now; self.feel.slowly(now, &mut self.happen) }
    }
    /// The first reminder whose time has come. If this PC was off then, or you were in a game, it comes afterwards.
    fn reminders(&mut self) {
        if self.remind.is_some() || self.hides() { return }
        let at = days::stamp(self.today);
        let all = Keep::list(&self.keep.remind);
        let Some(k) = all.iter().position(|r| ripe(r, at)) else { return };
        let text = all[k].split_once(' ').map_or(String::new(), |v| v.1.to_string());
        self.keep.remind = all.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, v)| v.as_str()).collect::<Vec<_>>().join("|");
        self.keep.save();
        if !text.is_empty() { note(self.now, &format!("reminder {text}")); self.remind = Some((text, self.now)); self.full = false; let i = self.speaker(); self.loud(Say::Chime, i) }
    }
    /// You're away for a moment and they have nothing to do for you: then nobody misses them for the seconds that a new version takes.
    fn spare(&self) -> bool {
        self.idle > 120.0 && !self.full && !self.bed && self.rest.is_none() && self.play.is_none() && self.focus.is_none() && self.breathe.is_none() && self.bath.is_none() && self.remind.is_none() && self.pals.iter().all(|p| p.held.is_none()) && !senses::CALL.load(Relaxed) && !crate::panel::is_open()
    }
    /// Something fills the screen, and it's not a film that they watch with you.
    fn hides(&self) -> bool { self.full && !(self.film && self.keep.film == 1) }
    pub fn behind(&self) -> bool { self.behind.is_some() }
    /// A game is in front, and everything belongs to it: they're gone at once, nothing is noticed, heard or drawn any more, and
    /// all that's left is one short question a second.
    fn sink(&mut self) {
        let now = self.now;
        self.behind = Some(Behind { win: self.front, look: now + 0.9, gone: 0, round: 0, rang: 0 });
        let played = self.play.is_some();
        self.stop();
        self.end_tale();
        (self.breathe, self.bath, self.snap) = (None, None, None);
        for i in 0..self.pals.len() {
            if self.pals[i].held.is_some() { self.drop(i) }
            let p = &mut self.pals[i];
            p.vanish_now();
            // Not where their own game left them.
            if played && p.perch.is_none() && p.hang.is_none() && p.trip.is_none() { let x = p.home; p.hop_down(x) }
        }
        self.homely(0.001, now);
        self.noting(now);
        senses::away(true);
        update::game(true);
        crate::show::listen(self);
        note(now, "behind a game");
        // The memory goes back to Windows as well, until they need it again.
        unsafe { let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); }
    }
    /// Is the game over? It has to be gone twice: something else can be in front for a moment.
    fn game_over(&mut self, t: f32) -> bool {
        let Some(mut b) = self.behind.filter(|b| t >= b.look) else { return false };
        (b.look, b.round) = (t + 0.9, b.round + 1);
        let there = if let Some(s) = script() { let has = |k: &str| s.split_whitespace().any(|w| w == k); has("full") && !(has("movie") && self.keep.film == 1) } else {
            let spots: Vec<(f32, f32)> = self.pals.iter().map(|p| (p.x, p.y)).collect();
            match desk::still_full(HWND(b.win as _), &spots) {
                Some(w) if w.0 as isize != b.win => { b.win = w.0 as isize; self.keep.film == 0 || !desk::program(w).is_some_and(|p| feel::film(&p)) }
                w => w.is_some(),
            }
        };
        b.gone = if there { 0 } else { b.gone + 1 };
        // A reminder rings on time, and what it says can be read afterwards.
        if b.round % 20 == 0 && !self.keep.remind.is_empty() {
            self.today = days::now();
            let at = days::stamp(self.today);
            let n = Keep::list(&self.keep.remind).iter().filter(|r| ripe(r, at)).count();
            if n > b.rang { self.full = false; let i = self.speaker(); self.loud(Say::Chime, i); self.full = true }
            b.rang = n;
        }
        self.behind = Some(b);
        b.gone > 1
    }
    /// The game is over: they come out of their holes, and everything is as you set it.
    fn rise(&mut self, t: f32) {
        self.behind = None;
        (self.now, self.felt, self.sensed, self.slow) = (t, 0.0, t, 0.0);
        // Another window can have the same number by now.
        (self.full, self.front, self.slept) = (false, 0, None);
        self.keys.clear();
        self.happen.clear();
        self.feel = self.feel.again();
        if let Some(r) = &mut self.remind { r.1 = t }
        self.next_tale = self.next_tale.max(t + 6.0);
        senses::away(self.bed);
        update::game(false);
        crate::show::listen(self);
        note(t, "the game is over");
    }
    /// You asked for them yourself.
    pub fn up(&mut self) { if self.behind.is_some() { let t = self.clock(); self.rise(t) } }
    /// What they both do now.
    fn mood(&mut self) -> Mood {
        // Cheeky ones stay up all night.
        let late = (self.today.hour >= 23 || self.today.hour < 5) && self.keep.lively < 2;
        let now = self.now;
        if self.rest.is_some_and(|t| now >= t) { self.rest = None; self.bed = false; let i = self.speaker(); self.pals[i].speak("We’re back!", now, 3.0) }
        if self.full { return Mood::Film }
        // Only for a moment: then they have a small headset on and go on as always, without a sound.
        if senses::CALL.load(Relaxed) && self.keep.call == 1 { let t = *self.call_at.get_or_insert(now); if now - t < 5.0 && self.play.is_none() { return Mood::Call } } else { self.call_at = None }
        if self.remind.as_ref().is_some_and(|r| now - r.1 > 900.0) { self.remind = None }
        if self.remind.is_some() { return Mood::Board }
        if self.low.is_some() { return Mood::Weak }
        if let Some(t) = self.breathe { if now - t < 60.0 { return Mood::Breathe } self.breathe = None; let i = self.speaker(); for p in &mut self.pals { p.start(Mood::Love, now, 2.4) } self.pals[i].speak("Better?", now, 3.0) }
        if let Some(t) = self.eye { if now - t < 20.0 { return Mood::Eyebreak } self.eye = None; self.eye_busy = 0.0; let i = self.speaker(); self.pals[i].speak("Peekaboo!", now, 2.4); for p in &mut self.pals { p.start(Mood::Hop, now, 1.2) } }
        if self.keep.eyes == 1 && self.eye_busy > EYES && self.idle < 60.0 { self.eye = Some(now); let i = self.speaker(); self.pals[i].speak("Look far away with us", now, 5.0); return Mood::Eyebreak }
        if script().is_none() {
            if self.keep.breaks == 1 && self.busy > WORK && self.sip.is_none() && self.idle < 60.0 { self.sip = Some(now); let i = self.speaker(); self.pals[i].speak("Sip time?", now, SIP) }
            if self.sip.is_some_and(|t| now - t > SIP) { self.sip = None; self.busy = WORK - AGAIN }
        }
        if self.sip.is_some() { return Mood::Sip }
        if self.play.is_some() || self.bath.is_some() { return if self.beat.on && self.bath.is_none() { Mood::Dance } else { Mood::Idle } }
        if let Some(end) = self.focus {
            if now < end { return Mood::Focus }
            self.focus = None;
            let i = self.speaker();
            self.pals[i].speak("Well done! Break time", now, 6.0);
            self.cheer(3.2);
            self.loud(Say::Tada, i);
        }
        if self.idle > 180.0 && !self.beat.on { return Mood::Sleep }
        if self.keep.hush == 1 && now - self.working < 9.0 { return Mood::Quiet }
        if self.beat.on { return Mood::Dance }
        if self.keep.cosy == 1 { return Mood::Cosy }
        if late { Mood::Late } else { Mood::Idle }
    }
    /// They're often the same picture, and then nothing has to happen. Seconds until they move again.
    pub fn pace(&self) -> f32 {
        if self.behind.is_some() { return 1.0 }
        // In their holes there's nothing to see, and a game or a film needs your PC more.
        if self.play.is_some() { return step(self.hz, if self.keep.saver == 1 { 40.0 } else { 60.0 }) }
        if self.pals.iter().all(|p| p.away >= 1.0 && p.trip.is_none()) { return if self.full { 0.2 } else { 0.1 } }
        let now = self.now;
        let most = if self.keep.saver == 1 { 30.0 } else { 60.0 };
        let want = self.pals.iter().map(|p| {
            if p.away >= 1.0 { return 10.0 }
            if p.held.is_some() || p.perch.is_some_and(|q| q.shake > 30.0 || q.slip > 0.0) { return most * 2.0 }
            let flying = p.flies();
            let calm = matches!(p.mood, Mood::Idle | Mood::Late | Mood::Quiet | Mood::Cosy | Mood::Call | Mood::Board | Mood::Weak | Mood::Film | Mood::Breathe | Mood::Eyebreak | Mood::Sulk | Mood::Nod | Mood::Focus | Mood::Look | Mood::Think | Mood::Sleep | Mood::Mope | Mood::Proud | Mood::Sit | Mood::Comfort | Mood::Zip);
            if !calm || flying || p.away > 0.0 || now - p.since < 0.8 || !(p.say_a == 0.0 || p.say_a == 1.0) { return most }
            // Its eyes follow your mouse.
            if p.mood == Mood::Sleep { 12.0 } else if !p.specks.is_empty() || now - self.mouse_at < 0.3 { 30.0 } else { 20.0 }
        }).fold(10.0, f32::max);
        step(self.hz, want)
    }

    pub fn tick(&mut self) {
        let t = self.born.elapsed().as_secs_f32();
        #[cfg(debug_assertions)]
        times(t);
        if self.behind.is_some() { if !self.game_over(t) { return } self.rise(t) }
        let dt = (t - self.now).clamp(0.001, 0.1);
        self.now = t;
        let now = t;
        self.sense(dt);
        if self.hides() { self.sink(); return }
        let base = self.mood();
        let who = self.speaker();
        // What they say when something begins. Not every time: only the gesture is enough.
        if base == Mood::Quiet && self.pals[who].mood != Mood::Quiet && self.pals[who].act.is_none() { if now - self.hushed > 600.0 { self.pals[who].speak("Shh, I’ll be quiet", now, 3.4) } self.hushed = now }
        if base == Mood::Sleep { if self.slept.is_none() { self.slept = Some(now); if self.both_free() { self.tell(What::Lean, 0) } } } else if let Some(s) = self.slept.take() { self.tale = None; for p in &mut self.pals { p.start(Mood::Wave, now, 2.6) } if now - s > 300.0 { self.pals[who].speak("Welcome back!", now, 3.4) } }
        let all = std::mem::take(&mut self.happen);
        for e in all { self.react(e, base, now) }
        if self.play.is_none() { self.first_things(base, now); self.hear(base, now) }
        self.together(base, now);
        self.games(dt);
        self.homely(dt, now);
        self.noting(now);
        if let Some((_, i)) = self.painted.filter(|p| now >= p.0) { self.painted = None; self.painting_done(i) }
        if self.snap.is_some_and(|t| now >= t) { self.snap = None; self.photo_now() }
        if self.bath.is_some_and(|t| now >= t) { self.bath = None; for p in &mut self.pals { p.start(Mood::Proud, now, 2.6) } self.pals[who].speak("So clean!", now, 3.0); self.loud(Say::Tada, who); for i in 0..2 { self.feel_like(i, Feels::Happy, 20.0, "you gave me a bath") } }
        for k in (0..self.lines.len()).rev() { if self.lines[k].0 <= now { let (_, i, t, long) = self.lines.remove(k); if !self.full && self.here(self.pals[i].girl) { self.pals[i].speak(&t, now, long) } } }
        if let Some(t) = self.breathe { let k = (now - t) % 10.0; let a = k < 4.0; if self.inhale != Some(a) { self.inhale = Some(a); self.pals[who].speak(if a { "Breathe in…" } else { "…and out" }, now, if a { 3.4 } else { 5.0 }) } } else { self.inhale = None }
        let mut mouse = POINT::default();
        let _ = unsafe { GetCursorPos(&mut mouse) };
        if desk::hidden_test() { let m = self.mouse(); mouse = POINT { x: m.0 as i32, y: m.1 as i32 } }
        let still = matches!(base, Mood::Idle | Mood::Late) && self.play.is_none() && self.bath.is_none();
        let sofa = self.homes.sofa_x;
        let all = if self.pals.iter().any(|p| p.perch.is_some_and(|q| now - q.looked > 0.5)) { Some(desk::windows()) } else { None };
        for i in 0..self.pals.len() {
            let girl = self.pals[i].girl;
            let gone = !self.here(girl) || self.full && self.keep.film == 0;
            // Small things of its own, now and then, when there's nothing else.
            if still && self.tale.is_none() && self.pals[i].act.is_none() && self.pals[i].held.is_none() && self.pals[i].sulk.is_none() && self.pals[i].trip.is_none() && now > self.pals[i].fidget && !gone { self.fidget(i, base == Mood::Late, now, mouse) }
            if let Stage::Lurk(w, top) = self.pals[i].stage {
                let up = BODIES[self.look(girl).body.min(BODIES.len() - 1)].brow() * self.pals[i].scale(self.keep.scale);
                match w.map(desk::seat) { Some(Seat::At(r)) => { let p = &mut self.pals[i]; p.y = r.top as f32 - up - 46.0 * p.dpi * self.keep.scale as f32 / 100.0; p.stage = Stage::Lurk(w, r.top as f32) } Some(_) => { self.pals[i].free_again(); self.pals[i].drop_from_here() } None => self.pals[i].y = top }
            }
            self.ride(i, now, dt, all.as_deref());
            self.at_edge(i, now, dt);
            let r = [self.dice(), self.dice(), self.dice(), self.dice()];
            let look = self.look(girl);
            let (size, beat, body) = (self.keep.scale, self.beat, look.body);
            let other = (self.pals[1 - i].x, self.here(!girl));
            let telling = self.tale.is_some();
            let speaks = i == who;
            let holds_note = still && !self.keep.note.trim().is_empty() && (i == 1 || self.keep.who == 1);
            let singing = base == Mood::Dance && self.keep.sing == 1 && ((beat.at / 32.0) as i32 + i as i32) % 3 == 1;
            let hears = matches!(base, Mood::Idle | Mood::Cosy | Mood::Late) && self.keep.mic == 1 && self.play.is_none();
            let nods = hears && ear::TALK.load(Relaxed);
            let hums = hears && self.keep.sway == 1 && self.hums.is_some();
            let tells = if base == Mood::Board { self.remind.as_ref().map(|r| r.0.clone()) } else { None };
            let lifts = still && self.notes.held_by(i);
            let p = &mut self.pals[i];
            let s = p.scale(size);
            // One thing after another. Last, if it was your fault, it hides.
            if p.act.is_some_and(|a| now >= a.1) {
                p.act = None;
                if !p.queue.is_empty() { let (m, long) = p.queue.remove(0); p.start(m, now, long); } else if p.mad && p.perch.is_none() && p.y >= p.floor { p.mad = false; if self.keep.grumpy == 1 { p.sulk = Some(now); p.hearts = 0.0; p.feels = Some((Feels::Grumpy, now + 600.0, "I fell off".into())); note(now, &format!("{} hides", if girl { "holly" } else { "chuck" })) } }
            }
            // Only what you do to it yourself comes before a call or your work.
            let calm = matches!(base, Mood::Quiet | Mood::Call | Mood::Film | Mood::Sleep | Mood::Sip | Mood::Weak | Mood::Board | Mood::Focus | Mood::Breathe | Mood::Eyebreak);
            if calm && !telling && p.act.is_some_and(|a| matches!(a.0, Mood::Wave | Mood::Look | Mood::Hop | Mood::Yawn | Mood::Walk | Mood::Run | Mood::Giggle)) { p.act = None }
            let flying = p.flies();
            let m = if p.held.is_some() { Mood::Held } else if flying { p.leaps.unwrap_or(Mood::Fly) } else if p.perch.is_some_and(|q| q.slips.is_some() || q.slip > 0.4) { Mood::Slip } else if p.cling > now { Mood::Cling } else if let Some(a) = p.act { a.0 } else if p.sulk.is_some() { Mood::Sulk } else if base == Mood::Board && !speaks { Mood::Nod } else if hums { Mood::Sway } else if holds_note && p.hang.is_none() { Mood::Board } else if lifts && p.hang.is_none() { Mood::Lift } else if nods { Mood::Nod } else if singing { Mood::Sing } else { base };
            if m != p.mood { p.mood = m; p.since = now }
            p.board = match m { Mood::Call => Some(("On a call".into(), true)), Mood::Board => Some((if base == Mood::Board { self.remind.as_ref().map_or(String::new(), |r| r.0.clone()) } else { self.keep.note.trim().to_string() }, false)), _ => p.board.take().filter(|_| p.pose.sign > 0.02) };
            // Upside down it can't hold up a sign, but it can say what's on it.
            if let (Some(t), true, None) = (&tells, speaks && p.hang.is_some(), &p.say) { p.say = Some((t.clone(), now + 6.0)) }
            // In or out of its hole, or through it to somewhere else.
            if gone && p.stage != Stage::Free { p.free_again() }
            let to = if (gone || p.trip.is_some() || matches!(p.stage, Stage::Hidden(_)) || p.hang.is_some_and(|h| now < h.duck)) && p.held.is_none() { 1.0 } else { 0.0 };
            p.away = if p.away < to { (p.away + dt / if p.trip.is_some() { 0.6 } else { 0.9 }).min(1.0) } else if p.away > to { (p.away - dt / 0.8).max(0.0) } else { to };
            if let Stage::Pop(a, z) = p.stage {
                p.away = if now < z { 1.0 - ((now - a) / 0.17).clamp(0.0, 1.0) } else { ((now - z) / 0.16).min(1.0) };
                if p.away >= 1.0 && now > z { p.stage = Stage::Hidden(now); p.act = None }
            }
            if p.away >= 1.0 {
                if let Some(t) = p.trip.take() {
                    match t {
                        Spot::On(w, dx, until) if matches!(desk::seat(w), Seat::At(_)) => { p.hang = None; p.perch = Some(Perch::on(w, dx, until, now)); if let Seat::At(r) = desk::seat(w) { (p.x, p.y) = (r.left as f32 + dx, r.top as f32) } }
                        Spot::Floor(x) => { p.snap = p.hang.is_some(); (p.perch, p.hang) = (None, None); (p.x, p.y) = (x, p.floor) }
                        Spot::Screen(x, y) => { p.snap = p.hang.is_some(); (p.perch, p.hang) = (None, None); let (r, d) = work_area(x, y); (p.area, p.dpi, p.floor) = (r, d, r.bottom as f32); (p.x, p.y) = (x, p.floor) }
                        Spot::Edge(side, at, until) => { p.perch = None; p.hang = Some(Hang { side, at, until, duck: 0.0, next: now + 6.0 }); p.snap = true; p.say = Some(("Peekaboo!".into(), now + 3.0)) }
                        _ => { (p.perch, p.hang) = (None, None); p.y = p.floor }
                    }
                    p.act = None;
                }
            }
            let low = if p.sulk.is_some() && p.held.is_none() && p.act.is_none() || matches!(p.stage, Stage::Lurk(None, _)) { 1.0 } else { 0.0 };
            p.low += (low - p.low) * (1.0 - (-dt * 5.0).exp());
            if p.low < 0.004 { p.low = 0.0 }
            // Falls until it stands on something, and comes back from the sides.
            let mut bang = None;
            if flying {
                p.vy += 3200.0 * p.dpi * dt;
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                let (a, z) = (p.area.left as f32 + 60.0 * s, p.area.right as f32 - 60.0 * s);
                if p.x < a || p.x > z { p.x = p.x.clamp(a, z); if p.vx.abs() > 200.0 * p.dpi { bang = Some(Say::Boing) } p.vx *= -0.6 }
                if p.y >= p.floor {
                    p.y = p.floor;
                    let hard = p.vy / p.dpi;
                    if hard > 1100.0 { p.y -= 2.0; p.vy *= -0.34; p.vx *= 0.7; bang = Some(Say::Boing) } else {
                        let far = p.vx.abs() > 150.0 * p.dpi || p.shaken.1 > 5;
                        (p.vx, p.vy) = (0.0, 0.0);
                        if p.leaps.is_none() && !p.tumbles { p.home = p.x }
                        p.queue.clear();
                        p.tumbles = false;
                        if p.leaps.take().is_some() { p.start(Mood::Land, now, 0.45) }
                        else if p.mad { p.start(Mood::Dizzy, now, 1.7); p.queue.push((Mood::Angry, 3.0)); bang = Some(Say::Ouch) }
                        else if far { p.start(Mood::Dizzy, now, 1.9); p.queue.push((Mood::Giggle, 1.8)); bang = Some(Say::Ouch) }
                        else if hard > 260.0 { p.start(Mood::Land, now, 1.1); bang = Some(Say::Pop) }
                        p.shaken.1 = 0;
                    }
                }
            } else if p.perch.is_none() && p.hang.is_none() && p.held.is_none() && !p.lurks() {
                // A step up or down between two screens, in the middle of walking.
                let most = if p.tour { 900.0 * p.dpi * dt } else { f32::MAX };
                p.y += (p.floor - p.y).clamp(-most, most);
                (p.vx, p.vy) = (0.0, 0.0)
            }
            // Where it faces: where it goes, or the other one.
            let moving = (matches!(m, Mood::Walk | Mood::Run | Mood::Bag | Mood::Slide) || m == Mood::Carry && p.moves) && p.hang.is_none();
            if !moving { p.tour = false }
            if p.act.is_none() { p.aim = 0.0 }
            let way = if moving { p.walk_to - p.x } else if p.aim != 0.0 { p.aim } else { other.0 - p.x };
            let way = if way < 0.0 { -1.0 } else { 1.0 };
            if moving {
                if p.chase > now { let (a, z) = (p.area.left as f32 + 90.0 * s, p.area.right as f32 - 90.0 * s); p.walk_to = (mouse.x as f32).clamp(a, z) }
                let step = p.speed * s * dt;
                let was = p.x;
                if (p.walk_to - p.x).abs() <= step { p.x = p.walk_to; if m == Mood::Bag { p.trip = Some(Spot::Floor(p.home)) } if m == Mood::Carry { p.moves = false } else { p.act = if p.queue.is_empty() { None } else { Some((m, now)) } } if p.chase > now { p.chase = 0.0; p.start(Mood::Hop, now, 1.2); bang = Some(Say::Giggle) } } else { p.x += step * way }
                if let Some(q) = &mut p.perch { q.dx += p.x - was }
                if p.tour && (p.x < p.area.left as f32 || p.x > p.area.right as f32) { let (r, d) = work_area(p.x, p.y - 40.0); (p.area, p.dpi, p.floor) = (r, d, r.bottom as f32) }
            }
            if m == Mood::Rewind && now - p.since < 1.0 && p.hang.is_none() { let (a, z) = (p.area.left as f32 + 60.0 * s, p.area.right as f32 - 60.0 * s); let to = (p.x - way * 62.0 * s * dt).clamp(a, z.max(a)); if let Some(q) = &mut p.perch { q.dx += to - p.x } p.x = to }
            let t = match m { Mood::Breathe => now - self.breathe.unwrap_or(now), _ => now - p.since };
            let mut to = pose(m, t, now, girl, body, beat, way);
            to.food = p.food;
            if m == Mood::Knob { to.level = p.arg }
            if m == Mood::Carry && moving { let w = now * 14.0; to.hop = 6.0 * w.sin().abs(); (to.lfx, to.lfy) = (14.0 * w.cos() * way, -14.0 * w.sin().max(0.0)); (to.rfx, to.rfy) = (-14.0 * w.cos() * way, -14.0 * (-w.sin()).max(0.0)) }
            if m == Mood::Carry && t < 0.05 { p.pose.hold = 1.0; p.pose.prop = Prop::Ball }
            if m == Mood::Idle && t > 1.0 { match p.feels.as_ref().map(|f| f.0) { Some(Feels::Sad) => { to.look_y = 0.5; to.lips = Mouth::Small; to.tall *= 0.98 } Some(Feels::Grumpy) => { to.lips = Mouth::Small; if now % 9.0 < 3.0 { to.eyes = Eyes::Cross } } Some(Feels::Happy | Feels::Proud) if now % 11.0 < 2.4 => to.eyes = Eyes::Happy, _ => {} } }
            // On the sofa, if there is one and it's near.
            let sits = p.perch.is_none() && !flying && !moving && p.away == 0.0 && p.stage == Stage::Free && sofa.is_some_and(|x| (x - p.x).abs() < 168.0 * s) && matches!(m, Mood::Cosy | Mood::Sleep | Mood::Film | Mood::Focus | Mood::Sit);
            if sits { let k = (now * 2.2 + if girl { 0.0 } else { 0.9 }).sin() * if m == Mood::Sleep { 0.0 } else { 1.0 }; act::seat(&mut to, m, body, k); to.hop = 84.0 }
            if base == Mood::Late && !matches!(m, Mood::Held | Mood::Fly) { to.cap = 1.0 }
            if beat.on && matches!(m, Mood::Love | Mood::Tickle | Mood::Wave | Mood::Cheer) { to.phones = 1.0 }
            if m == Mood::Sleep && telling { to.lean = 9.0 * way }
            // On an edge it sits, and its legs hang down and swing.
            let up_there = p.away == 0.0 && !matches!(m, Mood::Walk | Mood::Run | Mood::Hop | Mood::Scared | Mood::Flip | Mood::Stand | Mood::Slide | Mood::Bag | Mood::Slip);
            if let Some(q) = p.perch.filter(|_| up_there) {
                let k = (now * 2.3 + if girl { 0.0 } else { 0.9 }).sin() * if m == Mood::Sleep { 0.0 } else { 1.0 };
                act::seat(&mut to, m, body, k);
                if m == Mood::Cling {
                    // You move its window: it leans against that, its legs come after, and it's fun until it's too fast.
                    let (x, y) = ((q.v.0 / 1500.0).clamp(-1.0, 1.0), (q.v.1 / 1500.0).clamp(-1.0, 1.0));
                    to.lean = -20.0 * x;
                    (to.lfx, to.rfx) = (-22.0 * x + 5.0 * k, -22.0 * x - 5.0 * k);
                    (to.lfy, to.rfy) = (-16.0 * y.max(0.0) - 6.0 * x.abs(), -16.0 * y.max(0.0) - 6.0 * x.abs());
                    to.tall = 1.0 + 0.06 * y;
                    (to.eyes, to.lips, to.gape) = if q.shake > 1500.0 { (Eyes::Squeezed, Mouth::Wobble, 0.0) } else if q.shake > 260.0 { (Eyes::Happy, Mouth::Open, 0.8) } else { (Eyes::Wide, Mouth::Oh, 0.0) };
                }
            }
            // Its eyes go where your mouse goes.
            if matches!(m, Mood::Idle | Mood::Late | Mood::Quiet | Mood::Wave | Mood::Sip | Mood::Call | Mood::Love | Mood::Board | Mood::Fist) {
                let (dx, dy) = (mouse.x as f32 - p.x, mouse.y as f32 - (p.y - 150.0 * s));
                let far = dx.hypot(dy).max(1.0);
                let k = (far / (160.0 * s)).min(1.0) / far;
                (to.look_x, to.look_y) = (dx * k, dy * k);
            }
            // Last, because it changes nearly everything: at the edge of a screen it lies on its side, or hangs down.
            if let Some(h) = p.hang.filter(|_| p.held.is_none()) {
                act::hang(&mut to, m, h.side, body);
                to.edge = match h.side { 1 => p.area.left as f32 - p.x, 2 => p.area.right as f32 - p.x, _ => p.area.top as f32 - p.y } / s;
                let (z, c) = (-to.turn).to_radians().sin_cos();
                (to.look_x, to.look_y) = (to.look_x * c - to.look_y * z, to.look_x * z + to.look_y * c);
            }
            if p.sulk.is_some() && p.low > 0.5 {
                to.hearts = p.low * (1.0 + p.hearts);
                if p.hearts > 1.4 && m == Mood::Sulk { to.eyes = Eyes::Sad }
            }
            if now > p.blink { p.blink = now + 2.2 + 3.6 * r[0] }
            to.blink = if p.blink - now < 0.12 { 1.0 } else { 0.0 };
            let k = 1.0 - (-dt * if matches!(m, Mood::Dance | Mood::Sing | Mood::Tickle | Mood::Laugh | Mood::Hop | Mood::Cheer | Mood::Clap | Mood::Walk | Mood::Run | Mood::Land | Mood::Five | Mood::Fist | Mood::Scared | Mood::Fly | Mood::Toss | Mood::Catch | Mood::Spin | Mood::Flip | Mood::Shoot | Mood::Block | Mood::Kick | Mood::Carry | Mood::Blown | Mood::Shiver | Mood::Wag | Mood::Roar | Mood::Juggle | Mood::Cling | Mood::Slip) { 26.0 } else { 11.0 }).exp();
            let k = if std::mem::take(&mut p.snap) { 1.0 } else { k };
            p.pose.glide(&to, k);
            p.pose.blink = to.blink;
            // Turning all the way round and back would look odd.
            if matches!(m, Mood::Flip) { p.pose.turn = to.turn } else if p.pose.turn.abs() > 200.0 { p.pose.turn = 0.0 }
            if matches!(m, Mood::Juggle | Mood::Spin) { (p.pose.level, p.pose.wide) = (to.level, to.wide) }
            let q = ((p.away - 0.2) / 0.6).clamp(0.0, 1.0);
            let peek = p.low * BODIES[body].peek();
            p.pose.sink = (q * q * (3.0 - 2.0 * q)).max(peek);
            if p.hang.is_some() { p.low = 0.0 }
            p.pose.hole = (p.away / 0.2).min((1.0 - p.away) / 0.2).clamp(0.0, 1.0).max((p.low * 3.0).min(1.0) * (1.0 - p.away));
            // Hearts, notes and the rest.
            let peak = BODIES[body].peak();
            let mut puff = |what, every: f32, x: f32, y: f32, vx: f32, vy: f32, life: f32, size: f32| if now > p.speck_at { p.speck_at = now + every; p.specks.push(Speck { what, x, y, vx, vy, age: 0.0, life: life + r[3] * 0.4, size, turn: (r[2] - 0.5) * 40.0 }) };
            if p.away < 0.1 {
                match m {
                    Mood::Dance | Mood::Sing => puff(Bit::Note, 0.75, (r[0] - 0.5) * 220.0, peak + 10.0, (r[1] - 0.5) * 40.0, -52.0, 1.6, 1.15),
                    Mood::Love => puff(Bit::Heart, 0.24, (r[0] - 0.5) * 230.0, peak + 40.0 + r[2] * 60.0, (r[1] - 0.5) * 30.0, -60.0, 1.3, 0.7 + 0.5 * r[1]),
                    Mood::Hug => puff(Bit::Heart, 0.5, (r[0] - 0.5) * 160.0, peak + 14.0, (r[1] - 0.5) * 24.0, -50.0, 1.4, 0.7 + 0.4 * r[1]),
                    Mood::Sleep => puff(Bit::Zed, 1.5, 48.0, peak + 34.0, 15.0, -28.0, 2.7, 1.25),
                    Mood::Dizzy => puff(Bit::Star, 0.3, 90.0 * (now * 5.0).cos(), peak + 14.0 + 16.0 * (now * 5.0).sin(), 0.0, -8.0, 0.5, 0.75),
                    Mood::Amazed | Mood::Photo => puff(Bit::Star, 0.3, (r[0] - 0.5) * 260.0, peak + 30.0 + 60.0 * r[1], 0.0, -20.0, 0.7, 0.8),
                    Mood::Cheer | Mood::Cake => puff(Bit::Confetti((r[1] * 5.0) as u8), 0.05, (r[0] - 0.5) * 300.0, peak - 50.0, (r[2] - 0.5) * 60.0, 120.0, 1.5, 1.3),
                    Mood::Bath => puff(Bit::Bubble, 0.16, (r[0] - 0.5) * 230.0, -110.0 - 30.0 * r[2], (r[1] - 0.5) * 40.0, -58.0, 1.7, 0.5 + 0.8 * r[1]),
                    Mood::Blown => puff(Bit::Wind, 0.05, -170.0, -40.0 - 230.0 * r[0], 760.0, 0.0, 0.32, 0.8 + 0.5 * r[1]),
                    Mood::PowerUp => puff(Bit::Bolt, 0.16, (r[0] - 0.5) * 270.0, peak + 20.0 + 120.0 * r[1], 0.0, -40.0, 0.7, 0.9),
                    Mood::Toss if t > 0.5 && t < 0.9 => puff(Bit::Paper, 0.5, 90.0 * way, -210.0, 330.0 * way, -260.0, 0.75, 1.0),
                    Mood::Knock if t > 1.05 && t < 1.4 => puff(Bit::Cup, 0.6, 130.0, -100.0, 60.0, 190.0, 0.4, 1.0),
                    Mood::Rain => puff(Bit::Drop, 0.05, (r[0] - 0.5) * 320.0, peak - 90.0, -12.0, 620.0, 0.5, 0.9),
                    Mood::Shiver => puff(Bit::Flake, 0.13, (r[0] - 0.5) * 320.0, peak - 60.0, (r[1] - 0.5) * 40.0, 95.0, 2.6, 0.6 + 0.6 * r[2]),
                    Mood::Purr => puff(Bit::Heart, 0.9, 30.0, peak + 34.0, 10.0, -34.0, 1.5, 0.5),
                    Mood::Sway => puff(Bit::Note, 0.8, (r[0] - 0.5) * 240.0, peak + 6.0, (r[1] - 0.5) * 40.0, -46.0, 1.8, 1.0),
                    Mood::Near => puff(Bit::Heart, 0.28, (r[0] - 0.5) * 240.0, peak + 30.0 + r[2] * 60.0, (r[1] - 0.5) * 30.0, -52.0, 1.5, 0.7 + 0.5 * r[1]),
                    Mood::Water if t > 0.5 => puff(Bit::Drop, 0.05, 152.0 * way + (r[0] - 0.5) * 16.0, -84.0, 30.0 * way, 260.0, 0.3, 0.8),
                    Mood::Cosy => puff(Bit::Heart, 3.4, 40.0, peak + 30.0, 8.0, -26.0, 2.0, 0.6),
                    _ => {}
                }
            }
            for k in &mut p.specks { k.age += dt; k.x += k.vx * dt; k.y += k.vy * dt; if matches!(k.what, Bit::Confetti(_)) { k.turn += 220.0 * dt } }
            p.specks.retain(|k| k.age < k.life);
            if p.say.as_ref().is_some_and(|v| now >= v.1) { p.say_a -= dt * 7.0; if p.say_a <= 0.0 { p.say = None; p.say_a = 0.0 } } else if p.say.is_some() { p.say_a = (p.say_a + dt * 6.0).min(1.0) }
            if p.stroke_at + 0.7 < now { p.stroke = 0.0 }
            // It doesn't stay angry for ever.
            if p.feels.as_ref().is_some_and(|f| now > f.1) { p.feels = None }
            let over = p.sulk.is_some_and(|t| now - t > [150.0, 240.0, 330.0][self.keep.lively as usize]);
            if let Some(b) = bang { self.loud(b, i) }
            if over { self.forgive(i, "Hmm… okay") }
            self.draw(i, &look);
        }
    }

    /// Once a day, or on some days only.
    fn first_things(&mut self, base: Mood, now: f32) {
        if now < 5.0 || self.day == 0 || script().is_some() || !matches!(base, Mood::Idle | Mood::Dance | Mood::Cosy | Mood::Late) || self.tale.is_some() { return }
        let (who, t, day) = (self.speaker(), self.today, self.day);
        let fest = days::fest(t, self.keep.birthday).filter(|_| self.keep.fest == 1);
        if let Some(f) = fest.filter(|f| self.keep.fest_day != day && (*f == Fest::NewYear || t.hour >= 6)) {
            self.keep.fest_day = day;
            self.keep.note_day = day;
            self.keep.save();
            let words = match f { Fest::Birthday => "Happy birthday to you!", Fest::NewYear if t.m == 1 => "Happy New Year!", Fest::NewYear => "Last day of the year!", Fest::Valentine => "We love you!", Fest::Halloween => "Boo! Trick or treat?", Fest::Christmas => "Merry Christmas!" };
            self.pals[who].speak(words, now, 7.0);
            for p in &mut self.pals { p.start(match f { Fest::Birthday if !p.girl => Mood::Cake, Fest::Valentine => Mood::Love, _ => Mood::Cheer }, now, 6.0) }
            self.loud(Say::Tada, who);
            return;
        }
        if self.keep.note_day != day && t.hour >= 5 && base != Mood::Late {
            self.keep.note_day = day;
            self.keep.save();
            let k = self.words_now();
            if t.hour < 11 { self.pals[who].speak("Good morning!", now, 3.4); self.pals[who].start(Mood::Wave, now, 2.6); self.loud(Say::Hello, who); self.later(4.0, who, &k, 6.0) } else { self.pals[who].speak(&k, now, 6.0) }
            self.next_tale = self.next_tale.max(now + 14.0);
            return;
        }
        if self.keep.count_day != day && t.hour >= 5 && now > 20.0 {
            self.keep.count_day = day;
            self.keep.save();
            if let Some(l) = days::day(&self.keep.event_day, t).and_then(|d| days::until(&self.keep.event, d, t)) { let i = if self.keep.who == 0 { 1 } else { who }; self.pals[i].speak(&l, now, 7.0); self.pals[i].start(Mood::Hop, now, 1.76) }
            return;
        }
        if base == Mood::Late && self.keep.bed_day != day && now > 60.0 { self.keep.bed_day = day; self.keep.save(); self.pals[who].speak("Bedtime soon? Good night!", now, 5.0); self.pals[who].start(Mood::Yawn, now, 2.7); return }
        if t.week == 5 && t.hour >= 17 && self.keep.friday != day && base == Mood::Idle && self.both_free() { self.keep.friday = day; self.keep.save(); self.tell(What::Pair, 0); self.pals[who].speak("It’s Friday!", now, 4.0) }
    }
    /// Something kind: yours, if you wrote some.
    pub fn words_now(&mut self) -> String {
        let own = Keep::list(&self.keep.words);
        let (a, b) = (self.dice(), self.dice());
        if !own.is_empty() && a < 0.7 { own[((b * own.len() as f32) as usize).min(own.len() - 1)].clone() } else { KIND[((b * 12.0) as usize).min(11)].into() }
    }
    /// What the microphone and the keys told.
    fn hear(&mut self, base: Mood, now: f32) {
        let n = [ear::LAUGHS.load(Relaxed), ear::CLAPS.load(Relaxed), ear::SHOUTS.load(Relaxed), ear::SIGHS.load(Relaxed)];
        let was = std::mem::replace(&mut self.heard, n);
        let quiet = matches!(base, Mood::Film | Mood::Call | Mood::Sleep);
        // Their own voice comes out of your speakers too.
        if self.keep.mic == 1 && !quiet && now - self.noise_at > 2.5 {
            let both = |a: &mut App, m: Mood, long: f32| { a.tale = None; for p in &mut a.pals { if p.sulk.is_none() && p.held.is_none() { p.queue.clear(); p.start(m, now, long) } } };
            if n[0] != was[0] { both(self, Mood::Laugh, 3.0); let i = (self.dice() * 2.0) as usize % 2; let i = if self.keep.who == 0 { i } else { self.speaker() }; self.loud(Say::Laugh, i); note(now, "laughs with you") }
            else if n[1] != was[1] && !self.beat.on { both(self, Mood::Clap, 1.8) }
            else if n[2] != was[2] && !self.beat.on { both(self, Mood::Ears, 2.4) }
            else if n[3] != was[3] && !self.beat.on && self.keep.sigh == 1 && now - self.sighed > 120.0 { self.comfort() }
        }
        // You hum or sing, without any music. After a long one they clap.
        let hums = self.keep.mic == 1 && self.keep.sway == 1 && !quiet && !self.beat.on && ear::HUM.load(Relaxed);
        match (hums, self.hums) {
            (true, None) => { self.hums = Some(now); self.tale = None; note(now, "sways with you"); for p in &mut self.pals { if p.held.is_none() && p.sulk.is_none() { p.act = None } } }
            (false, Some(t)) => {
                self.hums = None;
                if now - t > 6.0 && !quiet && self.play.is_none() { for i in 0..2 { if self.free(i) || self.pals[i].hang.is_some() { self.pals[i].start(Mood::Clap, now, 2.2) } } let (i, d) = (self.speaker(), self.dice()); self.pals[i].speak(["That was beautiful!", "Encore!", "One more song?", "I love your voice"][(d * 4.0) as usize % 4], now, 3.0) }
            }
            _ => {}
        }
        // While you talk, a word from them now and then. Not a sound, that would be rude.
        if self.keep.mic == 1 && matches!(base, Mood::Idle | Mood::Cosy) && self.play.is_none() && ear::TALK.load(Relaxed) {
            if self.chatted == 0.0 { self.chatted = now + 6.0 + 10.0 * self.dice() }
            if now > self.chatted { self.chatted = now + 25.0 + 40.0 * self.dice(); let (i, d) = (self.speaker(), self.dice()); if self.pals[i].say.is_none() { self.pals[i].speak(["Mhm!", "Oh, really?", "I see", "Tell me more!", "No way!", "And then?"][(d * 6.0) as usize % 6], now, 2.0) } }
        }
        if self.photo > 0.0 && now - self.photo < 0.2 && !quiet { self.tale = None; for p in &mut self.pals { if p.sulk.is_none() && p.held.is_none() && p.act.map(|a| a.0) != Some(Mood::Photo) { p.start(Mood::Photo, now, 3.5) } } }
        if self.keys.len() > 95 && now - self.fast_at > 1200.0 { self.fast_at = now; let i = self.speaker(); if self.pals[i].sulk.is_none() { self.pals[i].start(Mood::Amazed, now, 2.6); self.pals[i].speak("Wow, so fast!", now, 3.0) } }
        if now - self.touched > 7200.0 { self.touched = now; if base == Mood::Idle && self.idle < 60.0 { let i = self.speaker(); self.pals[i].start(Mood::Lonely, now, 4.0); self.pals[i].speak("Miss you!", now, 4.0) } }
    }
    /// You sighed. One of them comes to you and gives you a hug, and the other one looks after you too.
    pub fn comfort(&mut self) {
        let now = self.now;
        self.sighed = now;
        self.end_tale();
        self.next_tale = now + 20.0;
        let (mx, _) = self.mouse();
        let Some(i) = (0..2).filter(|i| self.here_i(*i) && self.pals[*i].sulk.is_none() && self.pals[*i].held.is_none()).min_by(|a, b| (self.pals[*a].x - mx).abs().total_cmp(&(self.pals[*b].x - mx).abs())) else { return };
        note(now, "comes to hug you");
        let s = self.pals[i].scale(self.keep.scale);
        let d = self.dice();
        let p = &mut self.pals[i];
        let to = mx.clamp(p.area.left as f32 + 150.0 * s, p.area.right as f32 - 150.0 * s);
        let mut wait = 0.0;
        p.quiet();
        if p.on_edge() || (to - p.x).abs() < 60.0 * s { p.start(Mood::Near, now, 5.0) } else {
            let fast = ((to - p.x).abs() / s / 3.0).clamp(150.0, 600.0);
            wait = (to - p.x).abs() / s / fast;
            p.go(to, fast, now);
            p.queue = vec![(Mood::Near, 5.0)];
        }
        self.later(wait + 0.3, i, ["Come here, big hug!", "Long day? I’m here", "It’s going to be okay", "You’re doing so well", "I’ve got you"][(d * 5.0) as usize % 5], 4.4);
        let o = 1 - i;
        if self.free(o) { self.pals[o].start(Mood::Comfort, now, 5.0) }
        self.loud(Say::Love, i);
    }
    /// Through its hole to the edge of the screen, and there it looks in.
    pub fn peek(&mut self, i: usize, side: u8) {
        let (now, d, e) = (self.now, self.dice(), self.dice());
        let s = self.pals[i].scale(self.keep.scale);
        let p = &mut self.pals[i];
        let (a, z) = (p.area.top as f32 + 280.0 * s, p.area.bottom as f32 - 120.0 * s);
        let at = if side == 3 { p.area.left as f32 + (0.15 + 0.7 * d) * (p.area.right - p.area.left) as f32 } else { a + d * (z - a).max(0.0) };
        p.quiet();
        p.trip = Some(Spot::Edge(side, at, now + 26.0 + 30.0 * e));
        note(now, &format!("peeks {side}"));
    }
    /// Stays at its edge, and now and then it hides behind that for a moment.
    fn at_edge(&mut self, i: usize, now: f32, dt: f32) {
        let r = [self.dice(), self.dice(), self.dice()];
        let body = self.look(i == 0).body.min(BODIES.len() - 1);
        let s = self.pals[i].scale(self.keep.scale);
        let p = &mut self.pals[i];
        let Some(mut h) = p.hang else { return };
        let (l, z, t, b) = (p.area.left as f32, p.area.right as f32, p.area.top as f32, p.area.bottom as f32);
        let edge = act::hang(&mut Pose::default(), Mood::Idle, h.side, body);
        let to = match h.side {
            1 => (l - edge * s, h.at.clamp(t + 260.0 * s, b - 6.0 * s)),
            2 => (z - edge * s, h.at.clamp(t + 260.0 * s, b - 6.0 * s)),
            _ => (h.at.clamp(l + 130.0 * s, z - 130.0 * s), t - edge * s),
        };
        // Already there, or it comes the last bit by itself.
        let k = if p.snap { 1.0 } else { 1.0 - (-dt * 13.0).exp() };
        p.x += (to.0 - p.x) * k;
        p.y += (to.1 - p.y) * k;
        if (to.0 - p.x).hypot(to.1 - p.y) < 0.6 { (p.x, p.y) = to }
        (p.vx, p.vy) = (0.0, 0.0);
        if h.duck > 0.0 && now >= h.duck { h.duck = 0.0; if r[0] < 0.6 { p.start(if r[1] < 0.5 { Mood::Wave } else { Mood::Giggle }, now, 2.2); if r[2] < 0.5 { p.speak("Peekaboo!", now, 2.0) } } }
        if now > h.next { h.next = now + 9.0 + 16.0 * r[0]; if p.act.is_none() && p.say.is_none() && r[1] < 0.55 { h.duck = now + 1.7 + 1.4 * r[2] } }
        if now > h.until && p.trip.is_none() { p.trip = Some(Spot::Floor(p.home)) }
        p.hang = Some(h);
    }
    /// A walk over to your other screen, sometimes both of them. False if there's no other one.
    pub fn visit(&mut self, i: usize) -> bool {
        let (now, d, e, f) = (self.now, self.dice(), self.dice(), self.dice());
        if self.pals[i].hang.is_some() { return false }
        self.next_visit = now + 1500.0 + 2400.0 * e;
        let (area, all) = (self.pals[i].area, desk::screens());
        let near = desk::beside(&all, &area);
        let s = self.pals[i].scale(self.keep.scale);
        let until = now + 70.0 + 110.0 * d;
        let two = f < 0.5 && self.keep.who == 0 && self.both_free();
        let list: Vec<usize> = if two { vec![i, 1 - i] } else { vec![i] };
        if let Some((r, way)) = near.get((e * near.len() as f32) as usize % near.len().max(1)).copied() {
            let border = if way > 0.0 { r.left as f32 } else { r.right as f32 };
            for (n, i) in list.into_iter().enumerate() {
                let p = &mut self.pals[i];
                let to = (border + way * (260.0 + 480.0 * d + n as f32 * 250.0) * s).clamp(r.left as f32 + 120.0 * s, r.right as f32 - 120.0 * s);
                let back = p.trek.map_or(p.home, |t| t.back);
                p.trek = Some(Trek { back, until: until + n as f32 * 2.0 });
                p.home = to;
                p.wander(to, now, s);
                p.queue = vec![(Mood::Look, 3.0), (Mood::Wave, 2.2)];
            }
        } else if let Some(r) = all.iter().find(|r| **r != area) {
            // It's above or below, or further away: through a hole.
            let (x, y) = (r.left as f32 + (0.2 + 0.6 * d) * (r.right - r.left) as f32, r.bottom as f32 - 40.0);
            let p = &mut self.pals[i];
            let back = p.trek.map_or(p.home, |t| t.back);
            (p.trek, p.home, p.trip) = (Some(Trek { back, until }), x, Some(Spot::Screen(x, y)));
        } else { return false }
        self.next_tale = self.next_tale.max(now + 40.0);
        self.pals[i].speak(["Let’s see the other screen!", "I’ll be over there", "What’s over there?"][(e * 3.0) as usize % 3], now, 2.8);
        note(now, "visits the other screen");
        true
    }
    pub fn ask(&mut self) {
        let (now, i, d) = (self.now, self.speaker(), self.dice());
        for p in &mut self.pals { p.start(Mood::Think, now, 2.0); p.queue = vec![(Mood::Hop, 1.2)] }
        self.pals[i].speak("Hmm…", now, 1.8);
        self.later(2.0, i, ANSWERS[((d * 12.0) as usize).min(11)], 4.5);
    }
    fn fidget(&mut self, i: usize, late: bool, now: f32, mouse: POINT) {
        let (d, e, f) = (self.dice(), self.dice(), self.dice());
        let lively = self.keep.lively;
        self.pals[i].fidget = now + (7.0 + 14.0 * e) * [2.2, 1.0, 0.5][lively as usize];
        // Back to where it lives, after an errand.
        let (home, x) = (self.home(i), self.pals[i].x);
        if self.pals[i].hang.is_some() { if d < 0.5 && !late { self.pals[i].start([Mood::Wave, Mood::Look, Mood::Giggle, Mood::Love][(e * 4.0) as usize % 4], now, 2.4) } else if d < 0.62 { let t = self.words_now(); self.pals[i].speak(&t, now, 4.5) } return }
        if let Some(t) = self.pals[i].trek { if now > t.until { let s = self.pals[i].scale(self.keep.scale); let near = desk::beside(&desk::screens(), &self.pals[i].area).iter().any(|r| (r.0.left as f32..r.0.right as f32).contains(&t.back)); let p = &mut self.pals[i]; (p.trek, p.home) = (None, t.back); if near || (p.area.left as f32..p.area.right as f32).contains(&t.back) { p.wander(t.back, now, s) } else { p.trip = Some(Spot::Screen(t.back, p.floor)) } return } }
        else if self.keep.visit == 1 && now > self.next_visit && !late && lively > 0 && self.pals[i].perch.is_none() && self.visit(i) { return }
        if (home - x).abs() > 520.0 * self.pals[i].scale(self.keep.scale) && self.keep.walk == 1 { self.pals[i].go(home, 110.0, now); return }
        if let Some(q) = self.pals[i].perch { if now > q.until { self.pals[i].trip = Some(Spot::Floor(self.pals[i].home)); return } }
        let floor = self.pals[i].perch.is_none();
        if let Some(m) = match self.pals[i].feels.as_ref().map(|v| v.0) { Some(Feels::Sad) if e < 0.4 => Some(Mood::Mope), Some(Feels::Proud) if e < 0.3 => Some(Mood::Proud), Some(Feels::Grumpy) if e < 0.3 => Some(Mood::Angry), Some(Feels::Happy) if e < 0.25 => Some(Mood::Giggle), _ => None } { self.pals[i].start(m, now, 3.6); return }
        if e > 0.62 && !late { match self.sky { 3 | 5 => { self.pals[i].start(Mood::Rain, now, 9.0); if f < 0.3 { self.pals[i].speak("It’s raining outside", now, 3.0) } return } 4 => { self.pals[i].start(Mood::Shiver, now, 6.0); if f < 0.4 { self.pals[i].speak("Snow!", now, 2.4) } return } _ => {} } }
        if let Some(x) = self.homes.sofa_x.filter(|_| floor && d > 0.8) { let s = self.pals[i].scale(self.keep.scale); let to = x + if i == 0 { -82.0 } else { 82.0 } * s; if (self.pals[i].x - to).abs() > 30.0 * s { self.pals[i].go(to, 84.0, now) } else { self.pals[i].act = None } self.pals[i].queue = vec![(Mood::Sit, 16.0 + 24.0 * e)]; if self.pals[i].act.is_none() { self.pals[i].start(Mood::Sit, now, 30.0) } return }
        match (d * 19.0) as i32 {
            14 | 15 if !late => self.own_way(i),
            16 if !late => self.show_trick(i),
            17 if !late && f < 0.18 && self.keep.paints == 1 => self.paint_for_you(),
            18 if !late && f < 0.4 => { let m = [Mood::Juggle, Mood::Spin, Mood::Bow][(e * 3.0) as usize % 3]; if m != Mood::Juggle { self.pals[i].start(m, now, 1.7) } }
            0 | 1 if self.keep.walk == 1 => self.stroll(i, f, now),
            2 | 3 if !late => self.pals[i].start(Mood::Wave, now, 2.2),
            4 | 5 => self.pals[i].start(Mood::Look, now, 3.0),
            6 if !late => { self.pals[i].start(Mood::Hop, now, 1.76); self.loud(Say::Boing, i) }
            7 | 8 if late => { self.pals[i].start(Mood::Yawn, now, 2.7); self.loud(Say::Yawn, i) }
            9 if !late => { self.pals[i].start(Mood::Giggle, now, 1.9); self.loud(Say::Giggle, i) }
            10 if floor && self.keep.climb == 1 && lively > 0 && !late => self.climb(i),
            11 if floor && self.keep.chase == 1 && lively > 0 && !late && now - self.mouse_at < 2.0 => { let p = &mut self.pals[i]; if (mouse.x as f32) > p.area.left as f32 && (mouse.x as f32) < p.area.right as f32 { p.chase = now + 5.0; p.go(mouse.x as f32, 300.0, now) } }
            13 if floor && self.keep.peeks == 1 && lively > 0 && !late && f < 0.6 => self.peek(i, 1 + (e * 3.0) as u8 % 3),
            12 if f < 0.25 && !late => { let t = self.words_now(); self.pals[i].speak(&t, now, 4.5) }
            _ => {}
        }
    }
    /// A few steps to somewhere else, but not far from home, not through the other one and not off the edge.
    fn stroll(&mut self, i: usize, f: f32, now: f32) {
        let s = self.pals[i].scale(self.keep.scale);
        let (a, z) = self.room(i, 125.0 * s);
        let (x, home) = (self.pals[i].x, self.home(i));
        let mut to = (home + (f - 0.5) * 900.0 * s).clamp(a, z.max(a));
        let other = &self.pals[1 - i];
        if self.here(other.girl) && (other.y - self.pals[i].y).abs() < 40.0 * s { let gap = 225.0 * s; if other.x > x { to = to.min(other.x - gap) } else { to = to.max(other.x + gap) } }
        if (to - x).abs() < 40.0 * s || x < other.x && to > other.x || x > other.x && to < other.x || to < a || to > z { return }
        self.pals[i].go(to, 74.0, now);
    }
    /// From where to where it can walk: its screen, or the window it's on.
    fn room(&self, i: usize, edge: f32) -> (f32, f32) {
        let p = &self.pals[i];
        if let Some(Seat::At(r)) = p.perch.map(|q| desk::seat(q.win)) { return (r.left as f32 + edge * 0.7, r.right as f32 - edge * 0.7) }
        (p.area.left as f32 + edge, p.area.right as f32 - edge)
    }
    fn home(&self, i: usize) -> f32 { let p = &self.pals[i]; p.perch.map_or(p.home, |q| p.x - q.dx + q.home) }

    /// Down one hole and out of another, on top of the window you use. Sometimes the other one comes too.
    fn climb(&mut self, i: usize) {
        let all = desk::windows();
        let s = self.pals[i].scale(self.keep.scale);
        let (r1, r2, r3) = (self.dice(), self.dice(), self.dice());
        let now = self.now;
        let Some((w, r)) = all.first().copied() else { return };
        let (area, wide) = (work_area((r.left + r.right) as f32 / 2.0, r.top as f32 + 10.0).0, (r.right - r.left) as f32);
        if (r.top - area.top) as f32 <= 250.0 * s || wide < 420.0 * s { return }
        // Not over the buttons that close it.
        let dx = 110.0 * s + r1 * (wide - 420.0 * s).max(0.0);
        let until = now + 60.0 + 90.0 * r2;
        note(now, "climbs");
        self.pals[i].trip = Some(Spot::On(w, dx, until));
        let o = 1 - i;
        if r3 < 0.5 && self.free(o) && self.pals[o].perch.is_none() && dx + 260.0 * s < wide - 60.0 * s { self.pals[o].trip = Some(Spot::On(w, dx + 190.0 * s, until + 3.0)) }
    }
    /// Stays on its window, wherever that goes.
    fn ride(&mut self, i: usize, now: f32, dt: f32, all: Option<&[(HWND, RECT)]>) {
        let body = self.look(i == 0).body.min(BODIES.len() - 1);
        let s = self.pals[i].scale(self.keep.scale);
        let p = &mut self.pals[i];
        let Some(mut q) = p.perch else { return };
        let r = match desk::seat(q.win) {
            Seat::At(r) => r,
            // You closed it, or made it small.
            _ => { note(now, "its window is gone"); p.fall(true); p.vy = 0.0; self.loud(Say::Whee, i); self.other_laughs(i, now); return }
        };
        let (left, top, wide) = (r.left as f32, r.top as f32, (r.right - r.left) as f32);
        // No room above it any more: it fills the screen now.
        if ((r.top - p.area.top) as f32) < 150.0 * s && q.last.is_some_and(|l| top < l.1 - 4.0) { p.fall(false); p.speak("Whoa!", now, 1.6); return }
        q.dx = q.dx.clamp(30.0 * s, (wide - 30.0 * s).max(30.0 * s));
        let (x, y) = (left + q.dx, top);
        let went = q.last.map_or((0.0, 0.0), |l| ((x - l.0) / dt / p.dpi, (y - l.1) / dt / p.dpi));
        // Walking along it isn't being moved.
        let went = if p.walks() { (0.0, went.1) } else { went };
        let k = 1.0 - (-dt * 9.0).exp();
        q.v = (q.v.0 + (went.0 - q.v.0) * k, q.v.1 + (went.1 - q.v.1) * k);
        q.shake += (went.0.hypot(went.1) - q.shake) * k;
        q.last = Some((x, y));
        // You move its window: it holds on tight.
        let mut told = None;
        if q.shake > 90.0 {
            if p.cling <= now && p.act.is_none_or(|a| a.1 - now > 0.0) { p.act = None; p.queue.clear() }
            p.cling = now + 0.55;
            q.most = q.most.max(q.shake);
            if q.shake > 320.0 && now - p.rode > 9.0 { p.rode = now; told = Some(("Wheee!", 1.6)) }
        } else if p.cling <= now && q.most > 0.0 {
            if q.most > 1500.0 && q.slips.is_none() { told = Some((if (now * 10.0) as i32 % 2 == 0 { "Phew!" } else { "Again, again!" }, 2.0)); p.start(Mood::Giggle, now, 1.6) }
            q.most = 0.0;
        }
        // Too wild: it slips, and only its hands still hold on. When it's calm again it climbs back.
        q.wild = if q.shake > 2600.0 { q.wild + dt } else { 0.0 };
        if q.wild > 0.12 && q.slips.is_none() { q.slips = Some(now); told = Some(("Heeelp!", 1.8)); note(now, "slips") }
        if q.shake > 260.0 && q.slips.is_some() { q.slips = Some(now) }
        if q.slips.is_some_and(|t| now - t > 0.8) { q.slips = None; q.most = 0.0; p.cling = 0.0; p.start(Mood::Dizzy, now, 1.4); p.queue = vec![(Mood::Giggle, 1.4)]; told = Some(("Not so fast!", 2.2)) }
        q.slip += (if q.slips.is_some() { 1.0 } else { 0.0 } - q.slip) * (1.0 - (-dt * 10.0).exp());
        if q.slip < 0.01 { q.slip = 0.0 }
        // Its hands are as high as when it holds something up, and they're on the edge.
        (p.x, p.y) = (x, top + q.slip * (2.0 - BODIES[body].peak()) * s);
        if let Some(all) = all { q.looked = now; if desk::covered(all, q.win, p.x) { q.bad += 1 } else { q.bad = 0 } }
        p.perch = Some(q);
        // Something else is in front of it: it would sit on air.
        if q.bad > 2 { p.trip = Some(Spot::Floor(p.home)); p.perch = Some(Perch { bad: 0, ..q }) }
        if let Some((t, long)) = told { p.speak(t, now, long); if t.starts_with('W') || t.starts_with('H') { self.loud(Say::Whee, i) } }
    }
    fn other_laughs(&mut self, i: usize, now: f32) { let o = 1 - i; if self.here(self.pals[o].girl) && self.pals[o].act.is_none() && self.pals[o].perch.is_none() && self.pals[o].sulk.is_none() { self.pals[o].start(Mood::Scared, now, 1.2); self.pals[o].queue = vec![(Mood::Giggle, 1.8)] } }

    pub fn free(&self, i: usize) -> bool { let p = &self.pals[i]; self.here(p.girl) && p.held.is_none() && p.hang.is_none() && p.sulk.is_none() && p.trip.is_none() && !p.mad && p.away == 0.0 && (p.perch.is_some() || p.y >= p.floor - 1.0) && p.act.is_none_or(|a| matches!(a.0, Mood::Walk | Mood::Wave | Mood::Look | Mood::Love | Mood::Hop)) }
    /// Both are here, with nothing else to do, and on the same floor or window.
    fn both_free(&self) -> bool { self.free(0) && self.free(1) && match (self.pals[0].perch, self.pals[1].perch) { (None, None) => self.pals[0].floor == self.pals[1].floor, (Some(a), Some(b)) => a.win == b.win, _ => false } }
    /// They begin something together.
    pub fn tell(&mut self, what: What, lead: usize) {
        if !self.both_free() || what == What::Tag && self.pals[0].perch.is_some() { return }
        let now = self.now;
        let s = self.pals[lead].scale(self.keep.scale);
        let gap = s * match what { What::Hug => 126.0, What::Lean => 142.0, What::Secret => 168.0, What::Boo => 176.0, What::Cookie => 186.0, What::Five => 236.0, What::Quarrel | What::Rps => 216.0, What::Pair => 240.0, What::Tag => 0.0 };
        let l = if self.pals[0].x <= self.pals[1].x { 0 } else { 1 };
        let (a, z) = self.room(lead, 100.0 * s);
        if z - a < gap { return }
        let mid = ((self.pals[0].x + self.pals[1].x) / 2.0).clamp(a + gap / 2.0, z - gap / 2.0);
        let mut to = [0.0; 2];
        (to[l], to[1 - l]) = (mid - gap / 2.0, mid + gap / 2.0);
        // Only one comes, and quietly. If there's no room on that side they both move.
        if what == What::Boo { let o = 1 - lead; let x = self.pals[o].x; let mine = if l == lead { x - gap } else { x + gap }; if (a..=z).contains(&mine) { (to[lead], to[o]) = (mine, x) } }
        note(now, &format!("tale {what:?}"));
        for i in 0..2 {
            let p = &mut self.pals[i];
            p.queue.clear();
            p.chase = 0.0;
            let far = (to[i] - p.x).abs() / s;
            if what == What::Tag { p.act = None } else if far > 2.0 { p.go(to[i], if what == What::Boo { 95.0 } else if far > 350.0 { (far / 3.5).max(230.0) } else { 105.0 }, now) } else { p.act = None; p.walk_to = p.x }
        }
        let far = (self.pals[0].x - self.pals[1].x).abs() / s;
        if what == What::Hug && far > 1500.0 { self.pals[lead].speak("I missed you!", now, 3.0) }
        let dice = [self.dice(), self.dice()];
        self.tale = Some(Tale { what, lead, from: now, at: if what == What::Tag { Some(now) } else { None }, step: 0, dice });
    }
    fn done(&mut self, now: f32) {
        self.tale = None;
        let d = self.dice();
        self.next_tale = now + [240.0, 70.0, 24.0][self.keep.lively as usize] * (1.0 + 1.3 * d);
        let s = self.pals[0].scale(self.keep.scale);
        for i in 0..2 { let home = self.home(i); let p = &mut self.pals[i]; if p.sulk.is_none() && p.held.is_none() && (home - p.x).abs() > 60.0 * s { let far = (home - p.x).abs() / s; p.go(home, if far > 700.0 { 260.0 } else { 84.0 }, now); } }
    }
    fn together(&mut self, base: Mood, now: f32) {
        if let Some((w, t)) = self.wants { if self.both_free() { self.wants = None; self.tell(w, 0) } else if now - t > 6.0 { self.wants = None } }
        let Some(mut t) = self.tale.take() else {
            if now > self.next_tale && self.play.is_none() && self.bath.is_none() {
                self.next_tale = now + 6.0;
                if self.keep.play == 1 && matches!(base, Mood::Idle | Mood::Cosy | Mood::Late | Mood::Dance) && self.both_free() {
                    use What::*;
                    let all: &[What] = match base { Mood::Dance => &[Pair, Hug], Mood::Cosy => &[Hug, Cookie, Secret], Mood::Late => &[Hug, Secret], _ => &[Hug, Hug, Five, Tag, Tag, Boo, Secret, Quarrel, Cookie, Cookie, Rps, Rps, Pair] };
                    let (d, e) = (self.dice(), self.dice());
                    self.tell(all[((d * all.len() as f32) as usize).min(all.len() - 1)], if e < 0.5 { 0 } else { 1 });
                }
            }
            return;
        };
        let (a, b) = (t.lead, 1 - t.lead);
        let fine = if t.what == What::Lean { base == Mood::Sleep } else { matches!(base, Mood::Idle | Mood::Cosy | Mood::Late | Mood::Dance) };
        let there = |p: &Pal| p.held.is_none() && p.sulk.is_none() && p.trip.is_none() && !p.mad;
        if !fine || !there(&self.pals[0]) || !there(&self.pals[1]) || !self.here(true) || !self.here(false) || self.pals[0].perch.is_some() != self.pals[1].perch.is_some() { for p in &mut self.pals { if p.held.is_none() && !p.mad { p.act = None } } self.next_tale = now + 40.0; return }
        let Some(at) = t.at else {
            if self.pals.iter().all(|p| (p.walk_to - p.x).abs() < 1.0) || now - t.from > 14.0 { t.at = Some(now) }
            self.tale = Some(t);
            return;
        };
        let k = now - at;
        // Once, when that moment comes.
        let mut first = |n: u8, from: f32| if t.step < n && k >= from { t.step = n; true } else { false };
        let mut over = false;
        macro_rules! both { ($x:expr, $y:expr) => {{ self.pals[a].keep_on($x, now); self.pals[b].keep_on($y, now); }} }
        let peak = BODIES[self.look(a == 0).body].peak();
        match t.what {
            What::Hug => { if first(1, 0.0) { self.loud(Say::Love, a) } both!(Mood::Hug, Mood::Hug); over = k > 4.2 }
            What::Five => { both!(Mood::Five, Mood::Five); if first(1, 0.48) { self.loud(Say::Pop, a); let w = if self.pals[b].x > self.pals[a].x { 1.0 } else { -1.0 }; self.pals[a].throw(Bit::Star, 6, peak); for s in &mut self.pals[a].specks { s.x += 100.0 * w } } over = k > 1.5 }
            What::Boo => {
                if k < 1.3 { both!(Mood::Boo, Mood::Scared) } else { both!(Mood::Giggle, Mood::Giggle) }
                if first(1, 0.0) { self.pals[a].speak("Boo!", now, 1.2); self.loud(Say::Boo, a) }
                if first(2, 1.3) { self.loud(Say::Giggle, b) }
                over = k > 3.2;
            }
            What::Secret => { if k < 3.0 { both!(Mood::Whisper, Mood::Listen) } else { both!(Mood::Giggle, Mood::Giggle) } if first(1, 0.1) { self.pals[a].speak("Psst… psst…", now, 2.4) } if first(2, 3.0) { self.loud(Say::Giggle, b) } over = k > 5.0 }
            What::Quarrel => {
                if k < 3.0 { both!(Mood::Angry, Mood::Angry) } else if k < 5.6 { both!(Mood::Sorry, Mood::Angry) } else if k < 7.2 { both!(Mood::Sorry, Mood::Love) } else { over = true }
                if first(1, 0.2) { self.pals[a].speak("Hmph!", now, 1.6); self.loud(Say::Hmph, a) }
                if first(2, 1.5) { self.pals[b].speak("Hmph!", now, 1.4); self.loud(Say::Hmph, b) }
                if first(3, 3.4) { self.pals[a].speak("Sorry…", now, 2.2) }
                if first(4, 5.6) { self.loud(Say::Love, b) }
                if over { for p in &mut self.pals { p.act = None } self.tale = None; self.tell(What::Hug, a); return }
            }
            What::Cookie => { both!(Mood::Eat, Mood::Eat); if first(1, 0.1) { self.pals[a].speak("Half for you", now, 2.4) } if first(2, 0.8) { self.loud(Say::Munch, a) } if first(3, 2.8) { self.loud(Say::Munch, b) } over = k > 5.0 }
            What::Rps => {
                let hand = |d: f32| ((d * 3.0) as usize).min(2);
                let (x, y) = (hand(t.dice[0]), hand(t.dice[1]));
                const HAND: [&str; 3] = ["Rock!", "Paper!", "Scissors!"];
                let wins = (3 + x - y) % 3;
                if k < 1.8 { both!(Mood::Fist, Mood::Fist) } else if k < 3.2 { both!(Mood::Wave, Mood::Wave) } else { match wins { 0 => { both!(Mood::Giggle, Mood::Giggle) } 1 => { both!(Mood::Cheer, Mood::Clap) } _ => { both!(Mood::Clap, Mood::Cheer) } } }
                if first(1, 1.8) { self.pals[a].speak(HAND[x], now, 1.6); self.pals[b].speak(HAND[y], now, 1.6); self.loud(Say::Pop, a) }
                if first(2, 3.5) { let w = if wins == 2 { b } else { a }; self.pals[w].speak(if wins == 0 { "The same!" } else { "I won!" }, now, 2.0); self.loud(Say::Giggle, w) }
                over = k > 5.6;
            }
            What::Pair => { both!(Mood::Dance, Mood::Dance); over = k > 9.0 }
            What::Lean => { for p in &mut self.pals { if matches!(p.act.map(|a| a.0), Some(Mood::Walk | Mood::Run)) { p.act = None } } if first(1, 4.0) { self.loud(Say::Snore, b) } }
            What::Tag => {
                let s = self.pals[a].scale(self.keep.scale);
                let (lo, hi) = self.room(a, 100.0 * s);
                let (xa, xb) = (self.pals[a].x, self.pals[b].x);
                let caught = t.step == 0 && k > 2.4 && (xa - xb).abs() < 120.0 * s || t.step == 0 && k > 9.0;
                if t.step == 0 && !caught {
                    // Away from the other one, and back past it at the end of the room.
                    let mid = self.home(a);
                    let (lo, hi) = (lo.max(mid - 900.0 * s), hi.min(mid + 900.0 * s));
                    let p = &mut self.pals[a];
                    if p.act.is_none() || k < 0.1 { let to = if k < 0.1 { if xa > xb { hi } else { lo } } else if (xa - lo).abs() < 60.0 * s { hi } else { lo }; p.go(to, 330.0, now) }
                    let q = &mut self.pals[b];
                    let to = xa.clamp(lo, hi);
                    if q.act.is_none() { if (to - xb).abs() > 30.0 * s { q.go(to, 270.0 + 16.0 * k, now) } } else { q.walk_to = to; q.speed = 270.0 + 16.0 * k }
                }
                if caught { t.step = 1; t.at = Some(now); self.pals[b].speak("Got you!", now, 2.0); self.loud(Say::Giggle, b) }
                else if t.step == 1 { both!(Mood::Giggle, Mood::Hop); over = k > 2.4 }
            }
        }
        if over { for p in &mut self.pals { p.act = None } self.done(now) } else { self.tale = Some(t) }
    }

    /// Something small happened. Not every time, unless you want that, and never twice at once.
    fn react(&mut self, e: Ev, base: Mood, now: f32) {
        let k = e.kind();
        if let Ev::Dress(d) = e { if self.guise != d { self.guise = d; if self.keep.off & 1 << k == 0 && d > 0 && self.keep.react > 0 { let i = self.speaker(); if self.free(i) && self.play.is_none() { self.pals[i].start(Mood::Proud, now, 2.2); self.pals[i].speak(["", "Let’s play!", "Art time!", "Code time!"][d as usize], now, 2.6) } } } return }
        if self.keep.off & 1 << k != 0 || self.keep.react == 0 || self.play.is_some() || self.bath.is_some() || matches!(base, Mood::Film | Mood::Focus | Mood::Breathe | Mood::Eyebreak | Mood::Board | Mood::Sip) { return }
        if base == Mood::Sleep && e != Ev::Unlock { return }
        let much = self.keep.react as f32 / 100.0;
        let big = matches!(e, Ev::Tidy | Ev::Bin | Ev::Usb | Ev::Phones | Ev::PowerIn | Ev::PowerOut | Ev::Offline | Ev::Online | Ev::Hot | Ev::Unlock | Ev::Mute | Ev::Song);
        // Turning the volume goes on and on, and the knob with it.
        if let Ev::Volume(v) = e { let mut on = false; for p in &mut self.pals { p.arg = v; if p.mood == Mood::Knob { p.act = Some((Mood::Knob, now + 1.3)); on = true } } if on { return } }
        let wait = match e { Ev::Copy | Ev::Paste => 2.0, Ev::Undo => 3.0, Ev::Erase => 25.0, Ev::Caps => 6.0, Ev::Scroll(_) => 6.0, Ev::Shake => 8.0, Ev::Open(_) => 9.0, Ev::Hot => 120.0, _ => 0.0 } + 26.0 * (1.0 - much) * if big { 0.0 } else { 1.0 };
        if now - self.reacted[k] < wait || !big && now - self.any < 0.4 + 9.0 * (1.0 - much).powi(2) { return }
        if !big && self.dice() > 0.35 + 0.8 * much { return }
        if self.tale.is_some() { if !big { return } self.tale = None; self.next_tale = now + 30.0 }
        let can = |a: &App, i: usize| a.free(i) || a.here(a.pals[i].girl) && a.pals[i].sulk.is_none() && a.pals[i].held.is_none() && a.pals[i].trip.is_none() && a.pals[i].away == 0.0 && !a.pals[i].flies() && a.pals[i].act.is_none_or(|v| matches!(v.0, Mood::Catch | Mood::Toss | Mood::Rewind | Mood::Giggle | Mood::Peek | Mood::Knob | Mood::Sit));
        self.turn += 1;
        let first = self.turn % 2;
        let Some(i) = [first, 1 - first].into_iter().find(|i| can(self, *i)) else { return };
        let both: Vec<usize> = (0..2).filter(|i| can(self, *i)).collect();
        (self.reacted[k], self.any) = (now, now);
        note(now, &format!("reacts {e:?}"));
        let talk = self.dice() < 0.35;
        let pick = |d: f32, all: &[&'static str]| all[((d * all.len() as f32) as usize).min(all.len() - 1)];
        let d = self.dice();
        let quiet = base == Mood::Quiet;
        match e {
            Ev::Copy => { self.pals[i].start(Mood::Catch, now, 2.0); if talk && !quiet { self.pals[i].speak(pick(d, &["Got it!", "I’ll hold it", "Safe with me"]), now, 1.8) } self.loud(Say::Pop, i) }
            Ev::Paste => { let i = both.iter().copied().find(|i| self.pals[*i].mood == Mood::Catch).unwrap_or(i); self.pals[i].start(Mood::Toss, now, 1.4); if talk && !quiet { self.pals[i].speak(pick(d, &["Here!", "Catch!", "There you go"]), now, 1.6) } self.loud(Say::Whee, i) }
            Ev::Undo => { self.pals[i].start(Mood::Rewind, now, 1.2); if talk && !quiet { self.pals[i].speak(pick(d, &["Back, back, back…", "Never happened!", "Rewind!"]), now, 1.6) } }
            Ev::Erase => { self.pals[i].start(Mood::Comfort, now, 3.0); self.pals[i].speak(pick(d, &["It’s okay", "Take your time", "Everybody makes mistakes", "You’ll find the words"]), now, 3.0) }
            Ev::Caps => { self.pals[i].start(Mood::Shout, now, 2.4); self.pals[i].speak(pick(d, &["WHY ARE WE SHOUTING?", "HELLOOO!", "I CAN HEAR YOU!"]), now, 2.6) }
            Ev::Volume(v) => { let p = &mut self.pals[i]; p.arg = v; p.pose.level = v; p.start(Mood::Knob, now, 1.6); if v > 0.97 { p.speak("Loud!", now, 1.4) } }
            Ev::Mute => { for i in both { self.pals[i].start(Mood::Zip, now, 2.8) } }
            Ev::Unmute => { self.pals[i].start(Mood::Hop, now, 1.2); self.pals[i].speak("La la laaa!", now, 1.8) }
            Ev::Song => { for i in both { self.pals[i].start(Mood::Spin, now, 1.7) } if talk { self.pals[i].speak(pick(d, &["Ooh, this one!", "I love this song", "New song, new move!"]), now, 2.0) } }
            Ev::Scroll(_) => { for i in both { self.pals[i].start(Mood::Blown, now, 1.2) } if talk { self.pals[i].speak(pick(d, &["Whoaaa!", "So windy!", "Slow down!"]), now, 1.6) } }
            Ev::Shake => { for i in both { self.pals[i].start(Mood::Dizzy, now, 2.0) } self.pals[i].speak(pick(d, &["I’m getting dizzy…", "Round and round…"]), now, 2.0) }
            Ev::Open(x) => { let way = if x < self.pals[i].x { -1.0 } else { 1.0 }; self.pals[i].start(Mood::Peek, now, 2.0); self.pals[i].face(way); if talk && !quiet { self.pals[i].speak(pick(d, &["What’s that?", "Ooh, let me see", "What are we doing?"]), now, 1.8) } }
            Ev::Tidy => { for i in both { self.pals[i].start(Mood::Sweep, now, 3.4) } self.pals[i].speak(pick(d, &["So tidy!", "Sweep, sweep!", "Much better"]), now, 2.8) }
            Ev::Bin => { let on = self.pals[i].on_edge(); let s = self.pals[i].scale(self.keep.scale); let p = &mut self.pals[i]; if on { p.start(Mood::Sweep, now, 2.6) } else { let to = if p.x > (p.area.left + p.area.right) as f32 / 2.0 { p.x + 260.0 * s } else { p.x - 260.0 * s }; let to = to.clamp(p.area.left as f32 + 60.0 * s, p.area.right as f32 - 60.0 * s); p.go(to, 74.0, now); p.start(Mood::Bag, now, 30.0) } self.pals[i].speak(pick(d, &["I’ll take it out", "Pfff, heavy!"]), now, 2.4) }
            Ev::Usb => { self.pals[i].start(Mood::Plug, now, 3.0); self.pals[i].speak("What’s on it?", now, 2.4) }
            Ev::Phones => { for i in both { self.pals[i].start(Mood::TryOn, now, 3.0) } self.pals[i].speak("Can I try them?", now, 2.4) }
            Ev::PowerIn => { for i in both { self.pals[i].start(Mood::PowerUp, now, 2.4) } self.pals[i].speak("Yum, power!", now, 2.6) }
            Ev::PowerOut => { for i in both { self.pals[i].start(Mood::Worry, now, 2.8) } self.pals[i].speak("Who pulled the plug?", now, 2.6) }
            Ev::Offline => { for n in both { self.pals[n].start(if n == i { Mood::Search } else { Mood::Worry }, now, 7.0) } self.pals[i].speak("Where’s the internet?", now, 4.0); self.log_day("The internet was gone") }
            Ev::Online => { self.cheer(2.4); self.pals[i].speak("It’s back!", now, 2.6); self.loud(Say::Tada, i) }
            Ev::Hot => { for i in both { self.pals[i].start(Mood::Hot, now, 5.0) } self.pals[i].speak("Phew, so much work!", now, 3.0) }
            Ev::Unlock => { let mid = (self.pals[0].x + self.pals[1].x) / 2.0; let s = self.pals[i].scale(self.keep.scale); for n in both { let p = &mut self.pals[n]; let to = mid + if n == 0 { -130.0 } else { 130.0 } * s; if !p.on_edge() && (p.x - to).abs() > 20.0 * s { p.go(to, 300.0, now); p.queue = vec![(Mood::Cheer, 1.4), (Mood::Wave, 2.4)] } else { p.start(Mood::Cheer, now, 1.4); p.queue = vec![(Mood::Wave, 2.4)] } } self.pals[i].speak(pick(d, &["You’re back!", "Welcome back!", "We missed you!"]), now, 3.2); self.loud(Say::Hello, i) }
            Ev::Toast(x) => { let way = if x < self.pals[i].x { -1.0 } else { 1.0 }; self.pals[i].start(Mood::Point, now, 2.2); self.pals[i].face(way); if !quiet { self.pals[i].speak("Look, a message!", now, 2.2) } }
            Ev::Dress(_) => {}
        }
    }
    /// What only this kind of animal does.
    pub fn own_way(&mut self, i: usize) {
        let (now, d, e) = (self.now, self.dice(), self.dice());
        let body = self.look(i == 0).body.min(BODIES.len() - 1);
        let s = self.pals[i].scale(self.keep.scale);
        let floor = !self.pals[i].on_edge();
        let o = 1 - i;
        let eat = |a: &mut App, f: u8, t: &str| { a.pals[i].food = f; a.pals[i].start(Mood::Munch, now, 3.6); a.pals[i].speak(t, now, 2.4); a.loud(Say::Munch, i) };
        match BODIES[body].kind() {
            Back::Cat if d < 0.5 => { self.pals[i].start(Mood::Purr, now, 4.5); self.pals[i].speak("Purrr…", now, 2.4) }
            Back::Cat => { self.pals[i].start(Mood::Knock, now, 2.6); self.later(1.7, i, "…oops", 1.8); if self.free(o) && self.pals[o].act.is_none() { self.pals[o].start(Mood::Scared, now + 1.5, 1.0); self.pals[o].act = None } }
            Back::Dog => { self.pals[i].start(Mood::Wag, now, 2.8); self.pals[i].speak("Woof!", now, 1.6); self.loud(Say::Woof, i) }
            Back::Bear => eat(self, 4, "Mmm, honey"),
            Back::Panda => eat(self, 6, "Crunch"),
            Back::Bunny if d < 0.4 => eat(self, 5, "Nom nom"),
            Back::Bunny | Back::Frog if floor => { let (a, z) = self.room(i, 160.0 * s); let to = self.pals[i].home + (e - 0.5) * 700.0 * s; let to = to.clamp(a, z.max(a)); let v = ((to - self.pals[i].x) * 1.6).clamp(-520.0 * s, 520.0 * s); self.pals[i].leap(v, -900.0 * s, Mood::Hop, now); if BODIES[body].kind() == Back::Frog { self.pals[i].speak("Ribbit!", now, 1.4); self.loud(Say::Ribbit, i) } else { self.loud(Say::Boing, i) } }
            Back::Fox => { self.pals[i].start(Mood::Peek, now, 1.6); self.pals[i].queue = vec![(Mood::Giggle, 1.8)]; self.pals[i].speak("Hee hee…", now, 2.2) }
            Back::Penguin if floor => { let (a, z) = self.room(i, 160.0 * s); let x = self.pals[i].x; let to = (if x - a > z - x { x - 420.0 * s } else { x + 420.0 * s }).clamp(a, z.max(a)); let p = &mut self.pals[i]; p.walk_to = to; p.speed = 330.0; p.start(Mood::Slide, now, 6.0); p.walk_to = to; self.loud(Say::Whee, i) }
            Back::Dino => { self.pals[i].start(Mood::Roar, now, 2.4); self.pals[i].speak("Rawr!", now, 1.6); self.loud(Say::Roar, i) }
            Back::Duck => { self.pals[i].start(Mood::Hop, now, 1.2); self.pals[i].speak("Quack!", now, 1.4); self.loud(Say::Quack, i) }
            _ => self.pals[i].start(if d < 0.5 { Mood::Spin } else { Mood::Juggle }, now, if d < 0.5 { 1.6 } else { 3.2 }),
        }
    }
    /// Something to eat for both. Each likes something best, and nobody can eat for ever.
    pub fn feed(&mut self, food: u8) {
        let now = self.now;
        self.meals.retain(|m| now - m.0 < 600.0);
        let full = self.meals.len() >= 5;
        self.meals.push((now, food));
        self.end_tale();
        let mut said = false;
        for i in 0..2 {
            if !self.here_i(i) { continue }
            let best = favourite(self.look(i == 0).body, i == 0) == food;
            let p = &mut self.pals[i];
            // Food helps when somebody's cross.
            if p.sulk.is_some() { self.pamper(i, if best { 1.6 } else { 0.8 }); continue }
            p.queue.clear();
            if full && !best { p.start(Mood::Bow, now, 1.7); if !said { p.speak("I’m so full…", now, 2.6); said = true } continue }
            p.food = food;
            p.start(Mood::Munch, now, 3.6);
            p.queue = vec![(if best { Mood::Love } else { Mood::Giggle }, 2.0)];
            if best { p.speak("My favourite!", now, 3.0); let t = format!("you gave me {}", FOODS[food as usize % 12].to_lowercase()); self.feel_like(i, Feels::Happy, 30.0, &t); self.closer(2); self.log_day(&format!("You gave {} their favourite, {}", self.name(i), FOODS[food as usize % 12].to_lowercase())) } else if !said { said = true; p.speak(["Yum!", "Nom nom", "Thank you!"][food as usize % 3], now, 2.2) }
            self.loud(Say::Munch, i);
        }
    }
    pub fn wash(&mut self) {
        let now = self.now;
        self.stop();
        self.end_tale();
        self.bath = Some(now + 13.0);
        for i in 0..2 { if self.here_i(i) && self.pals[i].sulk.is_none() { self.pals[i].drop_in(); self.pals[i].quiet(); self.pals[i].start(Mood::Bath, now, 13.0) } }
        let i = self.speaker();
        self.pals[i].speak("Bubbles!", now, 3.0);
        self.loud(Say::Giggle, i);
        self.log_day("You gave us a bath");
        self.closer(1);
    }
    /// A trick takes three tries. `keep.tricks` has two bits for each.
    pub fn teach(&mut self, n: usize) {
        let (now, i) = (self.now, self.speaker());
        let (m, long) = TRICKS[n.min(4)].1;
        let had = self.keep.tricks >> (n * 2) & 3;
        self.end_tale();
        self.pals[i].drop_in();
        let p = &mut self.pals[i];
        p.start(m, now, long);
        if had >= 3 { p.then(Mood::Proud, 1.6); return }
        self.keep.tricks += 1 << (n * 2);
        self.keep.save();
        let p = &mut self.pals[i];
        if had < 2 {
            // Not yet: it ends on the floor.
            p.start(m, now, long * 0.45);
            p.queue = vec![(Mood::Dizzy, 1.4), (Mood::Giggle, 1.4)];
            self.later(long * 0.45 + 0.2, i, if had == 0 { "Ow! Again?" } else { "Almost! Once more" }, 2.8);
            self.loud(Say::Boing, i);
        } else {
            p.queue = vec![(Mood::Cheer, 2.6)];
            self.later(long, i, "I can do it!", 3.0);
            if self.here_i(1 - i) { self.pals[1 - i].start(Mood::Clap, now, 3.6) }
            self.loud(Say::Tada, i);
            self.closer(3);
            let who = self.name(i);
            self.log_day(&format!("{who} learned a trick: {}", TRICKS[n.min(4)].0.to_lowercase()));
            self.feel_like(i, Feels::Proud, 20.0, "I learned a trick");
        }
    }
    fn show_trick(&mut self, i: usize) {
        let known: Vec<usize> = (0..5).filter(|n| self.keep.tricks >> (n * 2) & 3 == 3).collect();
        if known.is_empty() { return }
        let n = known[((self.dice() * known.len() as f32) as usize).min(known.len() - 1)];
        let (m, long) = TRICKS[n].1;
        let now = self.now;
        self.pals[i].start(m, now, long);
    }
    /// What the settings want to show you, now and on your screen, whatever is switched off.
    pub fn show_me(&mut self, go: Go) {
        if self.bed { self.come() }
        self.stop();
        self.end_tale();
        self.bath = None;
        let (now, i) = (self.now, self.speaker());
        self.touched = now;
        for p in &mut self.pals { p.say = None; if p.sulk.is_none() && p.held.is_none() { p.quiet() } }
        for p in &mut self.pals { p.end_peek() }
        let two = self.here_i(0) && self.here_i(1);
        match go {
            Go::Ev(e) => {
                let (was, off) = (self.keep.react, self.keep.off);
                (self.keep.react, self.keep.off) = (100, 0);
                self.reacted[e.kind()] = -999.0;
                self.any = -999.0;
                if let Ev::Dress(_) = e { self.guise = 0; self.undress = now + 12.0 }
                self.react(e, Mood::Idle, now);
                (self.keep.react, self.keep.off) = (was, off);
            }
            Go::Tell(w) if two => { self.next_tale = now + 40.0; for p in &mut self.pals { p.drop_in() } self.wants = Some((w, now)) }
            Go::Tell(_) => self.pals[i].speak("For that we have to be two", now, 3.0),
            Go::Both(m, long) => for n in 0..2 { if self.here_i(n) { self.pals[n].start(m, now, long) } },
            Go::One(m, long) => self.pals[i].start(m, now, long),
            Go::Dance => { self.demo = now + 8.0; for n in 0..2 { if self.here_i(n) { self.pals[n].start(Mood::Dance, now, 8.0) } } }
            Go::Climb => { self.pals[i].drop_in(); self.climb(i) }
            Go::Edge => { let side = 1 + (self.dice() * 3.0) as u8 % 3; self.peek(i, side); if let Some(Spot::Edge(_, _, t)) = &mut self.pals[i].trip { *t = now + 9.0 } }
            Go::Visit => { self.pals[i].drop_in(); if !self.visit(i) { self.pals[i].speak("There’s only one screen here", now, 3.0) } }
            Go::Sigh => self.comfort(),
            Go::Wild => { self.pals[i].start(Mood::Cling, now, 3.0); self.pals[i].speak("Move my window!", now, 3.0) }
            Go::Throw => { let s = self.pals[i].scale(self.keep.scale); self.pals[i].tumble(300.0 * s, -1100.0 * s) }
            Go::Menu(_) | Go::Page(_) => {}
        }
    }
    /// An hour without them.
    pub fn leave_alone(&mut self) { self.stop(); let (now, i) = (self.now, self.speaker()); if self.rest.take().is_some() { self.bed = false; return } self.rest = Some(now + 3600.0); self.bed = true; self.pals[i].speak("See you in an hour", now, 1.4) }
    /// Pressed while it bathes, or when it has something to tell.
    fn meal_wash_poke(&mut self, i: usize, now: f32) -> bool {
        if self.bath.is_some() { let peak = BODIES[self.look(i == 0).body.min(BODIES.len() - 1)].peak(); self.pals[i].throw(Bit::Bubble, 9, peak); self.loud(Say::Giggle, i); return true }
        let d = self.dice();
        if d < 0.3 { if let Some((f, _, why)) = self.pals[i].feels.clone() { let t = match f { Feels::Happy => format!("I’m happy, {why}"), Feels::Proud => format!("I’m proud, {why}"), Feels::Sad => format!("I’m a bit sad, {why}"), Feels::Grumpy => format!("Hmph, {why}") }; self.pals[i].start(match f { Feels::Happy => Mood::Love, Feels::Proud => Mood::Proud, Feels::Sad => Mood::Mope, Feels::Grumpy => Mood::Angry }, now, 2.8); self.pals[i].speak(&t, now, 3.4); return true } }
        if d > 0.82 && self.keep.tricks & 0x3FF != 0 { self.show_trick(i); return self.pals[i].act.is_some_and(|a| TRICKS.iter().any(|t| t.1 .0 == a.0)) }
        false
    }

    fn draw(&mut self, i: usize, look: &Look) {
        let (charge, size) = (self.low.unwrap_or(9), self.keep.scale);
        let p = &mut self.pals[i];
        let s = p.scale(size);
        if p.away >= 1.0 { if p.shown { p.shown = false; p.drawn.clear(); let _ = unsafe { ShowWindow(p.win, SW_HIDE) }; } return }
        let edge = p.x + p.pose.room() * s;
        let shift = ((edge - edge.floor()) * 8.0).floor() / 8.0;
        let (left, top) = (edge.floor() as i32, (p.y + ROOM.1 * s).round() as i32 - if desk::hidden_test() { desk::UP } else { 0 });
        let mut key = p.pose.key(s);
        let sum = |t: &str| t.bytes().fold(7i32, |a, b| a.wrapping_mul(31).wrapping_add(b as i32));
        key.extend([(shift * 8.0) as i32, (s * 1000.0) as i32, look.body as i32, look.skin as i32, look.mouth as i32, look.wear as i32, charge as i32, (p.say_a * 20.0) as i32, p.say.as_ref().map_or(0, |v| sum(&v.0)), p.board.as_ref().map_or(0, |v| sum(&v.0))]);
        let (w, h) = ((ROOM.2 * s).ceil() as u32, (ROOM.3 * s).ceil() as u32);
        let same = p.specks.is_empty() && p.drawn.len() == key.len() + 2 && key[..] == p.drawn[2..];
        if same && p.drawn[..2] == [left, top] { return }
        p.drawn.clear();
        p.drawn.extend([left, top]);
        p.drawn.extend(key);
        unsafe {
            // The same picture somewhere else: only the window moves.
            if same && p.shown { let _ = SetWindowPos(p.win, None, left, top, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER); return }
            if (p.px.width(), p.px.height()) != (w, h) { let Some(n) = Pixmap::new(w, h) else { return }; p.px = n } else { p.px.fill(tiny_skia::Color::TRANSPARENT) }
            puppet::draw(&mut p.px, shift, look, &p.pose, &p.specks, p.say.as_ref().map(|v| (v.0.as_str(), p.say_a)), p.board.as_ref().map(|v| (v.0.as_str(), v.1)), charge, &self.words, s);
            #[cfg(debug_assertions)]
            if let Some(d) = std::env::var_os("CH_SHOT") { let f = std::path::Path::new(&d).join(if p.girl { "holly.png" } else { "chuck.png" }); let _ = p.px.save_png(f.with_extension("new")); let _ = std::fs::rename(f.with_extension("new"), f); }
            layer(p.win, &p.px, &mut p.paper, POINT { x: left, y: top });
            let under = if let Stage::Lurk(w, _) = p.stage { w } else { None };
            if p.shown && under != p.under { let _ = SetWindowPos(p.win, Some(under.unwrap_or(HWND_TOPMOST)), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
            p.under = under;
            if !p.shown { p.shown = true; let _ = SetWindowPos(p.win, Some(under.unwrap_or(HWND_TOPMOST)), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); }
        }
    }
    pub fn index(&self, w: HWND) -> Option<usize> { self.pals.iter().position(|p| p.win == w) }

    fn forgive(&mut self, i: usize, words: &str) {
        let now = self.now;
        let p = &mut self.pals[i];
        p.sulk = None;
        p.hearts = 0.0;
        p.queue.clear();
        p.start(Mood::Love, now, 2.6);
        p.speak(words, now, 3.0);
        note(now, "forgives you");
        self.feel_like(i, Feels::Happy, 15.0, "you said sorry");
        let who = self.name(i);
        self.log_day(&format!("{who} forgave you"));
        self.loud(Say::Love, i);
        self.next_tale = now + 3.2;
    }
    /// One more bit of love for one that's hiding.
    fn pamper(&mut self, i: usize, much: f32) {
        let was = self.pals[i].hearts;
        self.pals[i].hearts += much;
        let h = self.pals[i].hearts;
        if h >= 3.0 { self.closer(3); self.forgive(i, "Okay… I forgive you") } else if was as i32 != h as i32 { let now = self.now; self.pals[i].speak(if h < 2.0 { "Hmph. More." } else { "…a bit more?" }, now, 2.0); self.loud(Say::Pop, i) }
    }
    /// You pressed it, without dragging.
    pub fn poke(&mut self, i: usize) {
        let now = self.now;
        self.touched = now;
        if self.remind.take().is_some() { self.pals[i].speak("Done!", now, 2.0); self.cheer(1.8); return }
        if self.pals[i].sulk.is_some() { let k = self.dice(); self.pamper(i, 0.25); if self.pals[i].sulk.is_some() && k < 0.4 { self.pals[i].speak("Hmph!", now, 1.4); self.loud(Say::Hmph, i) } return }
        if self.sip.take().is_some() { self.busy = 0.0; for p in &mut self.pals { p.say = None; p.start(Mood::Hop, now, 1.76) } self.pals[i].speak("Cheers!", now, 2.4); return }
        if let Some(end) = self.focus { let m = ((end - now) / 60.0).ceil() as i32; self.pals[i].speak(&if m == 1 { "One minute left".to_string() } else { format!("{m} minutes left") }, now, 2.6); return }
        if self.meal_wash_poke(i, now) { return }
        let k = self.dice();
        self.pals[i].start(if k < 0.4 { Mood::Wave } else if k < 0.75 { Mood::Hop } else { Mood::Giggle }, now, 1.76);
        self.loud(if k < 0.4 { Say::Hello } else if k < 0.75 { Say::Boing } else { Say::Giggle }, i);
    }
    /// The mouse went over it with no button down: on its head that's stroking, and fast is tickling.
    pub fn over(&mut self, i: usize, x: f32, y: f32) {
        let (now, size, body) = (self.born.elapsed().as_secs_f32(), self.keep.scale, self.look(self.pals[i].girl).body);
        let p = &mut self.pals[i];
        let s = p.scale(size);
        let step = (x - p.mouse_x).abs();
        p.mouse_x = x;
        if now - p.stroke_at > 0.5 { p.stroke = 0.0; p.quick = 0.0; p.stroke_at = now; return }
        let gap = (now - p.stroke_at).max(0.0005);
        p.quick += (step / gap - p.quick) * (1.0 - (-gap * 25.0).exp());
        p.stroke_at = now;
        if p.sulk.is_some() { self.touched = now; if p.act.is_none() { self.pamper(i, step.min(60.0 * s) / (520.0 * s)) } return }
        let b = &BODIES[body];
        if y > (b.lips() - ROOM.1) * s && p.hang.is_none() { return }
        p.stroke += step;
        if p.stroke > 330.0 * s {
            let what = if p.quick > 2600.0 * s { Mood::Tickle } else { Mood::Love };
            // Not to and fro between the two of them.
            let what = match p.act { Some((m @ (Mood::Love | Mood::Tickle), _)) if now - p.since < 2.5 => m, _ => what };
            let new = p.act.map(|a| a.0) != Some(what);
            if new { p.start(what, now, 2.4); p.stroke = 0.0 } else { p.act = Some((what, now + 1.6)) }
            if p.stroke > 1100.0 * s { p.stroke = 330.0 * s; if now - p.loved.0 > 40.0 { p.loved.1 = 0 } p.loved = (now, p.loved.1 + 1) }
            let much = p.loved.1 >= 4;
            self.touched = now;
            if new && now - self.noise_at > 0.9 { self.loud(if what == Mood::Love { Say::Love } else { Say::Laugh }, i) }
            if new && now - self.warmed > 5.0 { self.warmed = now; self.closer(1); self.feel_like(i, Feels::Happy, 12.0, if what == Mood::Love { "you stroked my head" } else { "you tickled me" }) }
            let p = &mut self.pals[i];
            if what == Mood::Love && BODIES[body].kind() == Back::Cat && p.act.map(|a| a.0) == Some(Mood::Love) && now - p.since > 1.6 { p.start(Mood::Purr, now, 3.4); p.speak("Purrr…", now, 2.0) }
            let o = 1 - i;
            if much && now - self.jealous > 150.0 && self.free(o) && self.tale.is_none() { self.jealous = now; self.pals[i].loved.1 = 0; self.pals[o].start(Mood::Angry, now, 2.6); self.pals[o].speak("Me too!", now, 2.6); self.loud(Say::Hmph, o) }
        }
    }
    /// You move it. `x` and `y` are where the mouse is.
    pub fn carry(&mut self, i: usize, x: f32, y: f32) {
        let now = self.born.elapsed().as_secs_f32();
        let p = &mut self.pals[i];
        let Some((dx, dy)) = p.held else { return };
        let (nx, ny) = (x - dx, y - dy);
        let gap = p.moved.elapsed().as_secs_f32().max(0.001);
        p.moved = Instant::now();
        let k = 1.0 - (-gap * 22.0).exp();
        (p.vx, p.vy) = (p.vx + ((nx - p.x) / gap - p.vx) * k, p.vy + ((ny - p.y) / gap - p.vy) * k);
        // To and fro, quickly: that makes one dizzy.
        let fast = p.vx / p.dpi;
        if fast.abs() > 500.0 && fast.signum() != p.shaken.0 { p.shaken = (fast.signum(), if now - p.shaken.2 < 0.6 { p.shaken.1 + 1 } else { 0 }, now) }
        (p.x, p.y) = (nx, ny);
    }
    pub fn take(&mut self, i: usize, x: f32, y: f32) { let p = &mut self.pals[i]; p.free_again(); p.tumbles = false; p.aim = 0.0; p.trek = None; p.tour = false; let hung = p.hang.take().is_some(); p.snap = hung; p.held = Some(if hung { (0.0, -150.0 * p.scale(self.keep.scale)) } else { (x, y) }); (p.vx, p.vy) = (0.0, 0.0); p.moved = Instant::now(); p.shaken = (0.0, 0, 0.0); p.perch = None; p.trip = None; p.mad = false; p.queue.clear(); p.chase = 0.0; self.tale = None; self.touched = self.now; self.loud(Say::Pop, i) }
    /// You let it go: on a window, beside the other one, or in the air.
    pub fn drop(&mut self, i: usize) {
        let now = self.now;
        let size = self.keep.scale;
        let body = self.look(i == 0).body.min(BODIES.len() - 1);
        let p = &mut self.pals[i];
        p.held = None;
        p.stroke_at = 0.0;
        let s = p.scale(size);
        // Held still for a moment, it isn't thrown.
        if p.moved.elapsed().as_millis() > 90 { (p.vx, p.vy) = (0.0, 0.0) }
        let (r, d) = work_area(p.x, p.y - 20.0);
        (p.area, p.dpi, p.floor) = (r, d, r.bottom as f32);
        let most = 3600.0 * d;
        (p.vx, p.vy) = (p.vx.clamp(-most, most), p.vy.clamp(-most, most));
        let thrown = p.vx.hypot(p.vy) > 750.0 * d;
        let dizzy = p.shaken.1 > 5;
        // At the edge of a screen it stays there, and looks in.
        let (reach, high) = (if thrown || p.y > p.floor - 40.0 * s { 46.0 } else { 92.0 } * s, p.y + BODIES[body].head() * s < r.top as f32 + 46.0 * s);
        let side = if p.x < r.left as f32 + reach && (!thrown || p.vx < 0.0) { 1 } else if p.x > r.right as f32 - reach && (!thrown || p.vx > 0.0) { 2 } else if high && (!thrown || p.vy < 0.0) { 3 } else { 0 };
        if side > 0 {
            p.hang = Some(Hang { side, at: if side == 3 { p.x } else { p.y }, until: f32::INFINITY, duck: 0.0, next: now + 12.0 });
            p.home = p.x.clamp(r.left as f32 + 130.0 * s, r.right as f32 - 130.0 * s);
            p.act = None;
            if dizzy { p.start(Mood::Dizzy, now, 1.9) }
            note(now, &format!("hangs at the edge {side}"));
            self.loud(Say::Boing, i);
            self.remember(i);
            return;
        }
        if !thrown {
            (p.vx, p.vy) = (0.0, 0.0);
            let all = desk::windows();
            if let Some((w, q)) = desk::edge(&all, p.x, p.y, 70.0 * s, 110.0 * s) {
                if (q.top - r.top) as f32 > 150.0 * s && (q.top as f32) < p.floor - 60.0 * s {
                    let dx = p.x - q.left as f32;
                    p.perch = Some(Perch::on(w, dx, f32::INFINITY, now));
                    p.y = q.top as f32;
                    p.act = None;
                    if dizzy { p.start(Mood::Dizzy, now, 1.9) }
                    note(now, "sits on a window");
                    self.loud(Say::Boing, i);
                    self.beside(i, s, now);
                    return;
                }
            }
        } else { self.loud(Say::Whee, i) }
        let p = &mut self.pals[i];
        p.x = p.x.clamp(r.left as f32 + 40.0, r.right as f32 - 40.0);
        p.y = p.y.min(p.floor);
        p.home = p.x;
        if dizzy && p.y >= p.floor - 1.0 { p.start(Mood::Dizzy, now, 1.9) }
        self.remember(i);
        if !thrown && self.pals[i].y > self.pals[i].floor - 160.0 * s { self.beside(i, s, now) }
    }
    fn beside(&mut self, i: usize, s: f32, now: f32) { let o = &self.pals[1 - i]; if self.keep.play == 1 && (o.x - self.pals[i].x).abs() < 210.0 * s && (o.y - self.pals[i].y).abs() < 170.0 * s && o.sulk.is_none() && o.hang.is_none() { self.next_tale = now + 9.0; self.lines.clear(); self.pals[i].y = if self.pals[i].perch.is_some() { self.pals[i].y } else { self.pals[i].floor }; self.pals[i].act = None; self.pals[1 - i].act = None; self.tell(What::Hug, i) } }
    fn remember(&mut self, i: usize) { let p = &self.pals[i]; let (x, side, at) = (p.home as i32, p.hang.map_or(0, |h| h.side as i32), p.hang.map_or(0, |h| h.at as i32)); if p.girl { (self.keep.holly_x, self.keep.h_side, self.keep.h_at) = (x, side, at) } else { (self.keep.chuck_x, self.keep.c_side, self.keep.c_at) = (x, side, at) } self.keep.save() }
    pub fn begin_focus(&mut self) { let (now, i) = (self.now, self.speaker()); self.focus = if self.focus.is_some() { None } else { Some(now + self.keep.focus as f32 * 60.0) }; let t = if self.focus.is_some() { "Let’s work together" } else { "Okay, enough for now" }; self.pals[i].speak(t, now, 3.0) }
    /// Something on your list is done.
    pub fn praise(&mut self) { let (now, i) = (self.now, self.speaker()); self.cheer(2.4); self.pals[i].speak("Done! Well done!", now, 2.6); self.loud(Say::Tada, i) }
    /// Back from its window, for one that's hidden or lost.
    pub fn come(&mut self) { self.up(); self.bed = false; self.rest = None; let now = self.now; for p in &mut self.pals { if p.sulk.is_none() { p.start(Mood::Wave, now, 2.4) } } }
}

#[cfg(test)]
mod tests {
    use super::step;
    #[test]
    fn steps_fit_the_screen() {
        for (hz, want, n) in [(60.0, 60.0, 1.0), (165.0, 60.0, 3.0), (144.0, 60.0, 2.0), (165.0, 120.0, 1.0), (60.0, 120.0, 1.0), (60.0, 30.0, 2.0)] { assert!((step(hz, want) * hz - n).abs() < 0.001, "{hz} {want}") }
    }
}
