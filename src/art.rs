//! Pictures that you keep: photos of them, a short clip, and what they painted. In your own Pictures folder.
use crate::days::Now;
use std::collections::HashMap;
use std::path::PathBuf;
use tiny_skia::*;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{FOLDERID_Pictures, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

pub fn folder() -> Option<PathBuf> {
    let home = if crate::desk::hidden_test() { PathBuf::from(std::env::var_os("LOCALAPPDATA")?) } else { unsafe { let p = SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None).ok()?; let s = p.to_string().ok().map(PathBuf::from); CoTaskMemFree(Some(p.0 as _)); s? } };
    let d = home.join("Chuck and Holly");
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}
/// A name that nothing has yet, so that no picture is ever written over.
pub fn place(what: &str, end: &str, n: Now) -> Option<PathBuf> {
    let d = folder()?;
    let name = format!("{what} {}-{:02}-{:02} {:02}.{:02}", n.y, n.m, n.d, n.hour, n.min);
    (1..100).map(|i| d.join(if i == 1 { format!("{name}.{end}") } else { format!("{name} ({i}).{end}") })).find(|f| !f.exists())
}
/// A light sky and a floor, behind them.
pub fn stage(w: u32, h: u32) -> Option<Pixmap> {
    let mut px = Pixmap::new(w, h)?;
    px.fill(Color::from_rgba8(202, 232, 255, 255));
    let mut p = Paint::default();
    p.set_color_rgba8(168, 214, 250, 255);
    px.fill_rect(Rect::from_xywh(0.0, h as f32 * 0.82, w as f32, h as f32 * 0.18)?, &p, Transform::identity(), None);
    Some(px)
}
/// Pictures that move, as a GIF that goes on for ever. `wait` is in hundredths of a second.
pub fn gif(all: &[Pixmap], wait: u16) -> Option<Vec<u8>> {
    let first = all.first()?;
    let (w, h) = (first.width() as u16, first.height() as u16);
    // The colours they have most of, and for the others the nearest of those.
    let mut n: HashMap<[u8; 3], u32> = HashMap::new();
    let key = |p: &[u8]| [p[0] & 0xF8, p[1] & 0xF8, p[2] & 0xF8];
    for f in all.iter().step_by(4) { for p in f.data().chunks_exact(4) { *n.entry(key(p)).or_default() += 1 } }
    let mut most: Vec<_> = n.into_iter().collect();
    most.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let tones: Vec<[u8; 3]> = most.iter().take(256).map(|v| v.0).collect();
    let mut near: HashMap<[u8; 3], u8> = HashMap::new();
    let mut b = vec![];
    b.extend(b"GIF89a"); b.extend(w.to_le_bytes()); b.extend(h.to_le_bytes()); b.extend([0xF7, 0, 0]);
    for i in 0..256 { let c = tones.get(i).copied().unwrap_or([0; 3]); b.extend(c.map(|v| v | v >> 5)) }
    b.extend([0x21, 0xFF, 11]); b.extend(b"NETSCAPE2.0"); b.extend([3, 1, 0, 0, 0]);
    for f in all {
        b.extend([0x21, 0xF9, 4, 4]); b.extend(wait.to_le_bytes()); b.extend([0, 0]);
        b.push(0x2C); b.extend([0; 4]); b.extend(w.to_le_bytes()); b.extend(h.to_le_bytes()); b.extend([0, 8]);
        let dots: Vec<u8> = f.data().chunks_exact(4).map(|p| { let k = key(p); *near.entry(k).or_insert_with(|| tones.iter().enumerate().min_by_key(|(_, t)| (0..3).map(|i| (t[i] as i32 - k[i] as i32).pow(2)).sum::<i32>()).map_or(0, |v| v.0 as u8)) }).collect();
        for part in squeeze(&dots).chunks(255) { b.push(part.len() as u8); b.extend(part) }
        b.push(0);
    }
    b.push(0x3B);
    Some(b)
}
fn squeeze(d: &[u8]) -> Vec<u8> {
    let (mut out, mut have, mut bits) = (vec![], 0u32, 0u32);
    let mut size = 9;
    let mut put = |v: u16, size: u32| { have |= (v as u32) << bits; bits += size; while bits >= 8 { out.push(have as u8); have >>= 8; bits -= 8 } };
    let mut book: HashMap<(u16, u8), u16> = HashMap::new();
    put(256, size);
    let mut next = 258u16;
    let mut now = d[0] as u16;
    for &v in &d[1..] {
        if let Some(n) = book.get(&(now, v)) { now = *n; continue }
        put(now, size);
        if next < 4096 { book.insert((now, v), next); if next == 1 << size { size += 1 } next += 1 } else { put(256, size); book.clear(); size = 9; next = 258 }
        now = v as u16;
    }
    put(now, size);
    put(257, size);
    put(0, 7);
    out
}
#[cfg(test)]
mod tests {
    #[test]
    fn a_gif_can_be_read_again() {
        // Unpacks what was packed, as any viewer would.
        let mut v = 7u32;
        let d: Vec<u8> = (0..60000).map(|i| { v = v.wrapping_mul(1664525).wrapping_add(1013904223); if i % 7 < 4 { (i / 900) as u8 } else { (v >> 24) as u8 } }).collect();
        let b = super::squeeze(&d);
        let (mut at, mut size, mut out): (usize, usize, Vec<u8>) = (0, 9, vec![]);
        let mut book: Vec<Vec<u8>> = vec![];
        let reset = |b: &mut Vec<Vec<u8>>| { *b = (0..258).map(|i| if i < 256 { vec![i as u8] } else { vec![] }).collect() };
        let mut last: Option<usize> = None;
        loop {
            let c = (0..size).map(|i| ((b[(at + i) / 8] >> ((at + i) % 8) & 1) as usize) << i).sum::<usize>();
            at += size;
            if c == 256 { reset(&mut book); size = 9; last = None; continue }
            if c == 257 { break }
            let word = if c < book.len() { book[c].clone() } else { let mut w = book[last.unwrap()].clone(); w.push(w[0]); w };
            if let Some(l) = last { if book.len() < 4096 { let mut w = book[l].clone(); w.push(word[0]); book.push(w); if book.len() == 1 << size && size < 12 { size += 1 } } }
            out.extend(&word);
            last = Some(c);
        }
        assert!(out == d);
    }
}
