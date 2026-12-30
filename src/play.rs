//! Games with them. Each has its own small windows and its own rules, and ends when you close its sign or stop playing.
use crate::act::Mood;
use crate::desk;
use crate::life::App;
use crate::puppet::*;
use crate::sound::Say;
use crate::toys::{self, Toy};
use windows::Win32::Foundation::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Game { Basket, Clock, Fetch, Football, Balloon, Bowling, Seek, Holes, Tic, Snacks, Rope, Fish, /// Five shots each against one of them: 0 is Holly and 1 is Chuck.
    Duel(u8) }
/// Their names, and how each is played.
pub const GAMES: [(Game, &str, &str); 14] = [
    (Game::Basket, "Basketball", "Pull the ball back like a slingshot, aim and let go. They shoot too, and block"),
    (Game::Clock, "Basketball, one minute", "As many as you can. After three the hoop starts to move"),
    (Game::Fetch, "Fetch", "Throw the ball anywhere. One of them brings it back"),
    (Game::Football, "Football", "Five shots at the goal, and one of them keeps it"),
    (Game::Balloon, "Balloon", "Touch it with your mouse. Together you keep it in the air"),
    (Game::Bowling, "Bowling", "Pull and roll the ball. One of them is a pin"),
    (Game::Seek, "Hide and seek", "They hide behind your windows. Click them when you see them"),
    (Game::Holes, "Whack-a-monster", "Click them when they pop out of a hole"),
    (Game::Tic, "Tic-tac-toe", "You’re the hearts, they’re the stars"),
    (Game::Snacks, "Catch the snacks", "Move your mouse, and one of them runs along. No chillies!"),
    (Game::Rope, "Tug of war", "Take the red ring and pull, again and again"),
    (Game::Fish, "Fishing", "Click the float when it dips"),
    (Game::Duel(0), "Duel with Holly", "Five shots each, from five places. From far away it counts three"),
    (Game::Duel(1), "Duel with Chuck", "Five shots each, from five places. From far away it counts three"),
];
#[derive(Clone, Copy, Default, Debug)]
pub struct Ball { x: f32, y: f32, vx: f32, vy: f32, turn: f32, /// What it has touched since it was let go: a window, the board or the floor.
    window: bool, board: bool, floor: bool, scored: bool, still: f32 }
/// Falls, bounces and rolls. All in steps that are so small that it can't fly through anything.
fn fly(b: &mut Ball, dt: f32, s: f32, dpi: f32, r: f32, area: RECT, tops: &[(f32, f32, f32)], rim: Option<(f32, f32, f32)>, sounds: &mut bool) -> bool {
    let (g, mut hit) = (2600.0 * s, false);
    let n = (dt / 0.004).ceil().max(1.0);
    let h = dt / n;
    for _ in 0..n as i32 {
        let was = b.y;
        b.vy += g * h; b.x += b.vx * h; b.y += b.vy * h;
        b.turn += b.vx * h / r * 57.0;
        let (a, z) = (area.left as f32 + r, area.right as f32 - r);
        if b.x < a || b.x > z { b.x = b.x.clamp(a, z); if b.vx.abs() > 200.0 * s { *sounds = true } b.vx *= -0.62 }
        if let Some((rx, ry, side)) = rim {
            // The board, two ends of the rim, and between them a point.
            let bx = rx - side * 88.0 * s;
            if (b.x - bx).abs() < r + 7.0 * s && b.y > ry - 132.0 * s && b.y < ry + 20.0 * s && (b.x - bx) * side > -r { b.x = bx + side * (r + 7.0 * s); if b.vx * side < 0.0 { if b.vx.abs() > 150.0 * s { *sounds = true } b.vx *= -0.58; b.board = true } }
            for e in [-47.0, 47.0] {
                let (dx, dy) = (b.x - (rx + e * s), b.y - ry);
                let d = dx.hypot(dy);
                if d < r + 5.0 * s && d > 0.01 { let (nx, ny) = (dx / d, dy / d); let v = b.vx * nx + b.vy * ny; if v < 0.0 { b.vx -= 1.55 * v * nx; b.vy -= 1.55 * v * ny; if v < -150.0 * s { *sounds = true } } b.x = rx + e * s + nx * (r + 5.0 * s); b.y = ry + ny * (r + 5.0 * s) }
            }
            if was <= ry && b.y > ry && b.vy > 0.0 && (b.x - rx).abs() < 42.0 * s && !b.scored { b.scored = true; hit = true; b.vx *= 0.35; b.vy *= 0.55 }
        }
        for (l, e, top) in tops { if b.vy > 0.0 && was + r <= *top + 1.0 && b.y + r > *top && b.x > *l && b.x < *e { b.y = top - r; b.window = true; if b.vy > 170.0 * s { *sounds = true; b.vy *= -0.6 } else { b.vy = 0.0 } b.vx *= 0.985 } }
        let floor = area.bottom as f32 - r;
        if b.y >= floor { b.y = floor; b.floor = true; if b.vy > 170.0 * s { *sounds = b.vy > 330.0 * s; b.vy *= -0.62 } else { b.vy = 0.0 } b.vx *= 1.0 - 0.95 * h }
    }
    let _ = dpi;
    if b.vx.hypot(b.vy) < 16.0 * s { b.still += dt } else { b.still = 0.0 }
    hit
}
/// How fast it has to leave so that it comes down there after `t` seconds.
fn throw_to(dx: f32, dy: f32, t: f32, g: f32) -> (f32, f32) { (dx / t, dy / t - g * t / 2.0) }
/// How far you can pull it back: less than it's above the floor, so there's always room for your mouse.
const PULL: f32 = 200.0;
/// How high they hold the ball for you, and how high it lies for football.
const HIGH: f32 = 322.0;
const TEE: f32 = 214.0;
/// Where a slingshot sends it.
fn sling(dx: f32, dy: f32, s: f32) -> (f32, f32) { let l = dx.hypot(dy).max(0.01); let k = l.min(PULL * s) / l; (-dx * k * 12.0, -dy * k * 12.0) }
/// The five places of a duel: how far from the pole, and what it counts there.
const SPOTS: [(f32, i32); 5] = [(400.0, 2), (520.0, 2), (650.0, 2), (800.0, 3), (960.0, 3)];
const LINES: [[usize; 3]; 8] = [[0, 1, 2], [3, 4, 5], [6, 7, 8], [0, 3, 6], [1, 4, 7], [2, 5, 8], [0, 4, 8], [2, 4, 6]];
fn three(b: &[u8; 9]) -> Option<(u8, [usize; 3])> { LINES.iter().find(|l| b[l[0]] != 0 && b[l[0]] == b[l[1]] && b[l[1]] == b[l[2]]).map(|l| (b[l[0]], *l)) }
/// Their move: they win if they can, stop you if they must, and now and then they don't look.
fn answer(b: &[u8; 9], dice: f32, sleepy: bool) -> Option<usize> {
    let free: Vec<usize> = (0..9).filter(|i| b[*i] == 0).collect();
    let makes = |who: u8| free.iter().copied().find(|i| { let mut n = *b; n[*i] = who; three(&n).is_some() });
    if !sleepy { if let Some(i) = makes(2).or_else(|| makes(1)) { return Some(i) } if b[4] == 0 { return Some(4) } }
    free.get(((dice * free.len() as f32) as usize).min(free.len().saturating_sub(1))).copied()
}

pub struct Play {
    pub game: Game, sign: Toy, toys: Vec<Toy>, from: f32, touched: f32, at: f32, step: u8, over: Option<f32>,
    ball: Ball, held: Option<(f32, f32)>, mouse: (f32, f32), mouse_v: (f32, f32), mouse_at: f32,
    /// Yours and theirs.
    score: [i32; 2], best: bool, side: f32, x: f32, y: f32, who: usize, n: i32, swing: f32,
    board: [u8; 9], line: Option<[usize; 3]>, things: Vec<(f32, f32, f32, f32)>, words: (String, String), s: f32, /// One of them carries the ball, so it isn't drawn by itself.
    carried: bool,
}
impl App {
    /// Fast enough that nobody has to wait for them.
    fn hurry(&self, i: usize, x: f32, s: f32) -> f32 { ((self.pals[i].x - x).abs() / s / 1.4).clamp(280.0, 900.0) }
    fn unit(&self) -> f32 { self.pals[0].scale(self.keep.scale) }
    pub fn stop(&mut self) {
        if self.play.take().is_none() { return }
        let now = self.now;
        for i in 0..2 { let p = &mut self.pals[i]; p.free_again(); if p.sulk.is_none() && p.act_is_game() { p.quiet() } }
        self.next_tale_in(30.0);
        self.walk_home(now);
        self.keep.save();
    }
    pub fn begin(&mut self, g: Game) {
        self.stop();
        self.end_tale();
        self.bed = false;
        self.rest = None;
        let (now, s) = (self.now, self.unit());
        let who = if self.keep.who == 2 { 1 } else { 0 };
        let g = match g { Game::Duel(_) if self.keep.who != 0 => Game::Duel(who as u8), g => g };
        let (r, floor) = (self.pals[0].area(), self.pals[0].floor());
        // Someone's on another screen: they come over.
        if self.pals[1].area() != r { self.pals[1].come_to((r.left + r.right) as f32 / 2.0, floor - 20.0) }
        for i in 0..2 { let home = self.pals[i].home; let p = &mut self.pals[i]; p.free_again(); if p.travels() { continue } p.drop_in(); p.quiet(); if p.perch.is_some() && g != Game::Fish { p.hop_down(home) } }
        let mid = (self.pals[0].x + self.pals[1].x) / 2.0;
        // The far side from where they stand.
        let side = if mid > (r.left + r.right) as f32 / 2.0 { 1.0 } else { -1.0 };
        let Some(sign) = Toy::new("sign", true) else { return };
        let list: &[(&'static str, bool)] = match g {
            Game::Basket | Game::Clock | Game::Duel(_) => &[("hoop", false), ("ball", true), ("aim", false)], Game::Football => &[("goal", false), ("ball", true), ("aim", false), ("tee", false)], Game::Bowling => &[("pins", false), ("ball", true), ("aim", false)],
            Game::Fetch => &[("ball", true), ("aim", false)], Game::Balloon => &[("balloon", true)], Game::Seek => &[], Game::Holes => &[("holes", false)], Game::Tic => &[("tic", true)],
            Game::Snacks => &[("snack0", false), ("snack1", false), ("snack2", false), ("snack3", false)], Game::Rope => &[("ring", true), ("rope", false)], Game::Fish => &[("float", true)],
        };
        let toys: Vec<Toy> = list.iter().filter_map(|(n, p)| Toy::new(n, *p)).collect();
        if toys.len() != list.len() { return }
        // Things behind them, and what you take in front.
        if matches!(g, Game::Holes | Game::Football | Game::Basket | Game::Clock | Game::Duel(_)) { toys[0].below(self.pals[1].win); toys[0].below(self.pals[0].win) }
        let mut p = Play { game: g, sign, toys, from: now, touched: now, at: now, step: 0, over: None, ball: Ball::default(), held: None, mouse: (0.0, 0.0), mouse_v: (0.0, 0.0), mouse_at: now, score: [0, 0], best: false, side, x: 0.0, y: 0.0, who, n: 0, swing: 0.0, board: [0; 9], line: None, things: vec![], words: Default::default(), s, carried: false };
        let (l, z) = (r.left as f32, r.right as f32);
        let edge = if side > 0.0 { l } else { z };
        p.x = edge + side * 20.0 * s;
        p.y = (floor - 640.0 * s).max(r.top as f32 + 190.0 * s);
        p.ball = Ball { x: (edge + side * 620.0 * s).clamp(l + 80.0 * s, z - 80.0 * s), y: floor - 420.0 * s, ..Default::default() };
        note_game(now, g);
        let hello = match g { Game::Basket => "You first!", Game::Clock => "Ready, steady, go!", Game::Fetch => "Throw it, throw it!", Game::Football => "Nothing gets past me", Game::Balloon => "Don’t let it fall!", Game::Bowling => "Wait, I’m a what?", Game::Seek => "Count to three!", Game::Holes => "Catch us if you can!", Game::Tic => "You begin", Game::Snacks => "I’m so hungry!", Game::Rope => "We’re stronger than you!", Game::Fish => "Shh, they’ll hear you", Game::Duel(_) => "Let’s see what you’ve got!" };
        let keeper = 1 - who;
        match g {
            Game::Football => { p.who = if self.here_i(1) { 1 } else { 0 }; p.n = 5 }
            Game::Bowling => { p.who = if self.here_i(1) { 1 } else { 0 }; p.n = 6; p.ball.x = edge + side * 1150.0 * s; p.ball.x = p.ball.x.clamp(l + 80.0 * s, z - 80.0 * s); p.things = vec![(0.0, 0.0, 0.0, 0.0); 5] }
            Game::Balloon => { p.ball = Ball { x: mid, y: floor - 620.0 * s, ..Default::default() } }
            Game::Tic => { p.x = (mid - side.signum() * 380.0 * s).clamp(l + 170.0 * s, z - 170.0 * s); p.y = floor - 190.0 * s }
            Game::Holes => { p.x = mid.clamp(l + 620.0 * s, (z - 620.0 * s).max(l + 620.0 * s)) }
            Game::Duel(o) => p.who = o as usize,
            Game::Rope => { p.x = mid; p.ball.x = mid + side * -1.0 * 0.0 }
            _ => {}
        }
        let _ = keeper;
        if let Game::Football = g { p.ball = tee(&p, floor, s, 0.4) }
        let who = if let Game::Duel(o) = g { o as usize } else { who };
        self.pals[who].speak(hello, now, 2.6);
        self.play = Some(p);
    }
    fn note_best(&mut self, g: Game, n: i32) -> bool {
        let k = match g { Game::Clock => &mut self.keep.best_hoop, Game::Balloon => &mut self.keep.best_balloon, Game::Snacks => &mut self.keep.best_snack, Game::Holes => &mut self.keep.best_holes, _ => return false };
        if n > *k { *k = n; self.keep.save(); true } else { false }
    }
    /// It's over: who won, and how they feel about it.
    fn finish(&mut self, p: &mut Play, you: bool, title: &str) {
        let now = self.now;
        p.over = Some(now);
        p.best = self.note_best(p.game, p.score[0]);
        p.words = (title.into(), if p.best { "A new record! Click for another game".into() } else { "Click for another game".into() });
        self.log_day(&format!("You played {}: {title}", GAMES.iter().find(|g| g.0 == p.game).map_or("", |g| g.1).to_lowercase()));
        for i in 0..2 {
            let o = &mut self.pals[i];
            o.free_again();
            if you { if i == p.who { o.start(Mood::Mope, now, 2.6); o.then(Mood::Clap, 2.4) } else { o.start(Mood::Clap, now, 3.0) } } else { o.start(Mood::Cheer, now, 3.4) }
        }
        let who = p.who;
        self.pals[who].speak(if you { "Hmm! Again?" } else { "We won!" }, now, 3.0);
        self.like(who, you, if you { "you won the game" } else { "they won the game" });
        self.loud(if you { Say::Hmph } else { Say::Tada }, who);
        self.closer(1);
    }
    /// Your mouse on one of the toys. `kind` is 0 down, 1 moved and 2 up. `x` and `y` are on the screen.
    pub fn toy(&mut self, win: HWND, kind: u8, x: f32, y: f32) {
        if self.home_toy(win, kind, x, y) || self.note_toy(win, kind, x, y) { return }
        let Some(mut p) = self.play.take() else { return };
        let (now, s) = (self.clock(), p.s);
        let gap = (now - p.mouse_at).max(0.004);
        if kind > 0 { let k = 1.0 - (-gap * 24.0).exp(); p.mouse_v = (p.mouse_v.0 + ((x - p.mouse.0) / gap - p.mouse_v.0) * k, p.mouse_v.1 + ((y - p.mouse.1) / gap - p.mouse_v.1) * k) } else { p.mouse_v = (0.0, 0.0) }
        p.mouse = (x, y);
        p.mouse_at = now;
        if kind != 1 { p.touched = now }
        if win == p.sign.win {
            if kind == 2 {
                let mut r = RECT::default();
                let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowRect(win, &mut r) };
                let again = p.over.is_some() && x < r.right as f32 - 60.0 * p.sign_size();
                let g = p.game;
                self.play = Some(p);
                if again { self.begin(g) } else { self.stop() }
                return;
            }
        } else if p.over.is_none() && p.toys.iter().any(|t| t.win == win) {
            match p.game {
                Game::Basket | Game::Clock | Game::Football | Game::Bowling | Game::Duel(_) if kind == 0 && p.step == 0 => { p.held = Some((p.ball.x, p.ball.y)); self.loud(Say::Pop, p.who) }
                Game::Fetch if kind == 0 && p.step == 0 => { p.held = Some((p.ball.x, p.ball.y)); p.ball.vx = 0.0; p.ball.vy = 0.0 }
                Game::Basket | Game::Clock | Game::Football | Game::Bowling | Game::Duel(_) if kind == 2 => if let Some((bx, by)) = p.held.take() {
                    let (dx, dy) = (x - bx, y - by);
                    // Only touched, not pulled.
                    if dx.hypot(dy) > 30.0 * s {
                        let v = sling(dx, dy, s);
                        p.ball = Ball { x: bx, y: by, vx: v.0, vy: if p.game == Game::Bowling { v.1.max(-260.0 * s).min(0.0) } else { v.1 }, ..Default::default() };
                        (p.step, p.at) = (1, now);
                        self.loud(Say::Whee, 1 - p.who);
                        self.defend(&p, now, s);
                    }
                },
                Game::Fetch if kind == 2 => if p.held.take().is_some() { let v = p.mouse_v; let most = 2600.0 * s; p.ball.vx = v.0.clamp(-most, most); p.ball.vy = v.1.clamp(-most, most); if v.0.hypot(v.1) > 260.0 * s { (p.step, p.at) = (1, now); p.x = p.ball.x } },
                Game::Balloon if p.ball.vy > -120.0 * s => { p.ball.vy = -620.0 * s; p.ball.vx += ((p.ball.x - x) * 6.0).clamp(-260.0 * s, 260.0 * s); p.score[0] += 1; p.touched = now; self.loud(Say::Pop, 0) }
                Game::Tic if kind == 2 && p.step == 0 => {
                    let (c, r) = (((x - p.x) / (90.0 * s) + 1.5).floor(), ((y - p.y) / (90.0 * s) + 1.5).floor());
                    if (0.0..3.0).contains(&c) && (0.0..3.0).contains(&r) { let i = r as usize * 3 + c as usize; if p.board[i] == 0 { p.board[i] = 1; (p.step, p.at) = (1, now); self.loud(Say::Pop, 0) } }
                }
                Game::Rope => match kind { 0 => { p.held = Some((x, y)); p.swing = 0.0 } 2 => p.held = None, _ => {} },
                Game::Fish if kind == 0 => p.held = Some((x, y)),
                _ => {}
            }
        }
        self.play = Some(p);
    }
    /// Somebody stands in the way, or jumps for it.
    fn defend(&mut self, p: &Play, now: f32, s: f32) {
        let d = self.dice();
        match p.game {
            Game::Basket if d < 0.45 && self.here_i(1 - p.who) && self.here_i(p.who) => { let q = &mut self.pals[1 - p.who]; if q.y >= q.floor() - 1.0 { q.leap(0.0, -1350.0 * s, Mood::Block, now) } }
            Game::Football => { let up = p.ball.vy < -900.0 * s && d < 0.75 || d < 0.25; let q = &mut self.pals[p.who]; if q.walks() { return } if up { q.leap(0.0, -1300.0 * s, Mood::Block, now) } else { q.start(Mood::Block, now, 1.6) } }
            _ => {}
        }
    }
    /// Hit by the mouse while a game is on. True if the game wanted that.
    pub fn game_poke(&mut self, i: usize) -> bool {
        let Some(mut p) = self.play.take() else { return false };
        let now = self.now;
        p.touched = now;
        let mut used = false;
        if p.over.is_none() { match p.game {
            Game::Seek if p.step == 1 && self.pals[i].lurks() => {
                used = true;
                let q = &mut self.pals[i];
                q.free_again();
                q.drop_from_here();
                q.start(Mood::Hop, now, 1.6);
                q.speak(["You found me!", "Oh no!", "How did you know?"][(now * 7.0) as usize % 3], now, 2.4);
                self.loud(Say::Giggle, i);
            }
            Game::Holes => { used = true; if self.pals[i].popped(now) { p.score[0] += 1; self.pals[i].bonk(now); self.loud(Say::Ouch, i) } }
            Game::Fish if i == p.who => { used = true; p.held = Some((0.0, 0.0)) }
            Game::Fetch | Game::Balloon => {}
            _ => used = true,
        } }
        self.play = Some(p);
        used
    }
    /// The game goes on. Called for every picture.
    pub fn games(&mut self, dt: f32) {
        let Some(mut p) = self.play.take() else { return };
        let (now, s, dpi) = (self.now, self.unit(), self.pals[0].dpi);
        p.s = s;
        p.carried = false;
        let (area, floor) = (self.pals[0].area(), self.pals[0].floor());
        let busy = now - p.touched > if p.over.is_some() { 9.0 } else { 240.0 };
        if busy || self.bed || self.asleep_or_full() { self.play = Some(p); self.stop(); return }
        let k = now - p.at;
        let r = 30.0 * s;
        let mut boing = false;
        let tops = |a: &mut App| -> Vec<(f32, f32, f32)> { a.window_tops(now) };
        let over = p.over.is_some();
        match p.game {
            Game::Basket | Game::Clock => {
                let clock = p.game == Game::Clock;
                let left = (60.0 - (now - p.from)).max(0.0);
                if clock && p.score[0] >= 3 || self.keep.hoop_moves == 1 { p.swing = (now * 0.9).sin() } else { p.swing = 0.0 }
                let (rx, ry) = (p.x + p.side * 108.0 * s, p.y + p.swing * 130.0 * s);
                let (a, b) = (p.who, 1 - p.who);
                if !matches!(p.step, 0 | 2 | 5) && p.held.is_none() {
                    let t = tops(self);
                    if fly(&mut p.ball, dt, s, dpi, r, area, &t, Some((rx, ry, p.side)), &mut boing) {
                        let trick = p.ball.window || p.ball.floor;
                        let n = if trick { 3 } else { 2 };
                        self.loud(Say::Tada, a);
                        if p.step == 1 || clock {
                            p.score[0] += if clock { 1 } else { n };
                            self.pals[a].speak(if trick { "Trick shot!" } else if !p.ball.board { "Swish!" } else { "Wow!" }, now, 1.8);
                            for i in 0..2 { self.pals[i].start(Mood::Clap, now, 1.6) }
                        } else { p.score[1] += n; self.pals[(p.n as usize + 1) % 2].start(Mood::Cheer, now, 1.8); self.pals[(p.n as usize + 1) % 2].speak("Did you see that?", now, 1.8) }
                    }
                    // A hand in the way.
                    if p.step == 1 && !p.ball.scored { for i in 0..2 { let q = &self.pals[i]; if q.mood == Mood::Block && q.leaping() && (q.x - p.ball.x).abs() < 95.0 * s && p.ball.y > q.y - 400.0 * s && p.ball.y < q.y - 40.0 * s { p.ball.vx *= -0.5; p.ball.vy = -260.0 * s; self.pals[i].speak("Blocked!", now, 1.6); self.loud(Say::Boing, i); break } } }
                }
                match p.step {
                    // You aim. One of them holds the ball up for you, and the other one waits near the hoop.
                    0 => if !over {
                        let both = self.here_i(b);
                        // Against the clock they take turns, so that you never wait.
                        let (i, x) = if clock && both && p.n % 2 == 1 { (b, 730.0) } else { (a, if clock && both { 470.0 } else { 560.0 }) };
                        self.offer(&mut p, i, x, now, s);
                        if both { let (o, x) = if !clock { (b, 330.0) } else if i == a { (b, 730.0) } else { (a, 470.0) }; if p.held.is_none() { self.stand(o, p.x + p.side * x * s, now, s); if clock && !self.pals[o].walks() { self.pals[o].keep(Mood::Ready, now) } } }
                    },
                    1 => {
                        let slow = p.ball.floor && p.ball.vx.abs() < 420.0 * s && p.ball.y > floor - 140.0 * s;
                        let done = p.ball.still > 0.25 || k > 4.0 || slow && k > 1.0;
                        if clock && (p.ball.floor && k > 0.35 || done) { p.step = 0; p.n += 1 }
                        else if done { if p.score[0] >= 11 { let t = format!("You win, {} to {}!", p.score[0], p.score[1]); self.finish(&mut p, true, &t) } else { let i = p.n as usize % 2; p.n += 1; if !self.here_i(i) { p.n += 1 } (p.step, p.at) = (3, now); if p.ball.y < floor - r - 4.0 { p.ball.vy = 0.0; p.ball.y = floor - r } let i = (p.n as usize + 1) % 2; let x = p.ball.x; let fast = self.hurry(i, x, s); self.pals[i].go_to(x, fast, now) } }
                    }
                    // Theirs: they fetch it, hold it, and shoot.
                    3 => { let i = (p.n as usize + 1) % 2; if self.fetch(i, p.ball.x, k, now, s) { p.ball.x = self.pals[i].x; (p.step, p.at) = (2, now); if (self.pals[i].x - rx).abs() < 210.0 * s { let to = rx + p.side * 420.0 * s; self.pals[i].carry_to(to, 300.0, now) } } }
                    2 => { let i = (p.n as usize + 1) % 2; let miss = 0.075 * if self.keep.lively == 2 { 0.7 } else { 1.0 }; if self.shoots(&mut p, i, (rx, ry), miss, k, now, s) { (p.step, p.at) = (4, now) } else if k > 9.0 { (p.step, p.at) = (5, now) } }
                    4 => if p.ball.still > 0.2 || k > 4.5 || p.ball.scored && p.ball.floor && k > 1.6 {
                        let i = (p.n as usize + 1) % 2;
                        if !p.ball.scored { self.pals[i].start(Mood::Mope, now, 1.4) }
                        if p.score[1] >= 11 { let t = format!("They win, {} to {}!", p.score[1], p.score[0]); self.finish(&mut p, false, &t) }
                        (p.step, p.at) = (5, now);
                        if p.ball.y < floor - r - 4.0 { p.ball.y = floor - r }
                        if !over { self.pals[1 - i].speak("Your turn!", now, 1.6) }
                    },
                    // One of them gets the ball for you.
                    5 => if self.fetch(a, p.ball.x, k, now, s) { (p.step, p.at) = (0, now) },
                    _ => {}
                }
                if clock && left <= 0.0 && !over && p.over.is_none() { p.held = None; let n = p.score[0]; let t = format!("{n} in one minute!"); self.finish(&mut p, n >= 5, &t) }
                if p.over.is_none() { p.words = if clock { (format!("{}  ·  {}", p.score[0], left.ceil()), format!("Best {}", self.keep.best_hoop)) } else { (format!("You {} : {} Us", p.score[0], p.score[1]), if matches!(p.step, 0 | 1 | 5) { "Pull the ball back and let go. First to 11".into() } else { "Our turn".into() }) } }
                let swing = if p.ball.scored && p.ball.y < ry + 120.0 * s { p.ball.vx.signum() } else { 0.0 };
                let side = p.side;
                p.toys[0].show(p.x, ry, (if side > 0.0 { 30.0 } else { 170.0 }, 136.0), (200.0, 226.0), s, &[side as i32, (swing * 4.0) as i32], |px, t| toys::hoop(px, t, side, swing));
                p.draw_ball(1, now, r, p.step == 2 || p.carried);
                p.draw_aim(2, area);
            }
            Game::Duel(o) => self.duel(&mut p, o as usize, dt, now, s, area, floor, &mut boing),
            Game::Fetch => {
                if p.step < 2 && p.held.is_none() { let t = tops(self); fly(&mut p.ball, dt, s, dpi, r, area, &t, None, &mut boing); } else if p.held.is_some() { (p.ball.x, p.ball.y) = (p.mouse.0, p.mouse.1.min(floor - r)); p.ball.still = 0.0 }
                let i = p.who;
                match p.step {
                    0 => for i in 0..2 { let q = &mut self.pals[i]; if self.keep.who == 0 || i == p.who { if q.act.is_none() { q.start(if q.for_long(now) as i32 % 2 == 0 { Mood::Ready } else { Mood::Wag }, now, 1.6) } } },
                    // The one that's nearer runs, as soon as it's low enough.
                    1 => { if self.keep.who == 0 && k < 0.1 { p.who = if (self.pals[0].x - p.ball.x).abs() < (self.pals[1].x - p.ball.x).abs() { 0 } else { 1 } } let i = p.who; if k > 0.25 { let x = p.ball.x; let q = &mut self.pals[i]; let fast = ((q.x - x).abs() / s / 0.9).clamp(400.0, 1500.0); if q.walks() { q.hasten(x, fast) } else { q.go_to(x, fast, now) } if (q.x - x).abs() < 80.0 * s && p.ball.y > floor - 290.0 * s || k > 9.0 { (p.step, p.at) = (2, now); p.score[0] += 1; let to = p.x.clamp(area.left as f32 + 90.0 * s, area.right as f32 - 90.0 * s); let back = ((q.x - to).abs() / s / 1.8).clamp(300.0, 900.0); q.start(Mood::Carry, now, 30.0); q.carry_to(to, back, now); self.loud(Say::Pop, i) } } }
                    _ => if !self.pals[i].walks() || k > 9.0 { let q = &mut self.pals[i]; p.ball = Ball { x: q.x + 70.0 * s, y: floor - 90.0 * s, vx: 60.0 * s, ..Default::default() }; p.step = 0; q.start(Mood::Wag, now, 2.0); q.speak(["Here!", "Again, again!", "Got it!"][p.score[0] as usize % 3], now, 1.8); self.loud(Say::Giggle, i); p.touched = p.touched.max(now - 120.0) }
                }
                p.words = (format!("Fetched {}", p.score[0]), "Take the ball and throw it".into());
                p.draw_ball(0, now, r, p.step == 2);
            }
            Game::Football => {
                let i = p.who;
                let line = p.x + p.side * 158.0 * s;
                if p.held.is_none() && !matches!(p.step, 0 | 2) { let was = p.ball.x; fly(&mut p.ball, dt, s, dpi, r, area, &[], None, &mut boing);
                    if p.step == 1 && !p.ball.scored {
                        let q = &self.pals[i];
                        // The keeper covers as much as they are big, and more when they jump.
                        let (top, low) = (q.y - if q.mood == Mood::Block { 340.0 } else { 250.0 } * s, q.y);
                        if (q.x - p.ball.x).abs() < 88.0 * s && p.ball.y > top && p.ball.y < low && (p.ball.x - was) * p.side < 0.0 { p.ball.vx = p.ball.vx.abs() * p.side * 0.6; p.ball.vy = -300.0 * s; p.ball.scored = true; p.step = 5; self.pals[i].speak("Saved!", now, 1.8); self.loud(Say::Boing, i) }
                        else if (p.ball.x - line) * p.side < 0.0 && p.ball.y > floor - 400.0 * s { p.ball.scored = true; p.step = 5; p.score[0] += 1; p.ball.vx *= 0.15; self.pals[1 - i].speak("Goal!", now, 1.8); self.pals[1 - i].start(Mood::Cheer, now, 1.8); self.pals[i].start(Mood::Mope, now, 1.6); self.loud(Say::Tada, 1 - i) }
                    }
                }
                match p.step {
                    0 => { if p.over.is_none() { let sway = line + p.side * (62.0 + 44.0 * (now * 1.1).sin()) * s; let to = line + p.side * 70.0 * s; self.stand(i, to, now, s); if self.pals[i].walks() { let fast = ((self.pals[i].x - to).abs() / s / 0.8).clamp(400.0, 1700.0); self.pals[i].hasten(to, fast) } if !self.pals[i].walks() && (self.pals[i].x - sway).abs() < 160.0 * s { self.pals[i].keep(Mood::Ready, now); self.pals[i].slide_to(sway, 90.0 * s * dt) } let o = 1 - i; self.stand(o, line + p.side * 1050.0 * s, now, s) } }
                    1 | 5 => if p.ball.still > 0.2 || k > 4.0 || p.step == 5 && k > 2.4 { p.score[1] += 1; p.step = 0; p.at = now; p.ball = { let d = self.dice(); tee(&p, floor, s, d) }; if p.score[1] >= 5 { let n = p.score[0]; let t = format!("{n} of 5 went in"); self.finish(&mut p, n >= 3, &t) } }
                    _ => {}
                }
                if p.over.is_none() { p.words = (format!("Goals {}  ·  shot {} of 5", p.score[0], (p.score[1] + 1).min(5)), "Pull the ball back and let go".into()) }
                let side = p.side;
                if p.step == 0 && !over { let x = p.held.map_or(p.ball.x, |h| h.0); p.toys[3].show(x, floor, (60.0, TEE), (120.0, TEE + 6.0), s, &[], |px, t| toys::tee(px, t, TEE - 26.0)) } else { p.toys[3].hide() }
                p.toys[0].show(line, floor, (if side > 0.0 { 164.0 } else { 14.0 }, 414.0), (178.0, 418.0), s, &[side as i32], |px, t| toys::goal(px, t, -side));
                p.draw_ball(1, now, r, false);
                p.draw_aim(2, area);
            }
            Game::Bowling => {
                // Four pins and one of them, in a row that you roll into.
                let i = p.who;
                let first = p.x + p.side * 330.0 * s;
                let place = |n: usize| first - p.side * n as f32 * 56.0 * s;
                let him = place(3) - p.side * 60.0 * s;
                if p.held.is_none() {
                    let was = p.ball.x;
                    fly(&mut p.ball, dt, s, dpi, r, area, &[], None, &mut boing);
                    if p.step == 1 {
                        let fast = p.ball.vx.abs() / s;
                        for n in 0..4 { let x = place(n); if p.things[n].0 == 0.0 && (was - x) * (p.ball.x - x) <= 0.0 && p.ball.y > floor - 120.0 * s { if self.dice() < (0.93 - (fast - 800.0).abs() / 1100.0).max(0.12) { p.things[n].0 = 0.01; p.score[0] += 1; boing = true } p.ball.vx *= 0.93 } }
                        if p.things[4].0 == 0.0 && (p.ball.x - him) * p.side < 40.0 * s && fast > 120.0 && p.ball.y > floor - 220.0 * s { p.things[4].0 = 1.0; p.score[0] += 3; let v = -p.side * (260.0 + fast * 0.25) * s; self.pals[i].tumble(v, -760.0 * s); self.pals[i].speak("Waaah!", now, 1.8); self.loud(Say::Ouch, i); self.pals[1 - i].start(Mood::Laugh, now, 2.4) }
                    }
                }
                for t in &mut p.things[..4] { if t.0 > 0.0 && t.0 < 1.0 { t.0 = (t.0 + dt * 3.4).min(1.0) } }
                if p.step == 0 && p.over.is_none() { if p.things[4].0 == 0.0 { self.stand(i, him, now, s); if !self.pals[i].walks() { self.pals[i].keep(Mood::Zip, now) } } let o = 1 - i; self.stand(o, first + p.side * 1000.0 * s, now, s) }
                if p.step == 1 && (p.ball.still > 0.2 || k > 4.5) {
                    p.n -= 1; p.step = 0; p.at = now;
                    p.ball = Ball { x: (first + p.side * 820.0 * s).clamp(area.left as f32 + r, area.right as f32 - r), y: floor - 160.0 * s, ..Default::default() };
                    // Two balls for each round, or one if nothing stands any more.
                    let all = p.things.iter().all(|t| t.0 > 0.0);
                    if all && p.n % 2 == 1 { p.n -= 1; p.score[0] += 5; self.pals[1 - i].speak("Strike!", now, 2.0) }
                    if p.n % 2 == 0 { for t in &mut p.things { t.0 = 0.0 } }
                    if p.n <= 0 { let n = p.score[0]; let t = format!("{n} points!"); self.finish(&mut p, n >= 14, &t) }
                }
                if p.over.is_none() { p.words = (format!("{} points  ·  round {} of 3", p.score[0], (3 - (p.n - 1) / 2).clamp(1, 3)), "Pull back and roll: not too soft, not too hard".into()) }
                let (side, things) = (p.side, p.things.clone());
                let key: Vec<i32> = things.iter().map(|t| (t.0 * 40.0) as i32).chain([side as i32]).collect();
                p.toys[0].show(first, floor, (if side > 0.0 { 300.0 } else { 130.0 }, 112.0), (430.0, 122.0), s, &key, |px, t| { let all: Vec<(f32, f32)> = (0..4).map(|n| (-side * n as f32 * 56.0, things[n].0)).collect(); toys::pins(px, t, &all, -side) });
                p.draw_ball(1, now, r, false);
                p.draw_aim(2, area);
            }
            Game::Balloon => {
                let b = &mut p.ball;
                if !over {
                    b.vy += 250.0 * s * dt; b.vy = b.vy.min(150.0 * s); b.vx *= 1.0 - 0.7 * dt; b.vx += 26.0 * s * (now * 0.7).sin() * dt;
                    b.x += b.vx * dt; b.y += b.vy * dt;
                    let (a, z) = (area.left as f32 + 60.0 * s, area.right as f32 - 60.0 * s);
                    if b.x < a || b.x > z { b.x = b.x.clamp(a, z); b.vx *= -0.8 }
                    if b.y < area.top as f32 + 80.0 * s { b.y = area.top as f32 + 80.0 * s; b.vy = 20.0 * s }
                    let i = if self.keep.who != 0 { p.who } else if (self.pals[0].x - b.x).abs() < (self.pals[1].x - b.x).abs() { 0 } else { 1 };
                    let q = &mut self.pals[i];
                    if q.leaping() { if (q.x - b.x).abs() < 120.0 * s && q.y - 340.0 * s < b.y && b.vy > -100.0 * s { b.vy = -560.0 * s; b.vx += (b.x - q.x) * 1.4; p.score[0] += 1; self.loud(Say::Boing, i) } }
                    else if b.vy > 0.0 && b.y > floor - 640.0 * s {
                        // Sometimes they're too slow, and it needs you.
                        if (q.x - b.x).abs() > 50.0 * s { let x = b.x; if q.walks() { q.walk_on(x) } else { q.go_to(x, 230.0, now) } } else if b.y > floor - 520.0 * s { q.leap(0.0, -900.0 * s, Mood::Block, now) }
                    }
                    if b.y > floor - 58.0 * s { let n = p.score[0]; let t = format!("{n} times in the air!"); self.finish(&mut p, n >= 12, &t) }
                }
                if p.over.is_none() { p.words = (format!("{}", p.score[0]), format!("Touch the balloon. Best {}", self.keep.best_balloon)) }
                let b = p.ball;
                let lean = (b.vx / s * 0.05).clamp(-14.0, 14.0);
                if over { p.toys[0].hide() } else { p.toys[0].show(b.x, b.y, (62.0, 66.0), (124.0, 200.0), s, &[lean as i32], |px, t| toys::balloon(px, t, lean)) }
            }
            Game::Seek => {
                match p.step {
                    // They leave, and then they look out from behind something.
                    0 => { if k < 0.1 { for q in &mut self.pals { q.vanish(true) } } if k > 3.0 { let all: Vec<_> = desk::windows().into_iter().filter(|(w, r)| *w != self.panel_window() && (r.top - area.top) as f32 > 180.0 * s && ((r.right - r.left) as f32) > 260.0 * s && r.left < area.right && r.right > area.left).collect(); for i in 0..2 { if !self.here_i(i) { continue } let (d, e) = (self.dice(), self.dice()); let q = &mut self.pals[i]; if all.is_empty() { let x = area.left as f32 + (0.1 + 0.8 * d) * (area.right - area.left) as f32; q.lurk(None, x, floor) } else { let (w, r) = all[((e * all.len() as f32) as usize).min(all.len() - 1)]; let (l, z) = ((r.left.max(area.left)) as f32 + 100.0 * s, (r.right.min(area.right)) as f32 - 100.0 * s); q.lurk(Some(w), l + d * (z - l).max(0.0), r.top as f32) } } (p.step, p.at) = (1, now) } }
                    _ => { let n = if self.keep.who == 0 { 2 } else { 1 }; let left = 60.0 - k; if p.over.is_none() { p.score[0] = (0..2).filter(|i| self.here_i(*i) && !self.pals[*i].lurks()).count() as i32; if p.score[0] >= n { let t = format!("Found in {} seconds!", k as i32); self.finish(&mut p, true, &t) } else if left <= 0.0 { for q in &mut self.pals { q.free_again(); q.drop_from_here() } self.finish(&mut p, false, "You didn’t find us!") } } }
                }
                if p.over.is_none() { p.words = if p.step == 0 { ("They’re hiding…".into(), "No peeking!".into()) } else { (format!("Found {} of {}", p.score[0], if self.keep.who == 0 { 2 } else { 1 }), format!("{} seconds. Click them when you see them", (60.0 - k).max(0.0).ceil())) } }
            }
            Game::Holes => {
                let left = (40.0 - (now - p.from)).max(0.0);
                if !over { for i in 0..2 { if !self.here_i(i) { continue } if self.pals[i].hidden_for(now) > 0.35 + 0.5 * self.dice() { let mut n = (self.dice() * 5.0) as i32; let other = ((self.pals[1 - i].x - p.x) / (240.0 * s)).round() as i32 + 2; if n == other { n = (n + 2) % 5 } let quick = (1.5 - 0.02 * (40.0 - left)).max(0.75); self.pals[i].pop_up(p.x + (n - 2) as f32 * 240.0 * s, now, quick) } } }
                if left <= 0.0 && p.over.is_none() { for q in &mut self.pals { q.free_again() } let n = p.score[0]; let t = format!("{n} times!"); self.finish(&mut p, n >= 15, &t) }
                if p.over.is_none() { p.words = (format!("{}  ·  {}", p.score[0], left.ceil()), format!("Click them. Best {}", self.keep.best_holes)) }
                if over { p.toys[0].hide() } else { p.toys[0].show(p.x, floor, (590.0, 20.0), (1180.0, 40.0), s, &[], |px, t| toys::holes(px, t, 5, 240.0)) }
            }
            Game::Tic => {
                let (a, b) = (p.who, 1 - p.who);
                if p.over.is_none() {
                    for (i, d) in [(a, 250.0), (b, 440.0)] { self.stand(i, p.x + p.side * d * s, now, s) }
                    if p.step == 1 && self.pals[a].act.is_none() { self.pals[a].start(Mood::Think, now, 1.0) }
                    if p.step == 1 && (k > 1.1 || three(&p.board).is_some()) { p.step = 0; if three(&p.board).is_none() { let (d, e) = (self.dice(), self.dice()); if let Some(i) = answer(&p.board, d, e < 0.24) { p.board[i] = 2; self.pals[a].start(Mood::Point, now, 0.9); self.loud(Say::Pop, a) } } }
                    if let Some((w, l)) = three(&p.board) { p.line = Some(l); self.finish(&mut p, w == 1, if w == 1 { "You win!" } else { "We win!" }) }
                    else if p.board.iter().all(|v| *v != 0) { p.over = Some(now); p.words = ("Nobody won".into(), "Click for another game".into()) }
                    else { p.words = (if p.step == 0 { "Your turn" } else { "Hmm…" }.into(), "You’re the hearts".into()) }
                }
                let (board, line) = (p.board, p.line);
                let key: Vec<i32> = board.iter().map(|v| *v as i32).chain([line.is_some() as i32]).collect();
                p.toys[0].show(p.x, p.y, (154.0, 154.0), (308.0, 312.0), s, &key, |px, t| toys::tic(px, t, &board, line));
            }
            Game::Snacks => {
                let left = (45.0 - (now - p.from)).max(0.0);
                let i = p.who;
                let mouse = self.mouse();
                if p.over.is_none() {
                    let x = (mouse.0).clamp(area.left as f32 + 90.0 * s, area.right as f32 - 90.0 * s);
                    let q = &mut self.pals[i];
                    if (q.x - x).abs() > 14.0 * s { if q.walks() { q.walk_on(x) } else if q.act.is_none() || q.mood == Mood::Ready { q.go_to(x, 620.0, now) } } else if q.act.is_none() { q.keep(Mood::Ready, now) }
                    let o = 1 - i;
                    if self.pals[o].act.is_none() { self.pals[o].start(if p.score[0] % 5 == 4 { Mood::Cheer } else { Mood::Clap }, now, 1.8) }
                    if p.things.len() < 4 && now > p.at { p.at = now + (1.0 - 0.012 * (45.0 - left)).max(0.42); let (d, e, f) = (self.dice(), self.dice(), self.dice()); let mid = self.pals[i].home; let wide = 1100.0 * s; let x = (mid + (d - 0.5) * wide).clamp(area.left as f32 + 60.0 * s, area.right as f32 - 60.0 * s); p.things.push((x, floor - 900.0 * s, if e < 0.2 { 12.0 } else { (f * 12.0).floor() }, (230.0 + 5.0 * (45.0 - left)) * s)) }
                    let (px, head) = (self.pals[i].x, self.pals[i].y - 190.0 * s);
                    let mut got = vec![];
                    p.things.retain_mut(|t| { t.1 += t.3 * dt; if (t.0 - px).abs() < 80.0 * s && t.1 > head - 60.0 * s && t.1 < head + 80.0 * s { got.push(t.2 as u8); return false } t.1 < floor - 10.0 * s });
                    for g in got { if g == 12 { p.score[0] = (p.score[0] - 2).max(0); self.pals[i].start(Mood::Hot, now, 1.0); self.pals[i].speak("HOT!", now, 1.2); self.loud(Say::Ouch, i) } else { p.score[0] += if g == favourite(self.look(i == 0).body, i == 0) { 2 } else { 1 }; self.loud(Say::Munch, i) } }
                    if left <= 0.0 { p.things.clear(); let n = p.score[0]; let t = format!("{n} snacks!"); self.finish(&mut p, n >= 18, &t) }
                }
                if p.over.is_none() { p.words = (format!("{}  ·  {}", p.score[0], left.ceil()), format!("Move your mouse. Best {}", self.keep.best_snack)) }
                for n in 0..4 { match p.things.get(n).copied() { Some((x, y, what, _)) => { let turn = ((now * 60.0) as i32 / 4 * 4 % 360) as f32 * 0.3 - 20.0; p.toys[n].show(x, y, (46.0, 46.0), (92.0, 92.0), s, &[what as i32, turn as i32], |px, t| toys::snack(px, t, what as u8, turn)) } None => p.toys[n].hide() } }
            }
            Game::Rope => {
                // They stand on one side, and you pull on the other.
                let you = -p.side;
                let (a, b) = if you > 0.0 { (0, 1) } else { (1, 0) };
                let base = p.x;
                if p.over.is_none() {
                    // Pulling means moving away from them: standing still is no work.
                    let pull = if let Some((hx, _)) = p.held { ((p.mouse.0 - hx) * you / (190.0 * s)).clamp(-0.4, 1.0) } else { -0.5 };
                    let jerk = if p.held.is_some() { (p.mouse_v.0.abs() / (900.0 * s)).min(1.0) * if now - p.mouse_at < 0.12 { 1.0 } else { 0.0 } } else { 0.0 };
                    let they = 0.62 + 0.5 * (now * 1.7).sin().max(0.0) + 0.012 * (now - p.from);
                    p.swing += ((pull * 0.7 + jerk * 1.1 - if p.held.is_some() { they } else { 0.35 }) * 170.0 - p.swing) * (1.0 - (-dt * 5.0).exp());
                    if p.held.is_some() || p.y != 0.0 { if p.y == 0.0 || p.step == 0 { p.y = 0.0; p.step = 1 } }
                    if p.step == 1 { p.y += p.swing * dt; if p.held.is_none() { p.y = p.y.max(-60.0) } }
                    if p.y > 190.0 { self.finish(&mut p, true, "You pulled us over!"); let v = you * 420.0 * s; for q in &mut self.pals { q.tumble(v, -420.0 * s) } }
                    else if p.y < -190.0 { self.finish(&mut p, false, "We’re stronger!") }
                }
                let off = p.y * you * s;
                let places = if self.keep.who == 0 { [(a, base + off), (b, base - you * 170.0 * s + off)] } else { [(p.who, base + off), (p.who, base + off)] };
                if p.over.is_none() { for (i, x) in places { let q = &mut self.pals[i]; if (q.x - x).abs() > 150.0 * s && !q.walks() { q.go_to(x, 220.0, now) } else if !q.walks() { q.face(you); q.keep(Mood::Pull, now); q.slide_to(x, 700.0 * s * dt) } } }
                if p.over.is_none() { p.words = (if p.y > 60.0 { "You’re winning!" } else if p.y < -60.0 { "They’re winning!" } else { "Pull!" }.into(), "Hold the red ring and pull it away from us, again and again".into()) }
                if over { p.toys[0].hide(); p.toys[1].hide() } else {
                    let hand = (places[0].1 + you * 88.0 * s, floor - 62.0 * s);
                    let ring = if p.held.is_some() { (p.mouse.0.clamp(area.left as f32, area.right as f32), p.mouse.1.min(floor - 20.0 * s)) } else { (hand.0 + you * 330.0 * s, floor - 70.0 * s) };
                    let ring = if (ring.0 - hand.0) * you < 90.0 * s { (hand.0 + you * 90.0 * s, ring.1) } else { ring };
                    let (l, t) = (hand.0.min(ring.0), hand.1.min(ring.1));
                    let (w, h) = (((hand.0 - ring.0).abs() / s).min(1400.0), ((hand.1 - ring.1).abs() / s).min(700.0));
                    let knot = ((base + you * 230.0 * s + off - l) / s).clamp(20.0, (w - 40.0).max(20.0));
                    let (ha, hb) = (((hand.0 - l) / s, (hand.1 - t) / s), (((ring.0 - l) / s).clamp(0.0, w), ((ring.1 - t) / s).min(h)));
                    let held = p.held.is_some();
                    p.toys[1].show(l, t, (32.0, 32.0), (w + 64.0, h + 100.0), s, &[ha.0 as i32, ha.1 as i32, hb.0 as i32, hb.1 as i32, knot as i32, held as i32], |px, tr| toys::rope(px, tr, ha, hb, knot, held));
                    // What you take is only the ring: the rope lets your mouse through.
                    p.toys[0].show(ring.0, ring.1, (34.0, 34.0), (68.0, 68.0), s, &[], |px, tr| { if let Some(o) = oval(0.0, 0.0, 33.0, 33.0) { px.fill_path(&o, &paint(WHITE, 0.02), tiny_skia::FillRule::Winding, tr, None) } });
                }
            }
            Game::Fish => {
                let i = p.who;
                if k < 0.2 && p.step == 0 { p.step = 1; if self.pals[i].perch.is_none() { self.climb_now(i) } let d = self.dice(); p.x = now + 4.0 + 6.0 * d }
                let q = &mut self.pals[i];
                let sits = q.perch.is_some();
                if !q.walks() && !q.travels() { q.keep(Mood::Fish, now) }
                let bite = p.step == 2;
                let long = if sits { 150.0 } else { 40.0 };
                if p.over.is_none() && !q.travels() { match p.step {
                    1 if now > p.x => { (p.step, p.at) = (2, now); q.speak("Something’s there!", now, 1.6); self.loud(Say::Pop, i) }
                    2 => if p.held.take().is_some() {
                        p.n = 1 + (self.dice() * 6.0) as i32 % 6;
                        (p.step, p.at) = (3, now); p.score[0] += 1; self.keep.fish += 1;
                        let t = format!("I got {}!", toys::CATCH[p.n as usize]); let q = &mut self.pals[i];
                        q.start(if p.n == 2 { Mood::Mope } else { Mood::Cheer }, now, 2.6); q.speak(&t, now, 2.6); let (w, n) = (format!("{} fished out {}", self.name(i), toys::CATCH[p.n as usize]), p.n); if n == 4 { self.log_day(&w) } self.loud(if n == 2 { Say::Hmph } else { Say::Tada }, i)
                    } else if k > 1.5 { p.step = 1; let d = self.dice(); p.x = now + 3.0 + 7.0 * d; self.pals[i].speak("It got away…", now, 1.6) },
                    3 if k > 2.8 => { p.step = 1; p.n = 0; let d = self.dice(); p.x = now + 3.0 + 7.0 * d }
                    _ => if p.step == 1 { p.held = None },
                } }
                p.words = (format!("Caught {}", p.score[0]), if p.step == 2 { "Now! Click the float" } else { "Wait until the float dips, then click it" }.into());
                let q = &self.pals[i];
                let bob = if bite { 22.0 + 7.0 * (now * 16.0).sin() } else { 3.0 * (now * 1.4).sin() };
                let (n, bob) = (p.n as u8, if p.step == 3 { -50.0 } else { bob });
                if q.travels() || q.is_away() { p.toys[0].hide() } else { let (x, y) = (q.x + 158.0 * s, q.y - 146.0 * s); p.toys[0].show(x, y, (46.0, 6.0), (92.0, long + 200.0), s, &[bob as i32, n as i32, long as i32], |px, t| toys::line(px, t, long + 60.0, bob, n)) }
            }
        }
        if boing { self.loud(Say::Boing, p.who) }
        // The sign, in the middle and above them all.
        let (a, b) = p.words.clone();
        let wide = toys::sign_wide(&self.words, &a, &b);
        let size = p.sign_size();
        let mut key: Vec<i32> = vec![wide as i32];
        key.push(a.bytes().chain(b.bytes()).fold(7i32, |a, b| a.wrapping_mul(31).wrapping_add(b as i32)));
        let words = &self.words;
        p.sign.show((area.left + area.right) as f32 / 2.0, area.top as f32 + 26.0 * dpi, (wide / 2.0 + 4.0, 4.0), (wide + 8.0, if b.is_empty() { 72.0 } else { 106.0 }), size, &key, |px, t| toys::sign(px, t, words, &a, &b, wide, size));
        #[cfg(debug_assertions)]
        if (now * 2.0) as i32 != ((now - dt) * 2.0) as i32 { crate::life::note(now, &p.for_test()) }
        self.play = Some(p);
    }
}
/// Football's ball lies on something, or there would be no room below it for your mouse.
fn tee(p: &Play, floor: f32, s: f32, dice: f32) -> Ball { Ball { x: p.x + p.side * (158.0 + 560.0 + 260.0 * dice) * s, y: floor - TEE * s, ..Default::default() } }
impl App {
    /// One of them goes there and holds the ball up for you.
    fn offer(&mut self, p: &mut Play, i: usize, x: f32, now: f32, s: f32) {
        if p.held.is_some() { return }
        let a = self.pals[i].area();
        let x = (p.x + p.side * x * s).clamp(a.left as f32 + 90.0 * s, a.right as f32 - 90.0 * s);
        let fast = self.hurry(i, x, s);
        let q = &mut self.pals[i];
        if q.travels() { p.carried = true; return }
        if q.walks() && q.mood == Mood::Carry { p.carried = true; q.hasten(x, fast); return }
        if (q.x - x).abs() > 40.0 * s { q.quiet(); q.carry_to(x, fast, now); p.carried = true; return }
        q.keep(Mood::Lift, now);
        // First it lifts its arms, and then the ball is there.
        if q.for_long(now) < 0.18 { p.carried = true }
        p.ball = Ball { x: q.x, y: q.y - HIGH * s, turn: p.ball.turn, ..Default::default() };
    }
    /// Runs to the ball. True when it has it, and holds it in its hands.
    fn fetch(&mut self, i: usize, x: f32, k: f32, now: f32, s: f32) -> bool {
        let fast = self.hurry(i, x, s);
        let q = &mut self.pals[i];
        if (q.x - x).abs() < 16.0 * s || k > 6.0 { q.start(Mood::Carry, now, 30.0); return true }
        if q.walks() { q.hasten(x, fast) } else { q.go_to(x, fast, now) }
        false
    }
    /// Throws at the hoop. True when the ball has left its hands.
    #[allow(clippy::too_many_arguments)]
    fn shoots(&mut self, p: &mut Play, i: usize, (rx, ry): (f32, f32), miss: f32, k: f32, now: f32, s: f32) -> bool {
        let q = &mut self.pals[i];
        if q.mood == Mood::Carry && k > 1.0 && !q.walks() { q.start(Mood::Shoot, now, 1.3) }
        else if q.mood == Mood::Shoot && q.for_long(now) > 0.45 {
            let (x, y) = (q.x, q.y - 300.0 * s);
            let far = (rx - x).abs() / s;
            let t = (0.72 + far * 0.00042).min(1.35);
            let mut v = throw_to(rx - x, ry - y, t, 2600.0 * s);
            // Nobody hits every time.
            v.0 *= 1.0 + (self.dice() - 0.5) * 2.0 * miss; v.1 *= 1.0 + (self.dice() - 0.5) * miss;
            p.ball = Ball { x, y, vx: v.0, vy: v.1, ..Default::default() };
            self.loud(Say::Whee, i);
            return true
        }
        false
    }
    /// You against one of them: five shots each, from near to far. The other one holds the ball for you, and cheers for both.
    #[allow(clippy::too_many_arguments)]
    fn duel(&mut self, p: &mut Play, o: usize, dt: f32, now: f32, s: f32, area: RECT, floor: f32, boing: &mut bool) {
        let (k, r, over) = (now - p.at, 30.0 * s, p.over.is_some());
        let (rx, ry) = (p.x + p.side * 108.0 * s, p.y);
        let two = self.keep.who == 0;
        let h = if two { 1 - o } else { o };
        let round = p.n as usize;
        let (far, worth) = SPOTS[if round < 5 { round } else { 2 + round % 3 }];
        // On a small screen the last ones aren't that far away.
        let most = ((area.right - area.left) as f32 / s - 190.0).max(420.0);
        let far = far.min(most - if two { 170.0 } else { 0.0 });
        if matches!(p.step, 1 | 3 | 4 | 5) {
            let t = self.window_tops(now);
            if fly(&mut p.ball, dt, s, 1.0, r, area, &t, Some((rx, ry, p.side)), boing) && matches!(p.step, 1 | 4) {
                let you = p.step == 1;
                p.score[!you as usize] += worth;
                self.loud(Say::Tada, if you { h } else { o });
                let t = if you { ["Lucky!", "Wow!", "Hmm, not bad", "How?!"][round % 4] } else { ["Easy!", "Did you see that?", "Like a star!", "Swish!"][round % 4] };
                self.pals[o].speak(t, now, 1.8);
                if !you { self.pals[o].start(Mood::Cheer, now, 1.8) }
                if two { self.pals[h].start(Mood::Clap, now, 1.6) }
            }
        }
        let landed = p.ball.still > 0.2 || k > 4.2 || p.ball.floor && k > 1.0 && (p.ball.scored || p.ball.vx.abs() < 420.0 * s);
        match p.step {
            _ if over => {}
            0 => { self.offer(p, h, far, now, s); if two && p.held.is_none() { let x = p.x + p.side * (far + 170.0) * s; self.stand(o, x, now, s); if !self.pals[o].walks() { self.pals[o].keep(Mood::Ready, now) } } }
            1 => if landed { if !p.ball.scored { self.pals[o].speak(["Close!", "My turn!", "Ha!"][round % 3], now, 1.4) } if p.ball.y < floor - r - 4.0 { p.ball.y = floor - r } (p.step, p.at) = (3, now) },
            3 => if self.fetch(o, p.ball.x, k, now, s) { (p.step, p.at) = (2, now); let to = p.x + p.side * far * s; let fast = self.hurry(o, to, s); if (self.pals[o].x - to).abs() > 24.0 * s { self.pals[o].carry_to(to, fast, now) } if two { self.stand(h, p.x + p.side * (far + 200.0) * s, now, s) } },
            2 => {
                // Whoever wins all the time meets somebody better. Whoever's far behind, somebody kinder.
                let lead = p.score[1] - p.score[0];
                let miss = (0.092 - 0.006 * self.keep.duels.min(8) as f32) * if lead >= 3 { 1.7 } else if lead <= -4 { 0.6 } else { 1.0 };
                if self.shoots(p, o, (rx, ry), miss, k, now, s) { (p.step, p.at) = (4, now) } else if k > 10.0 { (p.step, p.at) = (5, now) }
            }
            4 => if landed {
                if !p.ball.scored { self.pals[o].start(Mood::Mope, now, 1.3) }
                p.n += 1;
                (p.step, p.at) = (5, now);
                if p.ball.y < floor - r - 4.0 { p.ball.y = floor - r }
                let [you, they] = p.score;
                let name = self.name(o);
                // After five the better one wins, and if nobody's better there's one more, up to ten.
                if p.n >= 5 && you != they || p.n >= 10 { if you >= they { self.keep.duels += 1; self.keep.save() } let t = if you == they { format!("{you} all. You’re as good as {name}!") } else if you > they { format!("You beat {name}, {you} to {they}!") } else { format!("{name} wins, {they} to {you}!") }; self.finish(p, you >= they, &t) }
                else if p.n == 5 { self.pals[o].speak("A tie! One more", now, 2.0) }
            },
            _ => if self.fetch(h, p.ball.x, k, now, s) { (p.step, p.at) = (0, now) },
        }
        if p.over.is_none() {
            let sub = if matches!(p.step, 0 | 1 | 5) { format!("Your shot, {worth} points. Pull the ball back and let go") } else { format!("{} throws", self.name(o)) };
            p.words = (format!("You {} : {} {}   ·   {}", p.score[0], p.score[1], self.name(o), if p.n < 5 { format!("round {} of 5", p.n + 1) } else { "one more".into() }), sub);
        }
        let swing = if p.ball.scored && p.ball.y < ry + 120.0 * s { p.ball.vx.signum() } else { 0.0 };
        let side = p.side;
        p.toys[0].show(p.x, ry, (if side > 0.0 { 30.0 } else { 170.0 }, 136.0), (200.0, 226.0), s, &[side as i32, (swing * 4.0) as i32], |px, t| toys::hoop(px, t, side, swing));
        p.draw_ball(1, now, r, p.step == 2 || p.carried);
        p.draw_aim(2, area);
    }
}
fn note_game(now: f32, g: Game) { crate::life::note(now, &format!("game {g:?}")) }
impl Play {
    fn sign_size(&self) -> f32 { self.s.clamp(0.6, 0.9) }
    #[cfg(debug_assertions)]
    fn for_test(&self) -> String { format!("{:?} step {} score {:?} ball {:.0} {:.0} v {:.0} {:.0} still {:.2} pull {:.0} held {} over {}", self.game, self.step, self.score, self.ball.x, self.ball.y, self.ball.vx, self.ball.vy, self.ball.still, self.y, self.held.is_some(), self.over.is_some()) }
    fn draw_ball(&mut self, i: usize, _now: f32, r: f32, away: bool) {
        if away { return self.toys[i].hide() }
        let (s, foot) = (self.s, matches!(self.game, Game::Football));
        let (bowl, turn) = (self.game == Game::Bowling, (self.ball.turn / 6.0).round() * 6.0 % 360.0);
        // While you pull it, it follows a little.
        let (mut x, mut y) = (self.ball.x, self.ball.y);
        if let (Some((bx, by)), true) = (self.held, self.game != Game::Fetch) { let (dx, dy) = (self.mouse.0 - bx, self.mouse.1 - by); let l = dx.hypot(dy).max(0.01); let k = l.min(PULL * s) / l; (x, y) = (bx + dx * k * 0.34, by + dy * k * 0.34) }
        let _ = r;
        self.toys[i].show(x, y, (34.0, 34.0), (68.0, 68.0), s, &[turn as i32, foot as i32], |px, t| { let mut p = Pen { px, t }; if foot { toys::football(&mut p, turn) } else if bowl { p.dot(0.0, 0.0, 30.0, (92, 52, 196)); p.dot(-1.0, -1.5, 28.0, VIOLET); let mut q = p.at(0.0, 0.0, turn, 1.0); for (x, y) in [(-6.0, -14.0), (6.0, -14.0), (0.0, -4.0)] { q.dot(x, y, 3.8, INK) } q.dot(-14.0, 6.0, 4.0, (200, 172, 255)) } else { ball(&mut p, 30.0, turn) } });
    }
    fn draw_aim(&mut self, i: usize, area: RECT) {
        let Some((bx, by)) = self.held else { return self.toys[i].hide() };
        let s = self.s;
        let (dx, dy) = (self.mouse.0 - bx, self.mouse.1 - by);
        let l = dx.hypot(dy).max(0.01);
        if l < 30.0 * s { return self.toys[i].hide() }
        let k = l.min(PULL * s) / l;
        let pull = (dx * k / s, dy * k / s);
        let v = sling(dx, dy, s);
        let flat = self.game == Game::Bowling;
        let way: Vec<(f32, f32)> = (1..9).map(|n| { let t = n as f32 * 0.062; if flat { (v.0 * t / s, 0.0) } else { (v.0 * t / s, (v.1 * t + 1300.0 * s * t * t) / s) } }).filter(|p| by + p.1 * s < area.bottom as f32).collect();
        let (mut l, mut t, mut r, mut b) = (pull.0.min(-30.0), pull.1.min(-30.0), pull.0.max(30.0), pull.1.max(30.0));
        for p in &way { (l, t, r, b) = (l.min(p.0), t.min(p.1), r.max(p.0), b.max(p.1)) }
        let (l, t) = (l - 14.0, t - 14.0);
        let key = [pull.0 as i32, pull.1 as i32, way.len() as i32];
        self.toys[i].show(bx, by, (-l, -t), (r - l + 14.0, b - t + 14.0), s, &key, |px, tr| toys::aim(px, tr, (0.0, 0.0), pull, &way));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_good_throw_goes_in_and_a_bad_one_not() {
        let area = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
        let (rx, ry) = (108.0, 500.0);
        let run = |vx: f32, vy: f32| { let mut b = Ball { x: 700.0, y: 850.0, vx, vy, ..Default::default() }; let mut n = 0; let mut z = false; for _ in 0..700 { if fly(&mut b, 0.018, 0.5, 1.0, 15.0, area, &[], Some((rx, ry, 1.0)), &mut z) { n += 1 } } (n, b) };
        let v = throw_to(rx - 700.0, ry - 850.0, 1.0, 1300.0);
        let (n, b) = run(v.0, v.1);
        assert_eq!(n, 1);
        assert!(b.still > 0.2 && (b.y - 1025.0).abs() < 1.0, "{b:?}");
        assert_eq!(run(v.0 * 0.7, v.1).0, 0);
    }
    #[test]
    fn it_bounces_off_windows() {
        let area = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
        let mut b = Ball { x: 500.0, y: 200.0, ..Default::default() };
        let mut z = false;
        for _ in 0..300 { fly(&mut b, 0.018, 0.5, 1.0, 15.0, area, &[(300.0, 900.0, 600.0)], None, &mut z); }
        assert!(b.window && z && (b.y - 585.0).abs() < 1.0, "{b:?}");
    }
    #[test]
    fn they_know_tic_tac_toe() {
        assert_eq!(answer(&[2, 2, 0, 1, 1, 0, 0, 0, 0], 0.0, false), Some(2));
        assert_eq!(answer(&[1, 1, 0, 0, 2, 0, 0, 0, 0], 0.0, false), Some(2));
        assert_eq!(three(&[1, 0, 0, 0, 1, 0, 0, 0, 1]).map(|v| v.0), Some(1));
        assert_eq!(three(&[1, 2, 1, 2, 1, 2, 2, 1, 2]), None);
        let i = answer(&[1, 2, 1, 2, 1, 2, 2, 0, 2], 0.9, true);
        assert_eq!(i, Some(7));
    }
}
