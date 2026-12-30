//! Sticky notes that they hold for you, and a flower for each habit: it gets water on every day you keep it.
use crate::act::Mood;
use crate::days;
use crate::desk;
use crate::keep::Keep;
use crate::life::{App, Pal};
use crate::puppet::*;
use crate::sound::Say;
use crate::toys::Toy;
use tiny_skia::*;
use windows::Win32::Foundation::HWND;

/// Clear colours, like real ones.
const PAPERS: [Rgb; 5] = [(255, 222, 92), (255, 150, 192), (128, 232, 190), (136, 206, 255), (204, 180, 255)];
const PETALS: [Rgb; 4] = [HOT, SUN, VIOLET, ORANGE];
const LEAF: Rgb = (82, 200, 104);
/// So many of each. More of them would only be in your way.
pub const STICKS: usize = 8;
pub const HABITS: usize = 4;
const WIDE: f32 = 190.0;
const ROW: f32 = 112.0;
/// On which days a flower grows.
const STEPS: [i32; 6] = [1, 3, 6, 10, 20, 40];
pub fn grown(total: i32) -> usize { STEPS.iter().filter(|n| total >= **n).count() }
/// How many days until it's bigger, or nothing if it can't be.
pub fn next(total: i32) -> Option<i32> { STEPS.iter().find(|n| total < **n).map(|n| n - total) }

#[derive(Clone, PartialEq, Debug)]
pub struct Stick { pub colour: usize, x: i32, y: i32, /// Who holds it: 0, 1, or nobody.
    by: Option<usize>, pub text: String }
impl Stick {
    fn read(t: &str) -> Option<Stick> { let mut p = t.splitn(5, ' '); let (c, x, y, h, text) = (p.next()?, p.next()?, p.next()?, p.next()?, p.next()?); Some(Stick { colour: c.parse::<usize>().ok()? % PAPERS.len(), x: x.parse().ok()?, y: y.parse().ok()?, by: match h { "h" => Some(0), "c" => Some(1), _ => None }, text: text.trim().to_string() }).filter(|s| !s.text.is_empty()) }
    fn line(&self) -> String { format!("{} {} {} {} {}", self.colour, self.x, self.y, match self.by { Some(0) => "h", Some(_) => "c", _ => "-" }, self.text.replace('|', "/")) }
}
pub fn sticks(t: &str) -> Vec<Stick> { Keep::list(t).iter().filter_map(|l| Stick::read(l)).take(STICKS).collect() }
fn join(all: &[Stick]) -> String { all.iter().map(Stick::line).collect::<Vec<_>>().join("|") }
#[derive(Clone, PartialEq, Debug)]
pub struct Habit { pub total: i32, pub streak: i32, /// The last day you did it, as `days::count` counts them.
    pub last: i32, pub name: String }
impl Habit {
    fn read(t: &str) -> Option<Habit> { let mut p = t.splitn(4, ' '); let (a, b, c, name) = (p.next()?, p.next()?, p.next()?, p.next()?); Some(Habit { total: a.parse::<i32>().ok()?.max(0), streak: b.parse::<i32>().ok()?.max(0), last: c.parse().ok()?, name: name.trim().to_string() }).filter(|h| !h.name.is_empty()) }
    fn line(&self) -> String { format!("{} {} {} {}", self.total, self.streak, self.last, self.name.replace('|', "/")) }
    pub fn done(&self, today: i32) -> bool { self.last == today }
    /// How many days it had no water, from 0 to 3. Nothing ever dies here.
    fn thirst(&self, today: i32) -> i32 { if self.total == 0 { 0 } else { (today - self.last - 1).clamp(0, 3) } }
    /// Done today, or not after all.
    fn tick(&mut self, today: i32) { if self.done(today) { self.total = (self.total - 1).max(0); self.streak = (self.streak - 1).max(0); self.last = if self.streak > 0 || self.total > 0 { today - 1 } else { 0 } } else { self.streak = if self.last == today - 1 { self.streak + 1 } else { 1 }; self.total += 1; self.last = today } }
}
pub fn habits(t: &str) -> Vec<Habit> { Keep::list(t).iter().filter_map(|l| Habit::read(l)).take(HABITS).collect() }
fn knit(all: &[Habit]) -> String { all.iter().map(Habit::line).collect::<Vec<_>>().join("|") }
pub fn today() -> i32 { let n = days::now(); days::count(n.y, n.m, n.d) }

/// Your mouse has one of these: a note, or all the pots together.
#[derive(Clone, Copy)]
struct Drag { note: Option<usize>, dx: f32, dy: f32, from: (f32, f32), moved: bool }
#[derive(Default)]
pub struct Notes {
    was: String, list: Vec<(Stick, Vec<String>)>, toys: Vec<Toy>, drag: Option<Drag>,
    pots_was: String, habits: Vec<Habit>, /// How big each looks. It grows when it got its water, not before.
    shown: Vec<i32>, /// And how dry it was until then.
    dried: Vec<i32>, pots: Option<Toy>, pots_at: f32, /// Which one wants water, who brings it, whether they're there, and since when.
    thirsty: Vec<usize>, water: Option<(usize, usize, bool, f32)>, popped: Option<(usize, f32)>, /// Since when nobody had time for it.
    waits: Option<f32>, /// How far up each holds its note, so that its words can be read.
    up: [f32; 2], then: f32, looked: f32, asked: f32,
}
impl Notes {
    /// Does this one hold a note up?
    pub fn held_by(&self, i: usize) -> bool { self.list.iter().any(|n| n.0.by == Some(i)) }
}
fn tall(lines: usize) -> f32 { 76.0 + 23.0 * lines.max(2) as f32 }
impl App {
    fn note_size(&self) -> f32 { let p = &self.pals[0]; p.scale(self.keep.scale).clamp(0.74 * p.dpi, 1.1 * p.dpi) }
    pub fn new_stick(&mut self, text: &str) {
        let mut all = sticks(&self.keep.sticks);
        let text: String = text.trim().chars().take(90).collect();
        if text.is_empty() || all.len() >= STICKS { return }
        let first = self.speaker();
        let by = [first, 1 - first].into_iter().find(|i| self.here_i(*i) && !all.iter().any(|n| n.by == Some(*i)));
        let (p, s, n) = (&self.pals[first], self.note_size(), all.len() as f32);
        let (x, y) = ((p.x - (150.0 + 40.0 * n) * s).max(p.area().left as f32 + 110.0 * s), p.floor() - (560.0 + 26.0 * n) * s);
        let colour = all.last().map_or(0, |n| n.colour + 1) % PAPERS.len();
        all.push(Stick { colour, x: x as i32, y: y as i32, by, text });
        self.keep.sticks = join(&all);
        self.keep.save();
        let (i, now) = (by.unwrap_or(first), self.now);
        self.pals[i].speak(if by.is_some() { "I’ve got it!" } else { "There it is" }, now, 2.2);
        self.loud(Say::Pop, i);
    }
    /// `done` is with confetti.
    pub fn drop_stick(&mut self, n: usize, done: bool) {
        let mut all = sticks(&self.keep.sticks);
        if n >= all.len() { return }
        let gone = all.remove(n);
        self.keep.sticks = join(&all);
        self.keep.save();
        if done { self.praise(); self.log_day(&format!("You finished “{}”", gone.text)) }
    }
    pub fn new_habit(&mut self, name: &str) {
        let mut all = habits(&self.keep.habits);
        let name: String = name.trim().chars().take(24).collect();
        if name.is_empty() || all.len() >= HABITS { return }
        all.push(Habit { total: 0, streak: 0, last: 0, name });
        self.keep.habits = knit(&all);
        self.keep.save();
    }
    pub fn drop_habit(&mut self, n: usize) { let mut all = habits(&self.keep.habits); if n < all.len() { all.remove(n); self.keep.habits = knit(&all); self.keep.save(); self.notes.thirsty.clear(); self.notes.water = None } }
    /// You did it today: one of them goes and waters its flower. The same again takes it back.
    pub fn tick_habit(&mut self, n: usize) {
        let (mut all, day) = (habits(&self.keep.habits), today());
        let Some(h) = all.get_mut(n) else { return };
        h.tick(day);
        let done = h.done(day);
        self.keep.habits = knit(&all);
        self.keep.save();
        self.notes.thirsty.retain(|t| *t != n);
        if done { self.notes.thirsty.push(n) } else if self.notes.water.is_some_and(|w| w.0 == n) { self.notes.water = None }
    }
    /// Shows the notes and the flowers, and brings the water. Called for every picture.
    pub fn noting(&mut self, now: f32) {
        let hide = self.asleep_or_full();
        let mut n = std::mem::take(&mut self.notes);
        self.papers(&mut n, hide, now);
        self.garden(&mut n, hide, now);
        self.notes = n;
    }
    fn papers(&mut self, n: &mut Notes, hide: bool, now: f32) {
        if n.was != self.keep.sticks {
            n.was = self.keep.sticks.clone();
            n.drag = None;
            let all = desk::screens();
            let main = self.pals[0].area();
            n.list = sticks(&n.was).into_iter().map(|mut k| {
                // The screen it was on may be gone.
                if !all.is_empty() && !all.iter().any(|r| (r.left..r.right).contains(&k.x) && (r.top - 20..r.bottom - 20).contains(&k.y)) { (k.x, k.y) = ((main.left + main.right) / 2, main.top + (main.bottom - main.top) / 3) }
                let l = self.words.lines(&k.text, 19.0, WIDE - 30.0, 5);
                (k, l)
            }).collect();
            n.toys.truncate(n.list.len());
        }
        if hide { n.toys.clear(); return }
        let z = self.note_size();
        let ease = 1.0 - (-(now - n.then).clamp(0.0, 0.1) * 14.0).exp();
        n.then = now;
        let need = |p: &Pal| if p.pose.sign > 0.3 { 96.0 } else { match p.says() { 0 => 0.0, 1..=20 => 96.0, _ => 126.0f32 } };
        // Its own words, and those of the other one right beside it.
        let near = (self.pals[0].x - self.pals[1].x).abs() < 300.0 * self.pals[0].scale(self.keep.scale) && self.here_i(0) && self.here_i(1);
        for (w, up) in n.up.iter_mut().enumerate() {
            let to = need(&self.pals[w]).max(if near { need(&self.pals[1 - w]) } else { 0.0 });
            *up += (to - *up) * ease;
            if (to - *up).abs() < 0.5 { *up = to }
        }
        for (i, (k, lines)) in n.list.iter().enumerate() {
            if n.toys.len() <= i { let Some(t) = Toy::new("note", true) else { return }; n.toys.push(t) }
            let h = tall(lines.len());
            let mine = n.drag.is_some_and(|d| d.note == Some(i) && d.moved);
            let (mut x, mut y) = (k.x as f32, k.y as f32);
            if let (Some(who), false) = (k.by, mine) {
                let p = &self.pals[who];
                if !self.here_i(who) || p.is_away() || p.lurks() { n.toys[i].hide(); continue }
                let (s, a) = (p.scale(self.keep.scale), p.area());
                // In its hands above its head, or beside it at the edge of the screen.
                (x, y) = match p.hang.map(|h| h.side) {
                    Some(1) => (a.left as f32 + (WIDE / 2.0 + 6.0) * z, p.y + 30.0 * s),
                    Some(2) => (a.right as f32 - (WIDE / 2.0 + 6.0) * z, p.y + 30.0 * s),
                    Some(_) => (p.x + 130.0 * s + WIDE / 2.0 * z, a.top as f32 + 6.0 * z),
                    None => (p.x, p.y - p.pose.hop * s - if p.mood == Mood::Lift { 284.0 } else { 262.0 } * s - n.up[who] * s - h * z),
                };
                y = y.max(a.top as f32 + 4.0).min(a.bottom as f32 - h * z);
            }
            let words = &self.words;
            let colour = k.colour;
            let key = [colour as i32, k.text.bytes().fold(7i32, |a, b| a.wrapping_mul(31).wrapping_add(b as i32)), mine as i32];
            n.toys[i].show(x, y, (WIDE / 2.0 + 8.0, 12.0), (WIDE + 16.0, h + 28.0), z, &key, |px, t| sticky(px, t, words, lines, colour, z));
        }
    }
    fn garden(&mut self, n: &mut Notes, hide: bool, now: f32) {
        let day = today_of(self);
        if n.pots_was != self.keep.habits {
            n.pots_was = self.keep.habits.clone();
            n.habits = habits(&n.pots_was);
            // What's still waiting for its water looks as it did.
            let waits = |i: usize| n.thirsty.contains(&i) || n.water.is_some_and(|w| w.0 == i);
            n.shown = n.habits.iter().enumerate().map(|(i, h)| if waits(i) { (h.total - 1).max(0) } else { h.total }).collect();
        }
        if n.habits.is_empty() || hide { n.pots = None; n.thirsty.clear(); if n.water.take().is_some() || hide { n.pots_was.clear() } return }
        let (s, z) = (self.pals[0].scale(self.keep.scale), self.note_size());
        let (a, floor) = (self.pals[0].area(), self.pals[0].floor());
        let half = n.habits.len() as f32 * ROW / 2.0;
        let (l, r) = (a.left as f32 + (half + 8.0) * z, a.right as f32 - (half + 8.0) * z);
        let mid = (self.pals[0].home + self.pals[1].home) / 2.0;
        let x = if self.keep.pots_x == -1 { mid - 330.0 * s - (half + 30.0) * z } else { self.keep.pots_x as f32 }.clamp(l, r.max(l));
        n.pots_at = x;
        let place = |i: usize| x + (i as f32 * ROW - half + ROW / 2.0) * z;
        // One brings the water.
        if n.water.is_none() && !n.thirsty.is_empty() {
            let i = n.thirsty[0];
            let at = place(i);
            let who = (0..2).filter(|w| self.free(*w) && self.pals[*w].perch.is_none() && self.pals[*w].area() == a).min_by(|v, w| (self.pals[*v].x - at).abs().total_cmp(&(self.pals[*w].x - at).abs()));
            // Someone who's only busy for a moment finishes that first.
            let soon = self.play.is_none() && (0..2).any(|w| { let p = &self.pals[w]; self.here_i(w) && p.hang.is_none() && p.perch.is_none() && p.sulk.is_none() && !p.travels() && p.area() == a });
            let since = *n.waits.get_or_insert(now);
            if who.is_none() && soon && now - since < 9.0 { } else if let (Some(w), None) = (who, &self.play) {
                n.thirsty.remove(0);
                n.waits = None;
                let q = &mut self.pals[w];
                // Beside all the pots, if it's one of the outer ones.
                let out = at - x;
                let mut side = if out.abs() > 1.0 { out.signum() } else if q.x > at { 1.0 } else { -1.0 };
                if at + side * 230.0 * s < a.left as f32 || at + side * 230.0 * s > a.right as f32 { side = -side }
                let to = at + side * 172.0 * s;
                let fast = ((q.x - to).abs() / s / 2.0).clamp(140.0, 620.0);
                q.quiet();
                if (q.x - to).abs() > 14.0 * s { q.go_to(to, fast, now) }
                n.water = Some((i, w, false, now));
                self.next_tale_in(14.0);
            } else { n.thirsty.remove(0); n.waits = None; n.popped = Some((i, now)); if let (Some(v), Some(h)) = (n.shown.get_mut(i), n.habits.get(i)) { *v = h.total } }
        }
        if let Some((i, w, there, from)) = n.water {
            let k = now - from;
            if !there { if !self.pals[w].walks() || k > 8.0 { let way = if place(i) > self.pals[w].x { 1.0 } else { -1.0 }; let q = &mut self.pals[w]; q.quiet(); q.face(way); q.start(Mood::Water, now, 3.0); n.water = Some((i, w, true, now)) } }
            else if k > 2.7 {
                n.water = None;
                n.popped = Some((i, now));
                let h = n.habits.get(i).cloned();
                if let (Some(v), Some(h)) = (n.shown.get_mut(i), h) {
                    let bigger = grown(h.total) > grown(*v);
                    *v = h.total;
                    let all = n.habits.iter().all(|h| h.done(day));
                    let t = if all && n.habits.len() > 1 { "All done today!".to_string() } else if h.streak >= 3 && h.streak % 7 == 0 { format!("{} days in a row!", h.streak) } else if bigger { "Look, it grew!".into() } else { ["Good job!", "It likes that", "See you tomorrow, flower"][h.total as usize % 3].into() };
                    self.pals[w].quiet();
                    self.pals[w].start(if bigger || all { Mood::Cheer } else { Mood::Love }, now, 2.6);
                    self.pals[w].speak(&t, now, 3.0);
                    self.loud(if bigger || all { Say::Tada } else { Say::Love }, w);
                    self.closer(1);
                    if h.streak >= 7 && h.streak % 7 == 0 { let t = format!("{}: {} days in a row", h.name, h.streak); self.log_day(&t) }
                }
            }
        }
        // Once in the evening, and then not again today.
        if now - n.asked > 30.0 {
            n.asked = now;
            let i = self.speaker();
            if days::now().hour >= 19 && self.keep.habit_day != day && self.play.is_none() && matches!(self.pals[i].mood, Mood::Idle | Mood::Late | Mood::Cosy | Mood::Walk | Mood::Lift) {
                self.keep.habit_day = day;
                self.keep.save();
                if let Some(h) = n.habits.iter().find(|h| !h.done(day)) { let t = format!("Did you do it today? “{}”", h.name); self.pals[i].start(Mood::Point, now, 3.0); self.pals[i].speak(&t, now, 7.0) }
            }
        }
        if n.pots.is_none() { n.pots = Toy::new("pots", true); n.looked = -99.0 }
        let q = n.popped.map_or(1.0, |p| ((now - p.1) / 0.7).min(1.0));
        if q >= 1.0 { n.popped = None }
        let pop = n.popped.map(|p| p.0);
        n.dried.resize(n.habits.len(), 0);
        for (i, h) in n.habits.iter().enumerate() { if n.shown[i] == h.total { n.dried[i] = h.thirst(day) } }
        let list: Vec<Pot> = n.habits.iter().zip(&n.shown).enumerate().map(|(i, (h, v))| Pot { step: grown(*v), dry: n.dried[i], done: h.done(day) && h.total == *v, name: h.name.clone(), colour: PETALS[i % 4], clay: i, size: if pop == Some(i) { 1.0 + 0.22 * (q * std::f32::consts::PI).sin() } else { 1.0 } }).collect();
        let mut key: Vec<i32> = vec![list.len() as i32];
        for p in &list { key.extend([p.step as i32, p.dry, p.done as i32, (p.size * 100.0) as i32, p.name.bytes().fold(7i32, |a, b| a.wrapping_mul(31).wrapping_add(b as i32))]) }
        let words = &self.words;
        let wins = [self.pals[0].win, self.pals[1].win];
        if let Some(t) = &mut n.pots {
            t.show(x, floor, (half + 60.0, 270.0), (half * 2.0 + 120.0, 276.0), z, &key, |px, t| pots(px, t, words, &list, z));
            if now - n.looked > 20.0 { n.looked = now; t.below(wins[1]); t.below(wins[0]) }
        }
    }
    /// The mouse on a note or on the pots. True if it was one of them.
    pub fn note_toy(&mut self, w: HWND, kind: u8, x: f32, y: f32) -> bool {
        let mut n = std::mem::take(&mut self.notes);
        let z = self.note_size();
        let note = n.toys.iter().position(|t| t.win == w).filter(|i| *i < n.list.len());
        let pots = n.pots.as_ref().is_some_and(|t| t.win == w);
        if note.is_none() && !pots { self.notes = n; return false }
        let mut act: Option<(bool, usize)> = None;
        match (kind, note) {
            (0, Some(i)) => { let at = n.toys[i].middle(z); n.drag = Some(Drag { note, dx: at.0 - x, dy: at.1 - y, from: (x, y), moved: false }) }
            (0, None) => n.drag = Some(Drag { note: None, dx: n.pots_at - x, dy: 0.0, from: (x, y), moved: false }),
            (1, _) => if let Some(mut d) = n.drag {
                if (x - d.from.0).hypot(y - d.from.1) > 7.0 * z { d.moved = true }
                n.drag = Some(d);
                if d.moved { match d.note { Some(i) => { let k = &mut n.list[i].0; (k.x, k.y) = ((x + d.dx) as i32, (y + d.dy) as i32) } None => self.keep.pots_x = (x + d.dx) as i32 } }
            },
            _ => if let Some(d) = n.drag.take() { match (d.note, d.moved) {
                // Dropped on one of them: it holds that now. Anywhere else it stays.
                (Some(i), true) => {
                    let h = tall(n.list[i].1.len());
                    let (cx, cy) = (n.list[i].0.x as f32, n.list[i].0.y as f32 + h * z / 2.0);
                    let who = (0..2).find(|w| { let p = &self.pals[*w]; let s = p.scale(self.keep.scale); self.here_i(*w) && !p.is_away() && (p.x - cx).abs() < 95.0 * s + 40.0 * z && cy > p.y - 330.0 * s - h * z / 2.0 && cy < p.y + 20.0 * s && !n.list.iter().enumerate().any(|(k, o)| k != i && o.0.by == Some(*w)) });
                    n.list[i].0.by = who;
                    let all: Vec<Stick> = n.list.iter().map(|v| v.0.clone()).collect();
                    self.keep.sticks = join(&all);
                    n.was = self.keep.sticks.clone();
                    self.keep.save();
                    if let Some(w) = who { let now = self.now; self.pals[w].speak("I’ll hold it for you", now, 2.2); self.loud(Say::Pop, w) }
                }
                // Its tick.
                (Some(i), false) => { let (mx, my) = n.toys[i].middle(z); let h = tall(n.list[i].1.len()); if (x - mx - (WIDE / 2.0 - 25.0) * z).hypot(y - my - (h - 25.0) * z) < 24.0 * z { act = Some((true, i)) } }
                (None, true) => self.keep.save(),
                (None, false) => { let half = n.habits.len() as f32 * ROW / 2.0; let i = ((x - n.pots_at) / z + half) / ROW; if i >= 0.0 && (i as usize) < n.habits.len() { act = Some((false, i as usize)) } }
            } },
        }
        self.notes = n;
        match act { Some((true, i)) => self.drop_stick(i, true), Some((false, i)) => self.tick_habit(i), None => {} }
        true
    }
}
fn today_of(a: &App) -> i32 { let n = a.today; if n.y > 0 { days::count(n.y, n.m, n.d) } else { today() } }
/// Its top edge is y = 0.
pub fn sticky(px: &mut Pixmap, t: Transform, words: &Words, lines: &[String], colour: usize, z: f32) {
    let mut p = Pen { px, t };
    let (h, c, w) = (tall(lines.len()), PAPERS[colour % PAPERS.len()], WIDE / 2.0);
    let dark = mix(c, deeper(c), 0.55);
    p.fade(boxy(-w + 3.0, 7.0, WIDE - 4.0, h, 8.0), INK, 0.17);
    // One corner comes up a little.
    p.fill(path(&format!("M-{w} 4Q-{w} 0 -{0} 0L{0} 0Q{w} 0 {w} 4L{w} {h}L-{1} {h}L-{w} {2}Z", w - 4.0, w - 24.0, h - 24.0)), c);
    p.fill(path(&format!("M-{w} {0}L-{1} {0}L-{1} {h}Z", h - 24.0, w - 24.0)), dark);
    p.fade(boxy(-34.0, -9.0, 68.0, 22.0, 3.0), WHITE, 0.72);
    p.dot(w - 25.0, h - 25.0, 17.0, WHITE);
    p.line(&format!("M{} {}L{} {}L{} {}", w - 32.5, h - 24.5, w - 27.0, h - 18.5, w - 17.0, h - 31.0), LEAF, 5.2);
    for (i, l) in lines.iter().enumerate() { let mut at = Point::from_xy(-w + 15.0, 41.0 + 23.0 * i as f32); p.t.map_point(&mut at); words.write(p.px, l, 19.0 * z, at.x, at.y, INK, 1.0) }
}
pub struct Pot { pub step: usize, pub dry: i32, pub done: bool, pub name: String, pub colour: Rgb, pub size: f32, pub clay: usize }
impl Pot { pub fn of(h: &Habit, i: usize, today: i32) -> Pot { Pot { step: grown(h.total), dry: h.thirst(today), done: h.done(today), name: h.name.clone(), colour: PETALS[i % 4], size: 1.0, clay: i } } }
/// A row of them, with the ground at y = 0.
pub fn pots(px: &mut Pixmap, t: Transform, words: &Words, all: &[Pot], z: f32) {
    let mut p = Pen { px, t };
    for (i, o) in all.iter().enumerate() {
        let x = (i as f32 - (all.len() as f32 - 1.0) / 2.0) * ROW;
        { let mut q = p.at(x, -66.0, 0.0, o.size); flower(&mut q, o.step, o.dry, o.colour) }
        let clay = [(238, 120, 80), (72, 158, 204), (150, 104, 226), (52, 178, 140)][o.clay % 4];
        p.fade(oval(x, 1.0, 44.0, 5.0), INK, 0.16);
        p.fill(path(&format!("M{} -64L{} -64L{} -4Q{} 0 {} 0L{} 0Q{} 0 {} -4Z", x - 45.0, x + 45.0, x + 37.0, x + 36.0, x + 31.0, x - 31.0, x - 36.0, x - 37.0)), clay);
        p.fill(boxy(x - 50.0, -76.0, 100.0, 20.0, 8.0), mix(clay, WHITE, 0.24));
        let l = words.lines(&o.name, 15.0, 74.0, 2);
        for (k, w) in l.iter().enumerate() { let f = 15.0 * z; let wide = words.wide(w, f); let mut at = Point::from_xy(x, if l.len() == 1 { -24.0 } else { -33.0 + 17.0 * k as f32 }); p.t.map_point(&mut at); words.write(p.px, w, f, at.x - wide / 2.0, at.y, WHITE, 1.0) }
        // Done today, or it would like some water.
        if o.done { p.dot(x + 42.0, -80.0, 13.0, WHITE); p.dot(x + 42.0, -80.0, 10.5, LEAF); p.line(&format!("M{} -80L{} -76L{} -85", x + 37.0, x + 41.0, x + 47.5), WHITE, 3.6) }
        else { p.dot(x + 42.0, -80.0, 13.0, WHITE); p.fill(path(&format!("M{0} -90Q{1} -78 {1} -76Q{1} -70 {0} -70Q{2} -70 {2} -76Q{2} -78 {0} -90Z", x + 42.0, x + 49.0, x + 35.0)), BLUE) }
    }
}
/// One flower. It stands in its pot at y = 0, and hangs its head when it's dry.
pub fn flower(p: &mut Pen, step: usize, dry: i32, c: Rgb) {
    let green = mix(LEAF, (196, 178, 92), dry as f32 * 0.25);
    let leaf = |p: &mut Pen, x: f32, y: f32, deg: f32, l: f32| { let mut q = p.at(x, y, deg, 1.0); q.fill(path(&format!("M0 0C{0} -{1} {0} -{2} 0 -{l}C-{0} -{2} -{0} -{1} 0 0Z", l * 0.36, l * 0.3, l * 0.75)), green) };
    if step == 0 { p.fill(oval(0.0, 0.0, 36.0, 9.0), (126, 84, 60)); p.at(0.0, -7.0, 20.0, 1.0).fill(oval(0.0, 0.0, 6.0, 9.0), (214, 168, 110)); return }
    let sag = dry as f32 * 12.0;
    if step == 1 { for d in [-1.0, 1.0] { leaf(p, 0.0, -10.0, d * (42.0 + sag), 30.0) } p.line("M0 0L0 -14", green, 6.0); return }
    let up = [0.0, 0.0, 52.0, 84.0, 100.0, 118.0, 126.0][step.min(6)];
    // The head sinks to one side.
    let k = dry as f32 / 3.0;
    let (hx, hy) = (46.0 * k, -up + 52.0 * k * k * (up / 126.0) + 6.0 * k);
    p.line(&format!("M0 2Q{} {} {hx} {hy}", -6.0 * k, -up * 1.02), green, 7.0);
    let q = |v: f32| { let w = 1.0 - v; (2.0 * v * w * -6.0 * k + v * v * hx, 2.0 * v * w * -up * 1.02 + v * v * hy) };
    for (i, v) in [0.22, 0.36, 0.55].into_iter().enumerate().take(step.min(4) - 1) { let (x, y) = q(v); let d = if i % 2 == 0 { -1.0 } else { 1.0 }; leaf(p, x, y, d * (58.0 + sag), 34.0 + 4.0 * step as f32 - 5.0 * i as f32) }
    let tip = 78.0 * k;
    let mut h = p.at(hx, hy, tip, 1.0);
    let d = deeper(c);
    match step {
        2 => { let mut n = h.at(0.0, 2.0, 0.0, 1.0); for a in [-26.0, 26.0] { let mut m = n.at(0.0, 0.0, a, 1.0); m.fill(path("M0 0C9 -7 9 -18 0 -24C-9 -18 -9 -7 0 0Z"), green) } }
        3 => { h.fill(path("M0 6C-22 0 -18 -30 0 -40C18 -30 22 0 0 6Z"), d); h.fill(path("M0 4C-16 -2 -13 -28 0 -37C13 -28 16 -2 0 4Z"), c); h.fill(path("M-15 2Q-13 -14 -4 -8Q0 -16 4 -8Q13 -14 15 2Q0 12 -15 2Z"), green) }
        _ => {
            let r = [18.0, 25.0, 28.0][(step - 4).min(2)];
            let mut n = h.at(0.0, -r * 0.5, 0.0, 1.0);
            if step >= 6 { for i in 0..8 { let a = (i as f32 * 45.0 + 22.5).to_radians(); n.dot(r * 1.12 * a.cos(), r * 1.12 * a.sin(), r * 0.56, d) } }
            for i in 0..8 { let a = (i as f32 * 45.0).to_radians(); n.dot(r * 0.98 * a.cos(), r * 0.98 * a.sin() + 1.6, r * 0.52, d) }
            for i in 0..8 { let a = (i as f32 * 45.0).to_radians(); n.dot(r * 0.98 * a.cos(), r * 0.98 * a.sin(), r * 0.5, c) }
            let core = if c == SUN { ORANGE } else { SUN };
            n.dot(0.0, 0.0, r * 0.82, core);
            for s in [-1.0, 1.0] { if dry > 1 { n.line(&format!("M{} -2L{} -2", s * r * 0.34 - 3.0, s * r * 0.34 + 3.0), INK, 2.8) } else { n.dot(s * r * 0.34, -r * 0.12, r * 0.12, INK) } n.dot(s * r * 0.54, r * 0.18, r * 0.11, PINK) }
            n.line(&if dry > 1 { format!("M{} {}Q0 {} {} {}", -r * 0.2, r * 0.34, r * 0.14, r * 0.2, r * 0.34) } else { format!("M{} {}Q0 {} {} {}", -r * 0.24, r * 0.16, r * 0.46, r * 0.24, r * 0.16) }, INK, 2.8);
        }
    }
    // After forty days a butterfly lives there.
    if step >= 6 && dry == 0 { let mut b = p.at(-42.0, -132.0, -18.0, 1.0); for s in [-1.0, 1.0] { b.fill(oval(s * 9.0, -5.0, 9.0, 8.0), BLUE); b.fill(oval(s * 7.0, 6.0, 6.5, 6.0), (130, 190, 255)) } b.line("M0 -9L0 10", INK, 3.6) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notes_come_back_the_same() {
        let all = vec![Stick { colour: 3, x: -200, y: 40, by: Some(1), text: "Buy milk | and eggs".into() }, Stick { colour: 0, x: 5, y: 6, by: None, text: "x".into() }];
        let t = join(&all);
        let back = sticks(&t);
        assert_eq!(back[0].text, "Buy milk / and eggs");
        assert_eq!((back[0].x, back[0].by, back[1].by, back.len()), (-200, Some(1), None, 2));
        assert_eq!(sticks("nonsense|1 2 h|9 1 1 - ok").len(), 1);
    }
    #[test]
    fn habits_count_days() {
        let mut h = habits("0 0 0 Read").remove(0);
        h.tick(100); assert_eq!((h.total, h.streak, h.last), (1, 1, 100));
        h.tick(100); assert_eq!((h.total, h.streak, h.done(100)), (0, 0, false));
        h.tick(100); h.tick(101); assert_eq!((h.total, h.streak), (2, 2));
        // Taken back, and done again: the same as before.
        h.tick(101); assert_eq!((h.total, h.streak, h.last), (1, 1, 100)); h.tick(101); assert_eq!(h.streak, 2);
        assert_eq!((h.thirst(101), h.thirst(102), h.thirst(103), h.thirst(140)), (0, 0, 1, 3));
        h.tick(105); assert_eq!((h.total, h.streak), (3, 1));
        assert_eq!((grown(0), grown(1), grown(3), grown(39), grown(40)), (0, 1, 2, 5, 6));
        assert_eq!((next(1), next(40)), (Some(2), None));
    }
}
