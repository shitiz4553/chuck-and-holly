//! What you chose, in a small text file: %LOCALAPPDATA%\ChuckAndHolly\settings.txt
use std::path::PathBuf;
macro_rules! keep { ($($f:ident = $v:expr),* $(,)?; $($t:ident = $w:expr),* $(,)?) => {
    #[derive(Clone, Debug, PartialEq)]
    pub struct Keep { $(pub $f: i32,)* $(pub $t: String,)* }
    impl Default for Keep { fn default() -> Self { Keep { $($f: $v,)* $($t: $w.into(),)* } } }
    impl Keep {
        fn read(t: &str) -> Self {
            let mut k = Self::default();
            for l in t.lines() {
                let Some((n, v)) = l.split_once('=') else { continue };
                match n.trim() { $(stringify!($t) => { k.$t = v.trim().into(); continue })* _ => {} }
                let Ok(v) = v.trim().parse::<i32>() else { continue };
                match n.trim() {
                    $(stringify!($f) => k.$f = v,)*
                    // From the first version, when they always looked the same.
                    "body" => { k.h_body = v; k.c_body = v }
                    "colours" => { k.h_skin = v.clamp(0, 5); k.c_skin = 6 + v.clamp(0, 5) }
                    "mouth" => { k.h_mouth = v; k.c_mouth = v }
                    "size" => k.scale = [36, 50, 70][v.clamp(0, 2) as usize],
                    _ => {}
                }
            }
            k
        }
        fn text(&self) -> String { let mut s = String::new(); $(s += &format!("{}={}\n", stringify!($f), self.$f);)* $(s += &format!("{}={}\n", stringify!($t), self.$t.replace(['\n', '\r'], " "));)* s }
    }
} }
keep! {
    // Who's here: 0 both, 1 Holly, 2 Chuck. Then how each looks.
    who = 0, h_body = 0, c_body = 0, h_skin = 0, c_skin = 6, h_mouth = 0, c_mouth = 0, h_wear = 0, c_wear = 0, fest = 1,
    // Your own design: a colour you mixed (it's skin 22), ears, a pattern with its colour, and cheeks.
    h_hue = 285, h_tone = 62, c_hue = 160, c_tone = 55, h_ears = 0, c_ears = 0, h_marks = 0, c_marks = 0, h_ink = 0, c_ink = 0, h_cheeks = 0, c_cheeks = 0,
    // Whether new versions come by themselves.
    updates = 1,
    // How big, in hundredths, and how lively: 0 calm, 1 normal, 2 cheeky.
    scale = 50, lively = 1, saver = 0,
    dance = 1, sing = 1, hush = 1, breaks = 1, call = 1, files = 1, walk = 1, film = 0, cosy = 0,
    play = 1, climb = 1, chase = 1, grumpy = 1, pose = 1, eyes = 0,
    // They look in from the edges, walk over to your other screen, sway when you hum and come when you sigh.
    peeks = 1, visit = 1, sway = 1, sigh = 1,
    sound = 1, volume = 35, night = 1, mic = 0,
    // Minutes of a focus timer. Birthday as month * 100 + day.
    focus = 25, birthday = 0,
    // How much they react to small things, and which of those they don't (one bit each). Light, dark or like Windows.
    react = 75, off = 0, theme = 2,
    // Games: whether the hoop always moves, and your best.
    hoop_moves = 0, duels = 0, best_hoop = 0, best_balloon = 0, best_snack = 0, best_holes = 0, fish = 0,
    // What's around them: 1 sofa, 2 plant, 4 lights. A baby, and which animal it is.
    decor = 0, sofa_x = -1, plant_x = -1, pet = 0, gifts = 1, paints = 1, diary = 1, tricks = 0,
    // Where they live, in dots. -1 is where they start.
    holly_x = -1, chuck_x = -1,
    // At which edge they hang (1 left, 2 right, 3 above), and where along it.
    h_side = 0, h_at = 0, c_side = 0, c_at = 0,
    // Where the flowers are, and the day they last asked about them.
    pots_x = -1, habit_day = 0,
    // How well you know each other, and the days they last said something.
    warm = 0, note_day = 0, bed_day = 0, fest_day = 0, count_day = 0, friday = 0;
    holly = "Holly", chuck = "Chuck",
    // Your own words, a note, the day you look forward to, reminders and what's to do. Parts are split with |.
    words = "", note = "", event = "", event_day = "", remind = "", tasks = "", town = "",
    // Sticky notes: colour, place, who holds it (h, c or -) and words. Habits: how often, how many days in a row, the last day, and a name.
    sticks = "", habits = "",
    // Which microphone. Nothing is the one Windows uses.
    ear = "",
}
fn file() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("ChuckAndHolly").join("settings.txt")) }
impl Keep {
    pub fn load() -> Self { file().and_then(|f| std::fs::read_to_string(f).ok()).map(|t| Self::read(&t)).unwrap_or_default().sane() }
    /// First beside it and then in its place, so that a power cut never leaves half a file.
    pub fn save(&self) {
        let Some(f) = file() else { return };
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        let new = f.with_extension("new");
        if std::fs::write(&new, self.text()).is_ok() { let _ = std::fs::rename(new, f); }
    }
    pub fn sane(mut self) -> Self {
        let (b, m) = (crate::puppet::BODIES.len() as i32, crate::puppet::MOUTHS.len() as i32);
        for (v, a, z) in [(&mut self.who, 0, 2), (&mut self.h_body, 0, b - 1), (&mut self.c_body, 0, b - 1), (&mut self.h_skin, 0, crate::puppet::SKINS as i32), (&mut self.c_skin, 0, crate::puppet::SKINS as i32), (&mut self.h_hue, 0, 359), (&mut self.c_hue, 0, 359), (&mut self.h_tone, 0, 100), (&mut self.c_tone, 0, 100), (&mut self.h_ears, 0, 7), (&mut self.c_ears, 0, 7), (&mut self.h_marks, 0, 6), (&mut self.c_marks, 0, 6), (&mut self.h_ink, 0, 7), (&mut self.c_ink, 0, 7), (&mut self.h_cheeks, 0, 5), (&mut self.c_cheeks, 0, 5), (&mut self.h_side, 0, 3), (&mut self.c_side, 0, 3), (&mut self.h_mouth, 0, m - 1), (&mut self.c_mouth, 0, m - 1), (&mut self.h_wear, 0, 65535), (&mut self.c_wear, 0, 65535), (&mut self.scale, 26, 90), (&mut self.lively, 0, 2), (&mut self.volume, 0, 100), (&mut self.focus, 5, 90), (&mut self.react, 0, 100), (&mut self.theme, 0, 2), (&mut self.decor, 0, 7), (&mut self.pet, 0, b), (&mut self.tricks, 0, 0x3FF), (&mut self.warm, 0, 1_000_000)] { *v = (*v).clamp(a, z) }
        self.h_wear &= crate::puppet::ALL_WEAR;
        self.c_wear &= crate::puppet::ALL_WEAR;
        for (t, d) in [(&mut self.holly, "Holly"), (&mut self.chuck, "Chuck")] { if t.trim().is_empty() { *t = d.into() } }
        self
    }
    /// The colour of one of them: one of ours, or the one you mixed.
    pub fn colour(&self, girl: bool) -> usize { let (s, h, t) = if girl { (self.h_skin, self.h_hue, self.h_tone) } else { (self.c_skin, self.c_hue, self.c_tone) }; if s as usize >= crate::puppet::SKINS { crate::puppet::mixed(h, t) } else { s as usize } }
    pub fn own(&self, girl: bool) -> crate::puppet::Own { let (a, b, c, d) = if girl { (self.h_ears, self.h_marks, self.h_ink, self.h_cheeks) } else { (self.c_ears, self.c_marks, self.c_ink, self.c_cheeks) }; crate::puppet::Own { ears: a as u8, marks: b as u8, ink: c as u8, cheeks: d as u8 } }
    /// From 0 to 5: every step takes longer than the one before. It never goes down.
    pub fn level(&self) -> i32 { [10, 40, 120, 300, 700].iter().filter(|n| self.warm >= **n).count() as i32 }
    pub fn list(t: &str) -> Vec<String> { t.split('|').map(str::trim).filter(|v| !v.is_empty()).map(String::from).collect() }
    /// One more of a list. A line in it would split it.
    pub fn add(t: &mut String, v: &str) { let v = v.replace('|', "/"); if v.trim().is_empty() { return } if !t.is_empty() { t.push('|') } t.push_str(v.trim()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_comes_back_the_same() { let mut k = Keep { who: 2, h_body: 3, holly_x: -400, holly: "Mia = me".into(), ..Default::default() }; Keep::add(&mut k.tasks, "-milk | eggs"); Keep::add(&mut k.tasks, "+call"); assert_eq!(Keep::read(&k.text()), k); assert_eq!(Keep::list(&k.tasks), ["-milk / eggs", "+call"]) }
    #[test]
    fn nonsense_is_put_right() { let k = Keep::read("h_body=99\nscale=-4\nwhat=1\nc_mouth=x\nholly= \n").sane(); assert_eq!((k.h_body, k.scale, k.c_mouth, k.holly.as_str()), (crate::puppet::BODIES.len() as i32 - 1, 26, 0, "Holly")) }
    #[test]
    fn the_first_version_is_understood() { let k = Keep::read("body=2\ncolours=3\nmouth=1\nsize=0\ncosy=1\nholly_x=77\n").sane(); assert_eq!((k.h_body, k.c_body, k.h_skin, k.c_skin, k.c_mouth, k.scale, k.cosy, k.holly_x), (2, 2, 3, 9, 1, 36, 1, 77)) }
}
