//! The moving pictures for the README and the website, drawn by the same code as in the app. Only in a debug build:
//! `ChuckAndHolly --film music` writes raw RGBA to stdout, and `clips.sh` makes a GIF and a video of it.
use crate::act::{pose, Beat, Mood};
use crate::guide::{self, Card, GROUPS};
use crate::keep::Keep;
use crate::life::{App, Pal};
use crate::puppet::{self, *};
use std::io::Write;
use tiny_skia::*;
use windows::Win32::Foundation::{HWND, RECT};

/// Pictures in a second. All that's done once is over after 2.9 seconds, so a clip of a few times that long has no jump at its end.
pub const FPS: usize = 20;
const ONCE: f32 = 2.9;
const PAPER: Rgb = (255, 253, 245);
const SKIES: [Rgb; 6] = [(214, 236, 255), (255, 222, 236), (222, 246, 228), (255, 240, 200), (232, 222, 255), (255, 228, 210)];
/// Each clip: its name, how many are side by side, and which cards of the settings are in it.
const CLIPS: [(&str, usize, &[&str]); 6] = [
    ("mouse", 3, &["Stroke their heads", "Throw them", "Sit on a window", "Peek from the edges", "Hold on tight", "Make them dizzy"]),
    ("pc", 3, &["You copy something", "Lots of backspace", "Caps Lock", "The volume", "Hard work", "A download is done"]),
    ("music", 3, &["Dance", "Sing along", "On a call"]),
    ("games", 3, &["Basketball", "Football", "Bowling", "Whack-a-monster", "Tic-tac-toe", "Fishing"]),
    ("help", 3, &["A glass of water", "Rest your eyes", "Remind me", "Sticky notes", "Habits", "Focus time"]),
    ("animals", 3, &["Cats", "Dogs", "Pandas", "Penguins", "Baby dinosaurs", "Your own design"]),
];

fn app() -> App {
    let area = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
    App::new(Keep::default(), HWND::default(), [true, false].map(|g| Pal::new(g, HWND::default(), 600.0, area, 1.0)).into())
}
fn find(name: &str) -> &'static Card { GROUPS.iter().flat_map(|g| g.1).find(|c| c.name == name).unwrap_or_else(|| panic!("no card is called {name}")) }
/// How big a clip is, and how many pictures it has.
pub fn size(name: &str) -> (u32, u32, usize) {
    if name == "hero" { return (1200, 460, (ONCE * 6.0 * FPS as f32) as usize) }
    let c = CLIPS.iter().find(|c| c.0 == name).unwrap_or_else(|| panic!("no clip is called {name}"));
    let rows = c.2.len().div_ceil(c.1) as u32;
    (c.1 as u32 * 372 + 24, rows * 256 + 24, (ONCE * 3.0 * FPS as f32) as usize)
}
pub fn film(name: &str) {
    let (w, h, n) = size(name);
    let a = app();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for i in 0..n {
        let t = i as f32 / FPS as f32;
        let Some(mut px) = Pixmap::new(w, h) else { return };
        if name == "hero" { hero(&mut px, t, &a) } else { cards(&mut px, name, t, &a) }
        if out.write_all(px.data()).is_err() { return }
    }
}
fn cards(px: &mut Pixmap, name: &str, t: f32, a: &App) {
    px.fill(Color::from_rgba8(PAPER.0, PAPER.1, PAPER.2, 255));
    let Some((_, across, all)) = CLIPS.iter().find(|c| c.0 == name) else { return };
    for (i, c) in all.iter().enumerate() {
        let (x, y) = ((i % across * 372 + 24) as f32, (i / across * 256 + 24) as f32);
        let Some(mut one) = Pixmap::new(348, 186) else { return };
        guide::scene(&mut one, 1.5, find(c).pic, t, a, SKIES[i % SKIES.len()]);
        px.draw_pixmap(x as i32, y as i32, one.as_ref(), &Default::default(), Transform::identity(), None);
        let wide = a.words.wide(c, 23.0);
        a.words.write(px, c, 23.0, x + (348.0 - wide) / 2.0, y + 214.0, INK, 1.0);
    }
}
/// Both of them on a taskbar: a wave, a dance, a high five, a hug, a laugh and a nap.
fn hero(px: &mut Pixmap, t: f32, a: &App) {
    const ACTS: [(Mood, f32); 6] = [(Mood::Wave, 104.0), (Mood::Dance, 128.0), (Mood::Love, 116.0), (Mood::Hug, 63.0), (Mood::Laugh, 122.0), (Mood::Sleep, 112.0)];
    let (w, floor, s) = (px.width() as f32, px.height() as f32 - 56.0, 0.98);
    {
        let mut p = Pen { px, t: Transform::identity() };
        p.fill(boxy(-9.0, -9.0, w + 18.0, floor + 80.0, 1.0), SKIES[0]);
        p.dot(1040.0, 92.0, 44.0, SUN);
        for (x, y, z) in [(170.0, 96.0, 1.0), (880.0, 150.0, 0.7)] { let x = x + 10.0 * (t * std::f32::consts::TAU / (ONCE * 6.0)).sin(); for (dx, dy, r) in [(0.0, 0.0, 30.0), (36.0, -14.0, 36.0), (76.0, 0.0, 28.0)] { p.dot(x + dx * z, y + dy * z, r * z, WHITE) } p.fill(boxy(x - 30.0 * z, y, 134.0 * z, 28.0 * z, 14.0 * z), WHITE) }
        p.fill(oval(250.0, floor + 40.0, 420.0, 130.0), (176, 226, 190));
        p.fill(oval(960.0, floor + 50.0, 480.0, 170.0), (150, 212, 172));
        p.fill(boxy(-9.0, floor, w + 18.0, 90.0, 1.0), INK);
        for (i, c) in [BLUE, SUN, HOT, (72, 210, 140), VIOLET].into_iter().enumerate() { p.fill(boxy(w / 2.0 - 126.0 + i as f32 * 54.0, floor + 11.0, 34.0, 34.0, 10.0), c) }
    }
    let n = (t / ONCE) as usize % ACTS.len();
    let (q, (m, far)) = (t % ONCE, ACTS[n]);
    // They stand, do it, and stand again. Meanwhile they step nearer or further away.
    let k = (q / 0.3).min((ONCE - q) / 0.3).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    let gap = 116.0 + (far - 116.0) * k;
    for girl in [true, false] {
        let (side, way) = if girl { (-1.0, 1.0) } else { (1.0, -1.0) };
        let look = guide::natural(0, girl);
        let beat = Beat { at: t * 1.9, loud: 0.7, on: m == Mood::Dance, ..Default::default() };
        let mut o = pose(Mood::Idle, t, t, girl, look.body, beat, way);
        let to = pose(m, q, t, girl, look.body, beat, way);
        o.glide(&to, k);
        if m != Mood::Sleep || k < 0.5 { o.blink = if (t + if girl { 0.0 } else { 1.1 }) % 3.7 < 0.12 { 1.0 } else { o.blink } }
        let what = match m { Mood::Dance => Some(Bit::Note), Mood::Love | Mood::Hug => Some(Bit::Heart), Mood::Sleep => Some(Bit::Zed), _ => None };
        let specks: Vec<Speck> = what.map_or(vec![], |what| (0..3).filter_map(|i| {
            let age = q - 0.45 - i as f32 * 0.55 - if girl { 0.0 } else { 0.25 };
            (0.0..1.3).contains(&age).then(|| Speck { what, x: side * 62.0 + 14.0 * (age * 4.0 + i as f32).sin(), y: -236.0 - 52.0 * age, vx: 0.0, vy: 0.0, age, life: 1.3, size: 1.25, turn: 0.0 })
        }).collect());
        let say = match (m, girl) { (Mood::Wave, true) => Some("Hi! We live here now"), (Mood::Laugh, false) => Some("Hihihi!"), _ => None };
        let Some(mut one) = Pixmap::new((ROOM.2 * s) as u32, (ROOM.3 * s) as u32) else { return };
        puppet::draw(&mut one, 0.0, &look, &o, &specks, say.map(|t| (t, k)), None, 9, &a.words, s);
        px.draw_pixmap((w / 2.0 + (side * gap + ROOM.0) * s) as i32, (floor + 3.0 + ROOM.1 * s) as i32, one.as_ref(), &Default::default(), Transform::identity(), None);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_clip_has_its_cards() { for (name, _, all) in CLIPS { for c in all { find(c); } let (w, h, n) = size(name); assert!(w % 2 == 0 && h % 2 == 0 && n > 0, "{name}") } }
}
