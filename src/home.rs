//! What's around them: a sofa, a plant and lights, a baby, presents, what they painted, and their diary.
use crate::act::{pose, Beat, Mood};
use crate::art;
use crate::days;
use crate::life::App;
use crate::puppet::*;
use crate::sound::Say;
use crate::toys::{self, Toy};
use tiny_skia::*;
use windows::Win32::Foundation::HWND;

pub struct Pet { toy: Toy, px: Pixmap, x: f32, to: f32, pose: Pose, mood: Mood, since: f32, until: f32, blink: f32, drawn: Vec<i32> }
#[derive(Default)]
pub struct Home {
    sofa: Option<Toy>, plant: Option<Toy>, lights: Option<Toy>, pub pet: Option<Pet>,
    gift: Option<(Toy, f32, f32, Option<f32>)>, picture: Option<(Toy, f32, f32, u32, f32)>,
    drag: Option<(u8, f32)>, pub sofa_x: Option<f32>, looked: f32, pub next_gift: f32,
    clip: Vec<Pixmap>, clip_on: Option<(f32, f32)>,
}
/// Where the diary is.
fn diary() -> Option<std::path::PathBuf> { Some(std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("ChuckAndHolly").join("diary.txt")) }
/// The newest first: day, time and what happened.
pub fn pages() -> Vec<(String, String, String)> {
    let t = diary().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    t.lines().rev().filter_map(|l| { let mut p = l.splitn(3, '|'); Some((p.next()?.into(), p.next()?.into(), p.next()?.into())) }).collect()
}
pub fn forget() { if let Some(f) = diary() { let _ = std::fs::remove_file(f); } }
impl App {
    /// A line in their diary, on this PC only.
    pub fn log_day(&mut self, what: &str) {
        let Some(f) = diary().filter(|_| self.keep.diary == 1) else { return };
        let n = days::now();
        let mut all: Vec<String> = std::fs::read_to_string(&f).unwrap_or_default().lines().map(String::from).collect();
        let day = format!("{}-{:02}-{:02}", n.y, n.m, n.d);
        // Not the same thing over and over.
        if all.iter().rev().take(6).any(|l| l.starts_with(&day) && l.ends_with(&format!("|{what}"))) { return }
        all.push(format!("{day}|{:02}:{:02}|{}", n.hour, n.min, what.replace(['\n', '|'], " ")));
        let from = all.len().saturating_sub(300);
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        let _ = std::fs::write(f, all[from..].join("\n") + "\n");
    }
    /// The things you put there, and the ones that come by themselves.
    pub fn homely(&mut self, dt: f32, now: f32) {
        let hide = self.asleep_or_full();
        let s = self.pals[0].scale(self.keep.scale);
        let (area, floor, dpi) = (self.pals[0].area(), self.pals[0].floor(), self.pals[0].dpi);
        let (l, r) = (area.left as f32, area.right as f32);
        let d = self.keep.decor;
        let mid = (self.pals[0].home + self.pals[1].home) / 2.0;
        let wins = [self.pals[0].win, self.pals[1].win];
        let mut h = std::mem::take(&mut self.homes);
        let made = |t: &mut Option<Toy>, on: bool, name: &'static str, press: bool| { if on && t.is_none() { *t = Toy::new(name, press); return t.is_some() } if !on { *t = None } false };
        let fresh = made(&mut h.lights, d & 4 != 0 && !hide, "lights", false) as u8 + made(&mut h.plant, d & 2 != 0 && !hide, "plant", true) as u8 + made(&mut h.sofa, d & 1 != 0 && !hide, "sofa", true) as u8;
        let sofa = if self.keep.sofa_x == -1 { mid } else { self.keep.sofa_x as f32 }.clamp(l + 250.0 * s, (r - 250.0 * s).max(l + 250.0 * s));
        h.sofa_x = h.sofa.as_ref().map(|_| sofa);
        if let Some(t) = &mut h.sofa { t.show(sofa, floor, (244.0, 214.0), (488.0, 220.0), s, &[], toys::sofa) }
        if let Some(t) = &mut h.plant { let x = if self.keep.plant_x == -1 { mid + 330.0 * s } else { self.keep.plant_x as f32 }.clamp(l + 60.0 * s, r - 60.0 * s); t.show(x, floor, (120.0, 220.0), (240.0, 224.0), s, &[], toys::plant) }
        if let Some(t) = &mut h.lights { let on = (now * 1.1) as i32 % 3; t.show(mid, floor, (330.0, 350.0), (660.0, 356.0), s, &[on], |px, t| toys::lights(px, t, 620.0, on)) }
        // Behind them, but now and then a window comes back in front of everything.
        if fresh > 0 || now - h.looked > 20.0 { h.looked = now; for t in [&h.lights, &h.plant, &h.sofa].into_iter().flatten() { t.below(wins[1]); t.below(wins[0]) } }
        self.baby(&mut h, now, dt, s, floor, (l, r), hide);
        // A present. It waits until you open it.
        if h.gift.is_none() && now > h.next_gift && !hide && self.play.is_none() && self.keep.gifts == 1 { if h.next_gift == 0.0 { h.next_gift = now + 2400.0 + 3600.0 * self.dice() } else if let Some(t) = Toy::new("gift", true) { let x = (mid - 330.0 * s).clamp(l + 60.0 * s, r - 60.0 * s); h.gift = Some((t, x, now, None)); h.next_gift = now + 7200.0 + 7200.0 * self.dice(); let i = self.speaker(); if self.free(i) { self.pals[i].face(-1.0); self.pals[i].start(Mood::Point, now, 2.4); self.pals[i].speak("Ooh, a present!", now, 3.0) } } }
        if let Some((t, x, from, open)) = &mut h.gift {
            let q = open.map_or(0.0, |o| ((now - o) * 3.0).min(1.0));
            let wobble = if open.is_none() && (now - *from) % 6.0 < 0.5 { 4.0 * ((now - *from) * 40.0).sin() } else { 0.0 };
            if hide { t.hide() } else { t.show(*x + wobble * s, floor - (now - *from - 0.35).min(0.0).abs() * 900.0 * s, (60.0, 130.0), (120.0, 138.0), s, &[(q * 20.0) as i32], |px, t| toys::present(px, t, q)) }
            if open.is_some_and(|o| now - o > 2.6) { h.gift = None }
        }
        if let Some((t, x, y, seed, from)) = &mut h.picture {
            let (seed, a, b) = (*seed, skin(self.keep.colour(true)), skin(self.keep.colour(false)));
            if hide { t.hide() } else { t.show(*x, *y, (154.0, 120.0), (308.0, 240.0), s, &[seed as i32], |px, t| toys::picture(px, t, seed, a, b)) }
            if now - *from > 90.0 { h.picture = None }
        }
        // A clip of three seconds, fifteen pictures a second.
        if let Some((from, last)) = h.clip_on {
            if now - last >= 1.0 / 15.0 { h.clip_on = Some((from, now)); if let Some(p) = self.group(0.62) { h.clip.push(p) } }
            if h.clip.len() >= 45 {
                h.clip_on = None;
                let all = std::mem::take(&mut h.clip);
                let (at, i) = (art::place("Chuck and Holly", "gif", days::now()), self.speaker());
                // Packing it takes a moment, and they shouldn't stop for that.
                if let Some(f) = at { std::thread::spawn(move || { if let Some(b) = art::gif(&all, 7) { let _ = std::fs::write(f, b); } }); self.pals[i].speak("That’s a wrap! It’s in your pictures", now, 3.4); self.log_day("You made a clip of us") }
            }
        }
        let _ = dpi;
        self.homes = h;
    }
    /// The baby goes where they go, sleeps when they sleep, and hops when you touch it.
    #[allow(clippy::too_many_arguments)]
    fn baby(&mut self, h: &mut Home, now: f32, dt: f32, s: f32, floor: f32, (l, r): (f32, f32), hide: bool) {
        if self.keep.pet == 0 || hide { h.pet = None; return }
        let body = (self.keep.pet - 1).clamp(0, BODIES.len() as i32 - 1) as usize;
        let (d, e) = (self.dice(), self.dice());
        if h.pet.is_none() { let Some(toy) = Toy::new("baby", true) else { return }; let x = self.pals[0].home + 150.0 * s; h.pet = Some(Pet { toy, px: Pixmap::new(1, 1).expect("a dot"), x, to: x, pose: Pose::default(), mood: Mood::Hop, since: now, until: now + 1.6, blink: now, drawn: vec![] }) }
        let Some(p) = &mut h.pet else { return };
        let base = self.pals[self.speaker()].mood;
        let set = |p: &mut Pet, m: Mood, long: f32| { p.mood = m; p.since = now; p.until = now + long };
        if now > p.until {
            let beside = self.pals[if d < 0.5 { 0 } else { 1 }].x + (e - 0.5) * 420.0 * s;
            if base == Mood::Sleep { set(p, Mood::Sleep, 6.0) } else if matches!(base, Mood::Dance | Mood::Sing) { set(p, Mood::Dance, 5.0) }
            else if d < 0.34 && self.keep.walk == 1 { p.to = beside.clamp(l + 40.0 * s, r - 40.0 * s); set(p, Mood::Walk, 20.0) }
            else if d < 0.44 { set(p, Mood::Hop, 1.7) } else if d < 0.52 { set(p, Mood::Giggle, 1.8) } else { set(p, Mood::Idle, 4.0 + 9.0 * e) }
        }
        let way = if p.to < p.x { -1.0 } else { 1.0 };
        if p.mood == Mood::Walk { let step = 80.0 * s * dt; if (p.to - p.x).abs() <= step { p.x = p.to; set(p, Mood::Idle, 5.0) } else { p.x += step * way } }
        let mut to = pose(p.mood, now - p.since, now + 0.7, true, body, Beat { on: p.mood == Mood::Dance, ..self.beat() }, way);
        to.phones = 0.0;
        if now > p.blink { p.blink = now + 2.0 + 3.0 * e }
        p.pose.glide(&to, 1.0 - (-dt * 14.0).exp());
        p.pose.blink = if p.blink - now < 0.12 { 1.0 } else { 0.0 };
        let k = s * 0.44;
        let mut key = p.pose.key(k);
        key.push(body as i32);
        let (w, u) = ((ROOM.2 * k).ceil() as u32, (ROOM.3 * k).ceil() as u32);
        if key != p.drawn || p.px.width() != w {
            if p.px.width() != w || p.px.height() != u { if let Some(n) = Pixmap::new(w, u) { p.px = n } } else { p.px.fill(Color::TRANSPARENT) }
            draw(&mut p.px, 0.0, &Look { girl: self.keep.pet % 2 == 0, body, skin: BODIES[body].own().map_or(9, |o| o.0), mouth: 1, ..Default::default() }, &p.pose, &[], None, None, 9, &self.words, k);
            p.drawn = key.clone();
        }
        let px = &p.px;
        p.toy.show(p.x, floor, (-ROOM.0 * 0.44, -ROOM.1 * 0.44), (ROOM.2 * 0.44, ROOM.3 * 0.44), s, &key, |to, _| { to.draw_pixmap(0, 0, px.as_ref(), &Default::default(), Transform::identity(), None) });
    }
    /// The mouse on one of these. True if it was one.
    pub fn home_toy(&mut self, w: HWND, kind: u8, x: f32, _y: f32) -> bool {
        let now = self.now;
        let mut h = std::mem::take(&mut self.homes);
        let is = |t: &Option<Toy>| t.as_ref().is_some_and(|t| t.win == w);
        let mut mine = true;
        if is(&h.sofa) || is(&h.plant) {
            let which = is(&h.plant) as u8;
            match kind {
                0 => h.drag = Some((which, x)),
                1 => if let Some((k, from)) = h.drag { let at = if k == 0 { &mut self.keep.sofa_x } else { &mut self.keep.plant_x }; if *at == -1 { *at = x as i32 } else { *at += (x - from) as i32 } h.drag = Some((k, x)) },
                _ => { h.drag = None; self.keep.save() }
            }
        } else if h.pet.as_ref().is_some_and(|p| p.toy.win == w) {
            if kind == 0 { if let Some(p) = &mut h.pet { p.mood = if p.mood == Mood::Sleep { Mood::Yawn } else if (now as i32) % 2 == 0 { Mood::Love } else { Mood::Hop }; p.since = now; p.until = now + 2.0 } self.loud(Say::Giggle, 0) }
        } else if h.gift.as_ref().is_some_and(|g| g.0.win == w) {
            if let (0, Some(g)) = (kind, &mut h.gift) { if g.3.is_none() { g.3 = Some(now); self.unwrap(now) } }
        } else if h.picture.as_ref().is_some_and(|g| g.0.win == w) {
            if let (0, Some((_, _, _, seed, _))) = (kind, &h.picture) { let seed = *seed; h.picture = None; self.save_painting(seed) }
        } else { mine = false }
        self.homes = h;
        mine
    }
    fn unwrap(&mut self, now: f32) {
        let i = self.speaker();
        self.loud(Say::Tada, i);
        self.closer(2);
        match (self.dice() * 5.0) as i32 {
            0 => { let f = (self.dice() * 12.0) as u8 % 12; self.feed(f); self.pals[i].speak(&format!("{} for everyone!", FOODS[f as usize]), now, 3.0) }
            1 => { let t = self.words_now(); for p in &mut self.pals { p.start(Mood::Love, now, 3.0) } self.pals[i].speak(&t, now, 5.0) }
            2 => { for p in &mut self.pals { p.start(Mood::Dance, now, 6.0) } self.pals[i].speak("Party!", now, 2.4) }
            3 => { for p in &mut self.pals { p.start(Mood::Juggle, now, 4.0) } self.pals[i].speak("Juggling balls!", now, 2.6) }
            _ => { for p in &mut self.pals { p.start(Mood::Cheer, now, 3.0) } self.pals[i].speak("It’s full of confetti!", now, 2.8) }
        }
        self.log_day("You opened a present");
    }
    pub fn give_gift(&mut self) { self.homes.next_gift = 0.001 }
    /// One of them paints something for you, and holds it up.
    pub fn paint_for_you(&mut self) {
        let (now, i) = (self.now, self.speaker());
        self.pals[i].start(Mood::Paint, now, 6.4);
        self.pals[i].speak("Don’t look yet!", now, 2.4);
        self.painted = Some((now + 6.4, i));
    }
    pub fn painting_done(&mut self, i: usize) {
        let now = self.now;
        let s = self.pals[i].scale(self.keep.scale);
        let seed = (self.dice() * 1.0e7) as u32;
        if let Some(t) = Toy::new("picture", true) { let p = &self.pals[i]; let (x, y) = (p.x.clamp(p.area().left as f32 + 170.0 * s, p.area().right as f32 - 170.0 * s), p.y - 430.0 * s); self.homes.picture = Some((t, x, y, seed, now)) }
        self.pals[i].start(Mood::Cheer, now, 1.6);
        self.pals[i].then(Mood::Proud, 3.0);
        self.later(0.4, i, "For you! Click it", 5.0);
        self.loud(Say::Tada, i);
        let who = self.name(i);
        self.log_day(&format!("{who} painted a picture for you"));
    }
    fn save_painting(&mut self, seed: u32) {
        let (now, i) = (self.now, self.speaker());
        let Some(mut px) = Pixmap::new(1232, 960) else { return };
        toys::picture(&mut px, Transform::from_translate(154.0, 120.0).post_scale(4.0, 4.0), seed, skin(self.keep.colour(true)), skin(self.keep.colour(false)));
        let ok = art::place("Painting", "png", days::now()).is_some_and(|f| px.save_png(f).is_ok());
        self.pals[i].speak(if ok { "It’s in your pictures now" } else { "I couldn’t save it" }, now, 3.4);
    }
    /// Both of them as they are now, side by side.
    fn group(&self, k: f32) -> Option<Pixmap> {
        let s = k;
        let (w, h) = (((ROOM.2 * 1.72) * s) as u32, (ROOM.3 * 0.96 * s) as u32);
        let mut out = art::stage(w, h)?;
        let two = self.keep.who == 0;
        for i in 0..2 {
            if !self.here_i(i) { continue }
            let mut px = Pixmap::new((ROOM.2 * s) as u32, (ROOM.3 * s) as u32)?;
            let (look, o, specks) = self.pals[i].picture(self.look(i == 0));
            // What the settings call left is where they stand on the screen.
            let left = (self.pals[0].x <= self.pals[1].x) == (i == 0);
            draw(&mut px, 0.0, &look, &o, specks, None, None, 9, &self.words, s);
            let x = if !two { 0.5 } else if left { 0.29 } else { 0.71 };
            out.draw_pixmap((x * w as f32 + ROOM.0 * s) as i32, h as i32 - (ROOM.3 * s) as i32 + (18.0 * s) as i32, px.as_ref(), &Default::default(), Transform::identity(), None);
        }
        Some(out)
    }
    pub fn take_photo(&mut self) {
        let (now, i) = (self.now, self.speaker());
        // A moment to smile first.
        for p in &mut self.pals { p.start(Mood::Photo, now, 2.0) }
        self.pals[i].speak("Cheese!", now, 1.6);
        self.snap = Some(now + 0.9);
    }
    pub fn photo_now(&mut self) {
        let (now, i) = (self.now, self.speaker());
        let ok = self.group(2.0).zip(art::place("Chuck and Holly", "png", days::now())).is_some_and(|(p, f)| p.save_png(f).is_ok());
        self.pals[i].speak(if ok { "It’s in your pictures" } else { "I couldn’t save it" }, now, 3.0);
        self.log_day("You took a photo of us");
    }
    pub fn film_them(&mut self) { let now = self.now; self.homes.clip.clear(); self.homes.clip_on = Some((now, 0.0)); for p in &mut self.pals { p.start(Mood::Dance, now, 3.4) } }
}
