//! Chuck & Holly: two little monsters who live on your taskbar. An app of its own, it doesn't need Chuckhole.
#![windows_subsystem = "windows"]
mod act;
mod art;
mod days;
mod desk;
mod ear;
mod feel;
#[cfg(debug_assertions)]
mod film;
mod guide;
mod home;
mod keep;
mod life;
mod notes;
mod panel;
mod play;
mod puppet;
mod senses;
mod show;
mod sky;
mod sound;
mod toys;
mod update;
mod web;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        // Pictures of every mood, to look at without putting anything on the screen.
        Some("--sheet") => show::sheet(a.get(1).map(String::as_str).unwrap_or("sheet.png")),
        Some("--kinds") => show::kinds(a.get(1).map(String::as_str).unwrap_or("kinds.png")),
        Some("--poses") => show::poses(a.get(1).map(String::as_str).unwrap_or("poses.png")),
        Some("--face") => show::face(a.get(1).map(String::as_str).unwrap_or("face.png")),
        // A moving picture for the README, as raw RGBA to stdout. See clips.sh.
        #[cfg(debug_assertions)]
        Some("--film") => film::film(a.get(1).map(String::as_str).unwrap_or("hero")),
        #[cfg(debug_assertions)]
        Some("--senses") => senses::probe(a.get(1).map(String::as_str).unwrap_or("senses.txt"), 14),
        #[cfg(debug_assertions)]
        Some("--update") => { let _ = std::fs::write(&a[2], update::probe(&a[1])); }
        #[cfg(debug_assertions)]
        Some("--sky") => { let _ = std::fs::write(&a[2], sky::ask(&a[1])); }
        #[cfg(debug_assertions)]
        Some("--hear") => for f in &a[1..] { ear::hear(f) },
        #[cfg(debug_assertions)]
        Some("--voices") => for (i, w) in [sound::Say::Hello, sound::Say::Giggle, sound::Say::Laugh].into_iter().enumerate() { for g in [true, false] { let _ = std::fs::write(format!("{}{i}{}.wav", a[1], if g { "h" } else { "c" }), sound::file(w, g, 0.5)); } },
        Some("--quit") => show::quit(),
        _ => show::run(),
    }
}
