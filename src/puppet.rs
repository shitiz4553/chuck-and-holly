//! Draws Chuck and Holly: the monsters from Chuckhole (src-tauri/src/monster.rs) with arms, hands and legs, and what they hold.
//! The ground is y = 0, the middle is x = 0, and up is less than 0. A body is on Chuckhole's own grid of 200.
use tiny_skia::*;

pub type Rgb = (u8, u8, u8);
pub const INK: Rgb = (31, 22, 51);
pub(crate) const DEEP: Rgb = (22, 13, 41);
pub(crate) const WHITE: Rgb = (255, 255, 255);
pub(crate) const PINK: Rgb = (255, 92, 154);
pub(crate) const HOT: Rgb = (255, 63, 122);
pub(crate) const SUN: Rgb = (255, 210, 63);
pub(crate) const ORANGE: Rgb = (255, 157, 77);
pub(crate) const BLUE: Rgb = (47, 123, 255);
pub(crate) const VIOLET: Rgb = (139, 92, 246);
/// How much room one needs, on its own grid: from the left, from the top, and how wide and tall.
pub const ROOM: (f32, f32, f32, f32) = (-170.0, -400.0, 340.0, 464.0);

const HORNS: &str = "M44 56C18 40 8 14 18 -8Q21 -13 26 -9C40 3 60 11 78 23ZM156 56C182 40 192 14 182 -8Q179 -13 174 -9C160 3 140 11 122 23Z";
const HEART: &str = "M0 21C-34 -1 -20 -27 0 -11C20 -27 34 -1 0 21Z";
pub(crate) const BOW: &str = "M0 0C-10 -22 -40 -24 -38 -3C-40 20 -12 18 0 0ZM0 0C10 -22 40 -24 38 -3C40 20 12 18 0 0Z";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Back { Horns, Icons, Papers, Bristles, Bells, Cat, Dog, Bear, Bunny, Panda, Fox, Penguin, Frog, Dino, Duck }
pub struct Body {
    pub name: &'static str,
    d: &'static str,
    /// How high its eyes are, how far from the middle and how big. Then a single one: how high and how big.
    eyes: [f32; 5],
    /// Its mouth: how high, half as wide and as tall.
    mouth: [f32; 3],
    teeth: usize,
    back: Back,
    horns: (f32, f32, f32),
    one: bool,
    /// How high it stands, and how far above that its shoulders are.
    lift: f32,
    sy: f32,
    /// Holly's bow: where, how big and how far turned. Chuck's hair: how high.
    bow: (f32, f32, f32, f32),
    hair: Option<f32>,
    blush: (f32, f32),
}
const ROUND: &str = "M100 10C149.7 10 190 50.3 190 100C190 149.7 149.7 190 100 190C50.3 190 10 149.7 10 100C10 50.3 50.3 10 100 10Z";
/// A wide head on a small round belly: what all the animals have in common.
const BEAST: Body = Body { name: "", d: "M100 -8C156 -8 190 24 190 68C190 92 184 106 178 118C186 134 188 150 184 164C178 184 138 190 100 190C62 190 22 184 16 164C12 150 14 134 22 118C16 106 10 92 10 68C10 24 44 -8 100 -8Z", eyes: [58.0, 40.0, 21.0, 56.0, 32.0], mouth: [102.0, 25.0, 19.0], teeth: 4, back: Back::Cat, horns: (0.0, 0.0, 1.0), one: false, lift: 26.0, sy: 60.0, bow: (54.0, -200.0, 0.78, 22.0), hair: None, blush: (68.0, 90.0) };
pub const MONSTERS: usize = 7;
pub const BODIES: [Body; 17] = [
    Body { name: "Tall and round", d: "M100 -34C152 -34 182 4 182 54L182 138C182 172 150 190 100 190C50 190 18 172 18 138L18 54C18 4 48 -34 100 -34Z", eyes: [46.0, 30.0, 25.0, 44.0, 36.0], mouth: [102.0, 34.0, 23.0], teeth: 5, back: Back::Horns, horns: (6.0, -38.0, 0.94), one: false, lift: 26.0, sy: 84.0, bow: (46.0, -236.0, 0.95, 18.0), hair: Some(-229.0), blush: (64.0, 74.0) },
    Body { name: "The first hole", d: ROUND, eyes: [78.0, 32.0, 24.0, 72.0, 34.0], mouth: [130.0, 36.0, 25.0], teeth: 5, back: Back::Horns, horns: (0.0, 0.0, 1.0), one: false, lift: 26.0, sy: 66.0, bow: (42.0, -200.0, 0.95, 18.0), hair: Some(-190.0), blush: (62.0, 108.0) },
    Body { name: "One big eye", d: ROUND, eyes: [78.0, 32.0, 24.0, 68.0, 35.0], mouth: [130.0, 36.0, 25.0], teeth: 5, back: Back::Horns, horns: (0.0, 0.0, 1.0), one: true, lift: 26.0, sy: 60.0, bow: (46.0, -198.0, 0.95, 20.0), hair: Some(-190.0), blush: (64.0, 106.0) },
    Body { name: "Little ghosts", d: "M100 6C150 6 184 44 184 98L184 176Q184 195 169 189L156 183Q144 178 133 184L116 193Q100 201 84 193L67 184Q56 178 44 183L31 189Q16 195 16 176L16 98C16 44 50 6 100 6Z", eyes: [80.0, 30.0, 23.0, 78.0, 31.0], mouth: [130.0, 30.0, 23.0], teeth: 4, back: Back::Icons, horns: (0.0, 0.0, 1.0), one: false, lift: 22.0, sy: 70.0, bow: (56.0, -172.0, 0.8, 24.0), hair: None, blush: (62.0, 106.0) },
    Body { name: "Pockets", d: "M24 40L176 40Q190 40 190 54L190 114C190 162 154 182 100 192C46 182 10 162 10 114L10 54Q10 40 24 40Z", eyes: [90.0, 31.0, 21.0, 88.0, 28.0], mouth: [138.0, 34.0, 22.0], teeth: 5, back: Back::Papers, horns: (0.0, 0.0, 1.0), one: false, lift: 26.0, sy: 58.0, bow: (66.0, -160.0, 0.72, 14.0), hair: None, blush: (60.0, 114.0) },
    Body { name: "Brushes", d: "M56 26L144 26Q190 26 190 72L190 144Q190 190 144 190L56 190Q10 190 10 144L10 72Q10 26 56 26Z", eyes: [80.0, 31.0, 23.0, 78.0, 30.0], mouth: [136.0, 35.0, 24.0], teeth: 5, back: Back::Bristles, horns: (0.0, 0.0, 1.0), one: false, lift: 26.0, sy: 64.0, bow: (58.0, -176.0, 0.8, 16.0), hair: None, blush: (62.0, 106.0) },
    Body { name: "Alarm clocks", d: "M100 20C147 20 184 57 184 104C184 151 147 186 100 186C53 186 16 151 16 104C16 57 53 20 100 20Z", eyes: [84.0, 29.0, 22.0, 80.0, 30.0], mouth: [136.0, 33.0, 23.0], teeth: 5, back: Back::Bells, horns: (0.0, 0.0, 1.0), one: false, lift: 26.0, sy: 62.0, bow: (0.0, -198.0, 0.8, 0.0), hair: None, blush: (56.0, 108.0) },
    Body { name: "Cats", ..BEAST },
    Body { name: "Dogs", back: Back::Dog, mouth: [104.0, 27.0, 20.0], bow: (34.0, -206.0, 0.78, 14.0), ..BEAST },
    Body { name: "Bears", back: Back::Bear, bow: (58.0, -196.0, 0.78, 24.0), ..BEAST },
    Body { name: "Bunnies", back: Back::Bunny, d: "M100 8C152 8 186 36 186 76C186 96 182 108 176 120C186 136 188 152 184 166C178 185 138 190 100 190C62 190 22 185 16 166C12 152 14 136 24 120C18 108 14 96 14 76C14 36 48 8 100 8Z", eyes: [70.0, 38.0, 21.0, 68.0, 31.0], mouth: [112.0, 24.0, 18.0], teeth: 2, sy: 56.0, bow: (0.0, -192.0, 0.8, 0.0), blush: (66.0, 101.0), ..BEAST },
    Body { name: "Pandas", back: Back::Panda, bow: (58.0, -196.0, 0.78, 24.0), blush: (70.0, 96.0), ..BEAST },
    Body { name: "Foxes", back: Back::Fox, d: "M100 -6C146 -6 176 18 184 50C188 66 196 78 206 90C196 104 186 112 177 120C186 136 188 152 184 166C178 185 138 190 100 190C62 190 22 185 16 166C12 152 14 136 23 120C14 112 4 104 -6 90C4 78 12 66 16 50C24 18 54 -6 100 -6Z", eyes: [56.0, 40.0, 20.0, 54.0, 31.0], blush: (70.0, 88.0), ..BEAST },
    Body { name: "Penguins", back: Back::Penguin, d: "M100 -26C150 -26 180 8 182 58C184 92 190 118 186 148C182 178 146 190 100 190C54 190 18 178 14 148C10 118 16 92 18 58C20 8 50 -26 100 -26Z", eyes: [52.0, 33.0, 21.0, 50.0, 30.0], mouth: [88.0, 24.0, 16.0], sy: 74.0, bow: (48.0, -222.0, 0.8, 20.0), blush: (58.0, 82.0), ..BEAST },
    Body { name: "Frogs", back: Back::Frog, d: "M100 16C156 16 192 44 192 86C192 102 187 114 181 124C188 138 189 152 184 165C178 185 138 190 100 190C62 190 22 185 16 165C11 152 12 138 19 124C13 114 8 102 8 86C8 44 44 16 100 16Z", eyes: [18.0, 46.0, 24.0, 18.0, 30.0], mouth: [86.0, 36.0, 24.0], sy: 54.0, bow: (0.0, -180.0, 0.72, 0.0), blush: (70.0, 80.0), ..BEAST },
    Body { name: "Baby dinosaurs", back: Back::Dino, eyes: [60.0, 40.0, 21.0, 58.0, 32.0], mouth: [104.0, 32.0, 21.0], teeth: 6, bow: (56.0, -196.0, 0.78, 24.0), ..BEAST },
    Body { name: "Ducks", back: Back::Duck, eyes: [50.0, 38.0, 21.0, 48.0, 31.0], mouth: [90.0, 34.0, 15.0], bow: (50.0, -202.0, 0.78, 22.0), blush: (70.0, 82.0), ..BEAST },
];
impl Body {
    /// From its own grid to the ground's.
    pub fn y(&self, v: f32) -> f32 { v * 0.92 - (self.lift + 174.0) }
    pub fn shoulder(&self) -> f32 { -(self.lift + self.sy) }
    pub fn lips(&self) -> f32 { self.y(self.mouth[0]) }
    pub fn brow(&self) -> f32 { self.y(if self.one { self.eyes[3] } else { self.eyes[0] }) }
    /// How far it sinks so that only its eyes look out of the hole.
    pub fn peek(&self) -> f32 { (-self.brow() - 34.0) / 330.0 }
    /// Leaning in from the side, turned this far: how far its middle is from the edge, so that both its eyes can be seen.
    pub fn peep(&self, deg: f32) -> f32 {
        let (g, r) = if self.one { (0.0, self.eyes[4]) } else { (self.eyes[1] * 0.92, self.eyes[2]) };
        let a = deg.to_radians();
        g * a.cos() + r * 0.92 + 30.0 - (self.shoulder() - self.brow()) * a.sin()
    }
    /// And upside down: how far its shoulders are above the edge.
    pub fn peep_down(&self) -> f32 { let r = if self.one { self.eyes[4] } else { self.eyes[2] }; self.shoulder() - self.brow() - r * 0.92 - 58.0 }
    pub fn kind(&self) -> Back { self.back }
    pub fn beast(&self) -> bool { self.back as u8 >= Back::Cat as u8 }
    pub fn beak(&self) -> bool { matches!(self.back, Back::Penguin | Back::Duck) }
    /// The colours that look most like the real animal: Holly's and Chuck's.
    pub fn own(&self) -> Option<(usize, usize)> { Some(match self.back { Back::Cat => (12, 13), Back::Dog => (17, 16), Back::Bear => (2, 17), Back::Bunny => (0, 14), Back::Panda => (12, 12), Back::Fox => (18, 14), Back::Penguin => (7, 20), Back::Frog => (19, 9), Back::Dino => (0, 9), Back::Duck => (21, 12), _ => return None }) }
    /// The top of its head, without what's on it.
    pub fn head(&self) -> f32 {
        self.y(match self.back { Back::Horns if self.horns.1 < 0.0 => -34.0, Back::Horns => 10.0, Back::Icons => 6.0, Back::Papers => 34.0, Back::Bristles => 20.0, Back::Bells => 20.0, Back::Bunny => 8.0, Back::Penguin => -26.0, Back::Frog => 14.0, _ => -8.0 })
    }
    /// The very top, with horns and all.
    pub fn peak(&self) -> f32 {
        self.y(match self.back { Back::Horns => -13.0 + self.horns.1, Back::Icons => -20.0, Back::Papers => -20.0, Back::Bristles => -17.0, Back::Bells => -8.0, Back::Bunny => -64.0, Back::Cat | Back::Fox => -46.0, Back::Penguin => -44.0, Back::Frog => -14.0, Back::Dino => -38.0, Back::Duck => -36.0, _ => -26.0 })
    }
}

/// Holly's colour, Chuck's, and the bow.
pub const COLOURS: [(&str, Rgb, Rgb, Rgb); 6] = [
    ("Pink and sky", (255, 134, 184), (92, 182, 255), HOT),
    ("Lemon and violet", (255, 216, 79), (169, 140, 255), PINK),
    ("Peach and mint", (255, 171, 115), (88, 220, 166), PINK),
    ("Coral and aqua", (255, 138, 128), (79, 214, 220), SUN),
    ("Cream and lilac", (255, 243, 220), (192, 162, 255), PINK),
    ("Rose and lime", (255, 127, 163), (165, 221, 82), VIOLET),
];
/// Colours that animals really have, for whoever wants them.
pub const NATURAL: [(&str, Rgb); 10] = [("Snow", (255, 248, 238)), ("Ginger", (255, 166, 84)), ("Grey", (158, 172, 204)), ("Night", (84, 78, 112)), ("Brown", (190, 128, 86)), ("Honey", (244, 194, 128)), ("Fox", (255, 132, 64)), ("Frog", (140, 216, 92)), ("Sea", (78, 112, 196)), ("Duckling", (255, 220, 76))];
pub const SKINS: usize = 22;
/// A colour that you mixed: which one, from 0 to 359, and how light, from 0 to 100.
pub fn mixed(hue: i32, tone: i32) -> usize { 0x100_0000 | (hue.rem_euclid(360) as usize) << 8 | tone.clamp(0, 100) as usize }
fn from_hue(hue: f32, sat: f32, light: f32) -> Rgb {
    let a = sat * light.min(1.0 - light);
    let f = |n: f32| { let k = (n + hue / 30.0) % 12.0; ((light - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)) * 255.0) as u8 };
    (f(0.0), f(8.0), f(4.0))
}
/// One colour of all: Holly's six, Chuck's six, and then the natural ones. Or your own.
pub fn skin(i: usize) -> Rgb { match i { _ if i & 0x100_0000 != 0 => { let t = (i & 0xFF) as f32 / 100.0; from_hue((i >> 8 & 0xFFFF) as f32, 0.96 - 0.1 * t, 0.46 + 0.46 * t) } 0..=5 => COLOURS[i].1, 6..=11 => COLOURS[i - 6].2, _ => NATURAL[(i - 12).min(9)].1 } }
/// Its bow, which has to stand out.
pub fn bow_of(i: usize) -> Rgb { if i & 0x100_0000 != 0 { let c = skin(i); return [HOT, VIOLET, SUN].into_iter().find(|b| !alike(*b, c)).unwrap_or(BLUE) } if i < 12 { COLOURS[i % 6].3 } else { [HOT, VIOLET, HOT, PINK, SUN, HOT, BLUE, HOT, PINK, HOT][(i - 12).min(9)] } }
/// What they can wear. The last three come by themselves on special days.
pub const WEAR: [(&str, u32); 7] = [("Glasses", 1), ("Sunglasses", 2), ("Scarf", 4), ("Bow tie", 64), ("Beanie", 8), ("Crown", 16), ("Flower", 32)];
/// These come with friendship: how many hearts it takes.
pub const GIFTS: [(&str, u32, i32); 5] = [("Beret", BERET, 1), ("Heart glasses", LOVELY, 2), ("Cape", CAPE, 3), ("Top hat", TOPHAT, 4), ("Medal", MEDAL, 5)];
pub const ALL_WEAR: i32 = 127 | (BERET | LOVELY | CAPE | TOPHAT | MEDAL) as i32;
pub const BERET: u32 = 1024;
/// A small headset with a microphone: for games and for calls.
pub const HEADSET: u32 = 2048;
pub const LOVELY: u32 = 4096;
pub const CAPE: u32 = 8192;
pub const TOPHAT: u32 = 16384;
pub const MEDAL: u32 = 32768;
pub const PARTY: u32 = 128;
pub const WITCH: u32 = 256;
pub const SANTA: u32 = 512;
pub const HATS: u32 = 8 | 16 | PARTY | WITCH | SANTA | BERET | TOPHAT;
/// Of these only one at a time fits.
pub fn put_on(now: u32, what: u32) -> u32 { let group = [3 | LOVELY, 4 | 64 | MEDAL, 8 | 16 | 32 | BERET | TOPHAT].into_iter().find(|g| g & what != 0).unwrap_or(what); if now & what != 0 { now & !what } else { now & !group | what } }
pub const MOUTHS: [&str; 4] = ["One tooth", "Kitten", "Small and toothy", "Big grin"];

/// What you changed about it: ears, a pattern and its colour, and cheeks. 0 is always how it was made.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Own { pub ears: u8, pub marks: u8, pub ink: u8, pub cheeks: u8 }
pub const EARS: [&str; 8] = ["Their own", "None", "Cat", "Bear", "Bunny", "Fox", "Horns", "Antennae"];
pub const MARKS: [&str; 7] = ["None", "Spots", "Stripes", "Hearts", "Stars", "Eye patch", "Light belly"];
pub const CHEEKS: [&str; 6] = ["Rosy", "None", "Hearts", "Stars", "Freckles", "Extra rosy"];
/// The colours of a pattern. The first is a darker one of its own.
pub const INKS: [Rgb; 8] = [(0, 0, 0), WHITE, PINK, SUN, ORANGE, VIOLET, BLUE, (44, 196, 141)];
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Look { pub girl: bool, pub body: usize, pub skin: usize, pub mouth: usize, pub wear: u32, pub own: Own }

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Eyes { #[default] Round, Happy, Hearts, Stars, Squeezed, Sleepy, Shut, Sad, Wide, Cross, Dizzy }
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Mouth { #[default] Own, Open, Oh, Yawn, Sad, Wobble, Small, Zip }

/// What it holds. How it's held is in the pose.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Prop { #[default] Nothing, Paper, Knob, Broom, Bag, Stick, Torch, Fan, Ball, Food, Easel, Gift, Rod, Umbrella, Horn, Rope, Cup, Juggle, Can }
pub const FOODS: [&str; 12] = ["Ice cream", "Pizza", "Fish", "Bone", "Honey", "Carrot", "Bamboo", "Grapes", "Steak", "Bread", "Strawberry", "Cookie"];
/// What it likes best.
pub fn favourite(body: usize, girl: bool) -> u8 { match BODIES[body.min(BODIES.len() - 1)].back { Back::Cat | Back::Penguin => 2, Back::Dog => 3, Back::Bear => 4, Back::Bunny => 5, Back::Panda => 6, Back::Fox => 7, Back::Dino => 8, Back::Duck => 9, Back::Frog => 10, _ => if girl { 0 } else { 1 } } }

/// One moment of one of them. Whatever is a number glides from one moment to the next.
macro_rules! pose { ($($f:ident = $v:expr),* $(,)?) => {
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Pose { $(pub $f: f32,)* pub eyes: Eyes, pub lips: Mouth, pub prop: Prop, pub food: u8,
        /// It looks in from the edge of your screen: 1 left, 2 right and 3 from above, where that edge is, and whether one hand is free.
        pub hang: u8, pub edge: f32, pub free: bool }
    impl Default for Pose { fn default() -> Self { Pose { $($f: $v,)* eyes: Eyes::Round, lips: Mouth::Own, prop: Prop::Nothing, food: 0, hang: 0, edge: 0.0, free: false } } }
    impl Pose {
        pub fn glide(&mut self, to: &Pose, k: f32) { $(self.$f += (to.$f - self.$f) * k;)* self.eyes = to.eyes; self.lips = to.lips; (self.hang, self.edge, self.free) = (to.hang, to.edge, to.free); if to.prop != Prop::Nothing { if (self.prop, self.food) != (to.prop, to.food) { self.hold = to.hold * k; self.level = to.level } self.prop = to.prop; self.food = to.food } }
        /// The same for two moments that nobody could tell apart. `s` is how many dots a step on the grid is.
        pub fn key(&self, s: f32) -> Vec<i32> { let mut v = vec![$((self.$f * if self.$f.abs() <= 2.0 { 60.0 } else { s * 2.0 }) as i32,)*]; v.push(self.eyes as i32); v.push(self.lips as i32); v.push(self.prop as i32 * 100 + self.food as i32); v.push(self.hang as i32 * 2 + self.free as i32); v }
        /// Where its room begins on the left. Beside the edge of a screen it has to have all its room on the inside.
        pub fn room(&self) -> f32 { match self.hang { 1 => self.edge - 10.0, 2 => self.edge + 10.0 - ROOM.2, _ => ROOM.0 } }
    }
} }
pose! {
    // How high it jumps, how far it leans and turns, and how it's squeezed.
    hop = 0.0, lean = 0.0, turn = 0.0, wide = 1.0, tall = 1.0, sit = 0.0,
    // Hands: across, and up or down from the shoulder. The elbow, and how open they are. Left and right.
    lx = -104.0, ly = 40.0, lbx = -110.0, lby = 4.0, lo = 0.0,
    rx = 104.0, ry = 40.0, rbx = 110.0, rby = 4.0, ro = 0.0,
    // Feet, from where they stand.
    lfx = 0.0, lfy = 0.0, rfx = 0.0, rfy = 0.0,
    look_x = 0.0, look_y = 0.0, gape = 0.0, shy = 0.0, blink = 0.0,
    // What it wears and holds, from 0 to 1.
    phones = 0.0, cap = 0.0, sign = 0.0, water = 0.0, popcorn = 0.0, battery = 0.0, cosy = 0.0, tears = 0.0,
    flower = 0.0, cookie = 0.0, cake = 0.0, mike = 0.0, laptop = 0.0,
    // Its legs hang over an edge, and how many hearts of three it has got when it's cross.
    dangle = 0.0, air = 0.0, hearts = 0.0, asks = 0.0,
    // How much of what it holds can be seen, and how far that is turned or used. A tail that wags, a tub, and cold sweat.
    hold = 0.0, level = 0.0, wag = 0.0, tub = 0.0, sweat = 0.0,
    // How far it has sunk into its hole, and how open that is.
    sink = 0.0, hole = 0.0,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bit { Heart, Note, Zed, Star, Confetti(u8), Bubble, Bolt, Wind, Paper, Drop, Flake, Cup }
#[derive(Clone, Copy, Debug)]
pub struct Speck { pub what: Bit, pub x: f32, pub y: f32, pub vx: f32, pub vy: f32, pub age: f32, pub life: f32, pub size: f32, pub turn: f32 }

/// Reads a path: M, L, Q, C and Z, always from the corner.
pub(crate) fn path(d: &str) -> Option<Path> {
    let mut p = PathBuilder::new();
    let mut n: Vec<f32> = Vec::with_capacity(6);
    let b = d.as_bytes();
    let (mut i, mut c) = (0, b'M');
    while i < b.len() {
        match b[i] {
            b' ' | b',' => i += 1,
            b'Z' => { p.close(); i += 1 }
            l if l.is_ascii_alphabetic() => { c = l; n.clear(); i += 1 }
            _ => {
                let s = i;
                i += 1;
                while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') { i += 1 }
                n.push(d[s..i].parse().ok()?);
                match (c, &n[..]) {
                    (b'M', &[x, y]) => p.move_to(x, y),
                    (b'L', &[x, y]) => p.line_to(x, y),
                    (b'Q', &[a, b, x, y]) => p.quad_to(a, b, x, y),
                    (b'C', &[a, b, c, d, x, y]) => p.cubic_to(a, b, c, d, x, y),
                    _ => continue,
                }
                n.clear();
            }
        }
    }
    p.finish()
}
pub(crate) fn oval(x: f32, y: f32, a: f32, b: f32) -> Option<Path> { Rect::from_ltrb(x - a, y - b, x + a, y + b).and_then(PathBuilder::from_oval) }
pub fn boxy(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let (r, mut p, k) = (r.min(w / 2.0).min(h / 2.0), PathBuilder::new(), 0.448);
    let q = r * k;
    p.move_to(x + r, y); p.line_to(x + w - r, y); p.cubic_to(x + w - q, y, x + w, y + q, x + w, y + r);
    p.line_to(x + w, y + h - r); p.cubic_to(x + w, y + h - q, x + w - q, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h); p.cubic_to(x + q, y + h, x, y + h - q, x, y + h - r);
    p.line_to(x, y + r); p.cubic_to(x, y + q, x + q, y, x + r, y); p.close();
    p.finish()
}
/// The darker side: the same colour, deeper instead of greyer.
pub(crate) fn deeper(c: Rgb) -> Rgb { let f = |v: u8| (240.0 * (v as f32 / 255.0).powf(1.75)) as u8; (f(c.0), f(c.1), f(c.2)) }
pub(crate) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb { let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) as u8; (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2)) }
fn alike(a: Rgb, b: Rgb) -> bool { let d = |a: u8, b: u8| (a as i32 - b as i32).abs(); d(a.0, b.0) + d(a.1, b.1) + d(a.2, b.2) < 110 }
fn pale(c: Rgb) -> bool { 0.30 * c.0 as f32 + 0.59 * c.1 as f32 + 0.11 * c.2 as f32 > 225.0 }
fn dark(c: Rgb) -> bool { 0.30 * c.0 as f32 + 0.59 * c.1 as f32 + 0.11 * c.2 as f32 <= 112.0 }
const PATCH: Rgb = (70, 60, 98);
const BEAK: Rgb = (255, 158, 44);
pub(crate) fn paint(c: Rgb, a: f32) -> Paint<'static> { let mut p = Paint::default(); p.set_color_rgba8(c.0, c.1, c.2, (a.clamp(0.0, 1.0) * 255.0) as u8); p.anti_alias = true; p }

/// Where it's drawn, and from where.
pub(crate) struct Pen<'a> { pub px: &'a mut Pixmap, pub t: Transform }
impl Pen<'_> {
    pub(crate) fn fade(&mut self, p: Option<Path>, c: Rgb, a: f32) { if let Some(p) = p { self.px.fill_path(&p, &paint(c, a), FillRule::Winding, self.t, None) } }
    pub(crate) fn fill(&mut self, p: Option<Path>, c: Rgb) { self.fade(p, c, 1.0) }
    pub(crate) fn dot(&mut self, x: f32, y: f32, r: f32, c: Rgb) { self.fill(oval(x, y, r, r), c) }
    pub(crate) fn line(&mut self, d: &str, c: Rgb, w: f32) {
        if let Some(p) = path(d) { self.px.stroke_path(&p, &paint(c, 1.0), &Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, self.t, None) }
    }
    pub(crate) fn at(&mut self, x: f32, y: f32, deg: f32, s: f32) -> Pen<'_> { let t = self.t.pre_translate(x, y).pre_concat(Transform::from_rotate(deg)).pre_scale(s, s); Pen { px: self.px, t } }
    pub(crate) fn heart(&mut self, x: f32, y: f32, s: f32, deg: f32, c: Rgb) { self.at(x, y, deg, s).fill(path(HEART), c) }
    pub(crate) fn star(&mut self, x: f32, y: f32, r: f32, c: Rgb) {
        let mut p = PathBuilder::new();
        for i in 0..10 { let (a, q) = (i as f32 * 0.6283 - 1.5708, if i % 2 == 1 { r * 0.48 } else { r }); let (u, v) = (x + q * a.cos(), y + q * a.sin()); if i == 0 { p.move_to(u, v) } else { p.line_to(u, v) } }
        p.close(); self.fill(p.finish(), c)
    }
    pub(crate) fn note(&mut self, x: f32, y: f32, s: f32, c: Rgb) { let mut p = self.at(x, y, 0.0, s); p.line("M4 14L4 -14Q8 -4 16 -3", c, 5.5); p.at(-3.0, 15.0, -18.0, 1.0).fill(oval(0.0, 0.0, 8.5, 7.0), c) }
}

/// Words, once for each size. The window that shows them is small, so this is fast enough.
pub struct Words(fontdue::Font, std::cell::RefCell<Vec<Drawn>>);
/// A line that Windows wrote, in letters our font doesn't have: which, how big, how wide, and every dot of it.
struct Drawn { t: String, size: i32, w: usize, dots: Vec<u8> }
impl Words {
    pub fn new() -> Self { Words(fontdue::Font::from_bytes(&include_bytes!("../fonts/lilita.ttf")[..], Default::default()).expect("the font"), Default::default()) }
    fn foreign(&self, s: &str) -> bool { s.chars().any(|c| !c.is_whitespace() && self.0.lookup_glyph_index(c) == 0) }
    /// The last few are kept, so that it isn't written again for every picture.
    fn by_windows<R>(&self, s: &str, size: f32, f: impl FnOnce(&Drawn) -> R) -> Option<R> {
        let px = size.round().max(1.0) as i32;
        let mut all = self.1.borrow_mut();
        if let Some(d) = all.iter().find(|d| d.size == px && d.t == s) { return Some(f(d)) }
        let d = unsafe { crate::show::written(s, px) }?;
        if all.len() > 11 { all.remove(0); }
        all.push(Drawn { t: s.into(), size: px, w: d.0, dots: d.1 });
        all.last().map(f)
    }
    pub fn wide(&self, s: &str, size: f32) -> f32 { if self.foreign(s) { if let Some(w) = self.by_windows(s, size, |d| d.w as f32) { return w } } s.chars().map(|c| self.0.metrics(c, size).advance_width).sum() }
    /// In lines that aren't wider than this. What doesn't fit in `most` lines ends with dots.
    pub fn lines(&self, t: &str, size: f32, wide: f32, most: usize) -> Vec<String> {
        let mut all: Vec<String> = vec![];
        for w in t.split_whitespace() {
            let mut w = w.to_string();
            while self.wide(&w, size) > wide { w.pop(); }
            match all.last_mut() { Some(l) if self.wide(&format!("{l} {w}"), size) <= wide => { l.push(' '); l.push_str(&w) } _ => all.push(w) }
        }
        if all.len() > most { all.truncate(most); if let Some(l) = all.last_mut() { while self.wide(&format!("{l}…"), size) > wide { l.pop(); } l.push('…') } }
        all
    }
    /// `y` is the line they stand on, all in dots.
    pub fn write(&self, px: &mut Pixmap, s: &str, size: f32, mut x: f32, y: f32, c: Rgb, a: f32) {
        let (w, h) = (px.width() as i32, px.height() as i32);
        if self.foreign(s) && self.by_windows(s, size, |d| {
            let (left, top) = (x.round() as i32, (y - size * 1.02).round() as i32);
            for (i, &v) in d.dots.iter().enumerate().filter(|(_, v)| **v > 0) {
                let (u, r) = (left + (i % d.w) as i32, top + (i / d.w) as i32);
                if u < 0 || r < 0 || u >= w || r >= h { continue }
                blend(&mut px.pixels_mut()[(r * w + u) as usize], c, v as f32 / 255.0 * a)
            }
        }).is_some() { return }
        for ch in s.chars() {
            let (m, bits) = self.0.rasterize(ch, size);
            let (left, top) = ((x + m.xmin as f32).round() as i32, (y - m.ymin as f32).round() as i32 - m.height as i32);
            for (i, &v) in bits.iter().enumerate().filter(|(_, v)| **v > 0) {
                let (u, w0) = (left + (i % m.width) as i32, top + (i / m.width) as i32);
                if u < 0 || w0 < 0 || u >= w || w0 >= h { continue }
                blend(&mut px.pixels_mut()[(w0 * w + u) as usize], c, v as f32 / 255.0 * a)
            }
            x += m.advance_width;
        }
    }
}

fn blend(at: &mut PremultipliedColorU8, c: Rgb, k: f32) {
    let f = |o: u8, n: u8| (o as f32 * (1.0 - k) + n as f32 * k) as u8;
    let al = f(at.alpha(), 255);
    *at = PremultipliedColorU8::from_rgba(f(at.red(), c.0).min(al), f(at.green(), c.1).min(al), f(at.blue(), c.2).min(al), al).unwrap_or(*at);
}

fn arm(p: &mut Pen, s: f32, sy: f32, [hx, hy, bx, by, open]: [f32; 5], c: Rgb) {
    let (hy, by) = (sy + hy, sy + by);
    let a = (hy - by).atan2(hx - bx);
    let up = if hy < by { 1.0 } else { -1.0 };
    let d = deeper(c);
    // In front of its own body it would be lost, so there it has a thin darker edge.
    let front = ((84.0 - hx.abs()) / 14.0).clamp(0.0, 1.0);
    for (dy, k, e) in [(6.0, d, 0.0), (1.0, mix(c, d, 0.85), front * 7.0), (0.0, c, 0.0)] {
        if dy == 1.0 && front == 0.0 { continue }
        let mut p = p.at(if dy > 0.0 { 1.0 } else { 0.0 }, dy, 0.0, 1.0);
        p.line(&format!("M{} {sy}Q{bx} {by} {hx} {hy}", s * 78.0), k, 21.0 + e);
        p.dot(hx, hy, 14.0 + e / 2.0, k);
        let mut finger = |t: f32, l: f32, w: f32| p.line(&format!("M{hx} {hy}L{} {}", hx + l * (a + t).cos(), hy + l * (a + t).sin()), k, w + e);
        if open > 0.1 { for (t, l) in [(-0.55, 20.0), (0.0, 23.0), (0.55, 20.0)] { finger(t, 8.0 + (l - 8.0) * open, 11.0) } }
        if front < 0.5 || open < 0.5 { finger(-s * up * 1.5, 18.0, 10.5) }
    }
    // And none where it grows out of the body.
    if front > 0.0 { p.dot(s * 67.0, sy, 15.0, c) }
}
fn leg(p: &mut Pen, s: f32, hip: f32, dx: f32, dy: f32, (c, foot): (Rgb, Rgb)) {
    let (x, d) = (s * 30.0, deeper(foot));
    let (fx, fy) = (x + dx, dy);
    p.line(&format!("M{x} {hip}L{fx} {}", fy - 14.0), deeper(c), 25.0);
    shoe(p, s, fx, fy, c, foot, d);
}
/// Sitting: the thigh comes towards you, so there's only its knee, and from there the leg hangs down.
fn hanging_leg(p: &mut Pen, s: f32, lift: f32, dx: f32, dy: f32, (c, foot): (Rgb, Rgb)) {
    let (kx, ky) = (s * 43.0, -lift + 4.0);
    let (fx, fy) = (s * 45.0 + dx, -lift + 60.0 + dy);
    let d = deeper(foot);
    p.line(&format!("M{kx} {ky}L{fx} {}", fy - 14.0), deeper(c), 25.0);
    shoe(p, s, fx, fy, c, foot, d);
    p.line(&format!("M{} {}L{kx} {ky}", s * 33.0, -lift - 15.0), mix(c, deeper(c), 0.8), 41.0);
    p.line(&format!("M{} {}L{kx} {ky}", s * 33.0, -lift - 17.0), c, 34.0);
}
fn shoe(p: &mut Pen, s: f32, fx: f32, fy: f32, c: Rgb, foot: Rgb, d: Rgb) {
    p.fill(path(&format!("M{} {}Q{} {} {fx} {}Q{} {} {} {}Z", fx - 17.0, fy - 8.0, fx - 18.0, fy - 22.0, fy - 22.0, fx + 18.0, fy - 22.0, fx + 17.0, fy - 8.0)), c);
    let m = fx + s * 5.0;
    p.fill(path(&format!("M{} {fy}Q{} {} {m} {}Q{} {} {} {fy}Q{m} {} {} {fy}Z", m - 23.0, m - 25.0, fy - 19.0, fy - 19.0, m + 25.0, fy - 19.0, m + 23.0, fy + 4.0, m - 23.0)), foot);
    p.fill(path(&format!("M{} {}Q{m} {} {} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z", m - 23.0, fy - 2.0, fy + 3.0, m + 23.0, fy - 2.0, m + 22.0, fy + 4.0, m + 15.0, fy + 4.0, m - 15.0, fy + 4.0, m - 22.0, fy + 4.0, m - 23.0, fy - 2.0)), d);
}

/// Three fingers around the edge of your screen.
fn paw(p: &mut Pen, x: f32, y: f32, dx: f32, dy: f32, c: Rgb) {
    let d = deeper(c);
    for (e, k, o) in [(7.0, mix(c, d, 0.85), 1.5), (0.0, c, 0.0)] {
        for i in [-1.0f32, 0.0, 1.0] { let l = if i == 0.0 { 19.0 } else { 16.0 }; let (x, y) = (x + dy * i * 13.5 + o, y + dx.abs() * i * 13.5 + o); p.line(&format!("M{} {}L{} {}", x - dx * 14.0, y - dy * 14.0, x + dx * l, y + dy * l), k, 14.0 + e) }
    }
}
/// The open mouth with teeth and a tongue.
fn gape(p: &mut Pen, y: f32, rx: f32, ry: f32, k: usize) {
    let (top, low) = (y - ry * 0.55, y + ry);
    let lip = |x: f32| top - ry * 0.15 * (1.0 - ((x - 100.0) / rx).powi(2));
    let d = format!("M{} {top}Q100 {} {} {top}Q{} {low} 100 {low}Q{} {low} {} {top}Z", 100.0 - rx, top - ry * 0.3, 100.0 + rx, 100.0 + rx * 1.02, 100.0 - rx * 1.02, 100.0 - rx);
    let Some(shape) = path(&d) else { return };
    if let Some(mut m) = Mask::new(p.px.width(), p.px.height()) {
        m.fill_path(&shape, FillRule::Winding, true, p.t);
        p.px.fill_path(&shape, &paint(DEEP, 1.0), FillRule::Winding, p.t, None);
        if let Some(t) = oval(100.0, y + ry * 1.02, rx * 0.6, ry * 0.46) { p.px.fill_path(&t, &paint(PINK, 1.0), FillRule::Winding, p.t, Some(&m)) }
    }
    let w = rx * 2.0 / k as f32;
    for i in 0..k {
        let l = 100.0 - rx + i as f32 * w + 1.0;
        let (r, c) = (l + w - 2.0, l + w / 2.0 - 1.0);
        let h = (lip(l) + lip(r)) / 2.0 + ry * 0.55 * (1.0 - ((i as f32 + 0.5) / k as f32 - 0.5).abs() * 0.5);
        p.fill(path(&format!("M{l} {}Q{c} {} {r} {}Q{} {h} {c} {h}Q{} {h} {l} {}Z", lip(l), lip(c), lip(r), r - 2.0, l + 2.0, lip(l))), WHITE);
    }
}
fn face(p: &mut Pen, b: &Body, look: &Look, o: &Pose, skin: Rgb) {
    // Lids are of what's around the eyes, and lines have to show on it.
    let skin = match b.back { Back::Panda => PATCH, Back::Penguin => (255, 250, 242), _ => skin };
    let shade = deeper(skin);
    let line = if dark(skin) { (255, 244, 226) } else { INK };
    let ink = if b.beast() && b.back != Back::Frog && b.back != Back::Dino { INK } else { line };
    let [y, rx, ry] = b.mouth;
    if b.beak() { beak(p, b, o) } else { match o.lips {
        Mouth::Own if o.gape < 0.12 => match look.mouth {
            0 => { p.line(&format!("M74 {}Q100 {} 126 {}", y - 7.0, y + 21.0, y - 7.0), ink, 8.0); p.fill(path(&format!("M105 {}L118 {}Q121 {} 113 {}Q105 {} 105 {}Z", y + 8.0, y + 1.0, y + 16.0, y + 18.0, y + 19.0, y + 8.0)), WHITE) }
            1 => p.line(&format!("M80 {0}Q80 {1} 90 {1}Q100 {1} 100 {2}Q100 {1} 110 {1}Q120 {1} 120 {0}", y - 6.0, y + 8.0, y - 5.0), ink, 7.5),
            2 => gape(p, y, rx, ry, b.teeth),
            _ => gape(p, y - 1.0, rx * 1.42, ry * 1.2, b.teeth + 1),
        },
        Mouth::Own | Mouth::Open => { let g = o.gape.max(if o.lips == Mouth::Open { 0.35 } else { 0.0 }); let w = if look.mouth == 3 { 1.35 } else { 1.0 }; gape(p, y, rx * w, ry * (0.45 + g * 0.75), b.teeth) }
        Mouth::Oh => { p.fill(oval(100.0, y + 2.0, 11.0, 13.0), DEEP); p.fill(oval(100.0, y + 9.0, 6.5, 5.0), PINK) }
        Mouth::Yawn => { let g = 0.35 + o.gape * 0.65; p.fill(oval(100.0, y + 2.0, 18.0 * g.max(0.6), 24.0 * g), DEEP); p.fill(oval(100.0, y + 14.0 * g, 11.0 * g, 8.0 * g), PINK) }
        Mouth::Sad => p.line(&format!("M82 {}Q100 {} 118 {}", y + 9.0, y - 11.0, y + 9.0), ink, 8.0),
        Mouth::Wobble => p.line(&format!("M76 {0}Q84 {1} 92 {0}Q100 {2} 108 {0}Q116 {1} 124 {0}", y + 2.0, y - 8.0, y + 12.0), ink, 7.5),
        Mouth::Zip => { p.line(&format!("M74 {y}L126 {y}"), (150, 144, 176), 9.0); for i in 0..6 { let x = 78.0 + i as f32 * 8.5; p.line(&format!("M{x} {}L{x} {}", y - 5.0, y + 5.0), INK, 2.6) } p.fill(boxy(120.0, y - 5.0, 10.0, 20.0, 4.0), SUN) }
        Mouth::Small => p.line(&format!("M91 {y}Q100 {} 109 {y}", y + 8.0), ink, 7.5),
    } }
    let [ey, gap, er, y1, r1] = b.eyes;
    let all: Vec<(f32, f32, f32, f32)> = if b.one { vec![(100.0, y1, r1, 0.0)] } else { vec![(100.0 - gap, ey, er, -1.0), (100.0 + gap, ey, er, 1.0)] };
    for (x, y, r, s) in all {
        let ball = |p: &mut Pen, r: f32| { if pale(skin) { p.dot(x, y, r + 4.0, shade) } p.dot(x, y, r, WHITE) };
        let (lx, ly) = (o.look_x * r * 0.3, o.look_y * r * 0.3);
        let dot = |p: &mut Pen, k: f32| { p.dot(x + lx, y + ly + r * 0.06, r * 0.56 * k, INK); p.dot(x + lx + r * 0.21 * k, y + ly - r * 0.17 * k, r * 0.18 * k, WHITE) };
        let shut = |p: &mut Pen| p.line(&format!("M{} {}Q{x} {} {} {}", x - r * 0.8, y + r * 0.1, y + r * 0.85, x + r * 0.8, y + r * 0.1), line, r * 0.34);
        match o.eyes {
            Eyes::Shut => shut(p),
            Eyes::Round | Eyes::Wide | Eyes::Sad | Eyes::Sleepy if o.blink > 0.5 => shut(p),
            Eyes::Round => { ball(p, r); dot(p, 1.0) }
            Eyes::Wide => { ball(p, r * 1.12); dot(p, 0.72) }
            Eyes::Happy => p.line(&format!("M{} {}Q{x} {} {} {}", x - r * 0.85, y + r * 0.4, y - r * 1.15, x + r * 0.85, y + r * 0.4), line, r * 0.42),
            Eyes::Hearts => { ball(p, r); p.heart(x, y + 1.0, r * 0.03, 0.0, (240, 52, 120)) }
            Eyes::Stars => { ball(p, r); p.star(x, y + 1.0, r * 0.76, (255, 170, 0)) }
            Eyes::Squeezed => { let s = if s == 0.0 { 1.0 } else { s }; p.line(&format!("M{} {}L{} {y}L{} {}", x + s * r * 0.52, y - r * 0.62, x - s * r * 0.48, x + s * r * 0.52, y + r * 0.62), line, r * 0.42) }
            Eyes::Sleepy => { ball(p, r); dot(p, 1.0); let q = r + 1.0; p.fill(path(&format!("M{} {}C{} {} {} {} {} {}Q{x} {} {} {}Z", x - q, y - 1.0, x - q, y - q * 1.33, x + q, y - q * 1.33, x + q, y - 1.0, y + 6.0, x - q, y - 1.0)), mix(skin, shade, 0.45)) }
            Eyes::Cross => {
                ball(p, r); dot(p, 0.95);
                let q = r + 2.0;
                if s == 0.0 { p.fill(path(&format!("M{} {}L{} {}L{} {}L{} {}Z", x - q, y - r * 0.3, x - q, y - q - 1.0, x + q, y - q - 1.0, x + q, y - r * 0.3)), skin); p.line(&format!("M{0} {2}L{1} {2}", x - r, x + r, y - r * 0.32), shade, 6.0) }
                else { p.fill(path(&format!("M{} {}L{} {}L{} {}L{} {}Z", x - s * q, y - r * 0.02, x - s * q, y - q - 1.0, x + s * q, y - q - 1.0, x + s * q * 0.6, y - r * 0.9)), skin); p.line(&format!("M{} {}L{} {}", x - s * r * 1.0, y - r * 0.12, x + s * r * 0.55, y - r * 0.92), shade, 6.5) }
            }
            Eyes::Dizzy => {
                ball(p, r);
                let mut d = String::new();
                for i in 0..22 { let (a, q) = (i as f32 * 0.62 + o.lean * 0.1, r * 0.78 * i as f32 / 21.0); d += &format!("{}{} {}", if i == 0 { "M" } else { "L" }, x + q * a.cos(), y + q * a.sin()) }
                p.line(&d, INK, r * 0.17)
            }
            Eyes::Sad if s == 0.0 => { ball(p, r); dot(p, 1.12) }
            Eyes::Sad => { ball(p, r); dot(p, 1.12); let q = r + 2.0; p.fill(path(&format!("M{} {}L{} {}L{} {}L{} {}Z", x + s * q, y - r * 0.12, x + s * q, y - q - 1.0, x - s * q, y - q - 1.0, x - s * q * 0.5, y - r * 0.92)), skin); p.line(&format!("M{} {}L{} {}", x + s * r * 1.0, y - r * 0.2, x - s * r * 0.4, y - r * 1.0), shade, 5.0) }
        }
    }
}
fn back(p: &mut Pen, b: &Body, skin: Rgb, wag: f32, ears: u8) {
    let sunny = alike(skin, SUN);
    match b.back {
        _ if ears != 0 && !b.beast() => {}
        Back::Horns => { let t = p.t.pre_translate(b.horns.0, b.horns.1).pre_scale(b.horns.2, 1.0); Pen { px: p.px, t }.fill(path(HORNS), if sunny || alike(skin, ORANGE) { if sunny { ORANGE } else { SUN } } else { SUN }) }
        Back::Icons => for (x, y, r, c) in [(48.0, 24.0, -17.0, BLUE), (100.0, 4.0, 4.0, SUN), (152.0, 24.0, 18.0, PINK)] { let mut q = p.at(x, y, r, 1.0); q.fill(boxy(-23.0, -23.0, 46.0, 46.0, 12.0), c); q.fade(boxy(-12.0, -14.0, 24.0, 15.0, 5.0), WHITE, 0.92) },
        Back::Papers => for (x, y, r, c) in [(58.0, 26.0, -13.0, SUN), (101.0, 16.0, 3.0, PINK), (145.0, 27.0, 14.0, (255, 243, 208))] { let mut q = p.at(x, y, r, 1.0); q.fill(boxy(-21.0, -33.0, 42.0, 66.0, 5.0), c); q.fade(boxy(-14.0, -24.0, 28.0, 5.0, 2.5), INK, 0.14); q.fade(boxy(-14.0, -14.0, 22.0, 5.0, 2.5), INK, 0.14) },
        Back::Bristles => for i in -3i32..=3 { let c = match (sunny || alike(skin, ORANGE), i % 2 != 0) { (true, true) => PINK, (true, false) => (255, 148, 188), (false, true) => (255, 125, 46), _ => (255, 160, 98) }; p.at(100.0 + i as f32 * 19.0, 34.0, i as f32 * 7.0, 1.0).fill(boxy(-9.0, -50.0 + i.abs() as f32 * 3.0, 18.0, 72.0, 9.0), c) },
        Back::Bells => { for s in [-1.0f32, 1.0] { p.at(100.0 + s * 56.0, 30.0, s * 36.0, 1.0).fill(path("M-32 10C-32 -30 32 -30 32 10Z"), if sunny { PINK } else { SUN }) } p.fill(boxy(93.0, -2.0, 14.0, 30.0, 7.0), deeper(skin)) }
        _ => behind(p, b.back, skin, wag, ears == 0),
    }
    // Others than its own, where the top of its head is.
    if ears > 1 {
        let top = (b.head() + b.lift + 174.0) / 0.92;
        let narrow = match b.back { Back::Papers | Back::Bristles => 1.0, _ if b.beast() => 1.0, _ => 0.92 };
        let mut q = p.at(100.0 * (1.0 - narrow), top + 8.0 + if b.beast() { 0.0 } else { 9.0 }, 0.0, narrow);
        match ears {
            2 => behind(&mut q, Back::Cat, skin, f32::NAN, true),
            3 => behind(&mut q, Back::Bear, skin, f32::NAN, true),
            4 => behind(&mut q, Back::Bunny, skin, f32::NAN, true),
            5 => behind(&mut q, Back::Fox, skin, f32::NAN, true),
            6 => { let c = if sunny { ORANGE } else { SUN }; q.at(0.0, -18.0, 0.0, 1.0).fill(path(HORNS), c) }
            _ => for (d, x) in [("M76 10Q70 -26 52 -42", 52.0), ("M124 10Q130 -26 148 -42", 148.0)] { q.line(d, deeper(skin), 8.0); let c = if sunny { PINK } else { SUN }; q.dot(x, -46.0, 14.0, deeper(c)); q.dot(x, -48.0, 13.0, c) },
        }
    }
}
/// What an animal has behind its body: ears and a tail.
/// Without a wag there's no tail, only the ears.
fn behind(p: &mut Pen, k: Back, c: Rgb, wag: f32, ears: bool) {
    let tail_too = !wag.is_nan();
    let wag = if tail_too { wag } else { 0.0 };
    let (d, inner, light) = (deeper(c), if pale(c) || alike(c, (255, 134, 184)) { (255, 178, 206) } else { mix(c, (255, 190, 210), 0.62) }, mix(c, WHITE, 0.6));
    let both = |p: &mut Pen, f: &dyn Fn(&mut Pen)| for s in [1.0f32, -1.0] { let t = p.t.pre_translate(100.0, 0.0).pre_scale(s, 1.0); f(&mut Pen { px: p.px, t }) };
    match k {
        Back::Cat => {
            if tail_too { let mut tail = p.at(172.0, 164.0, wag * 0.6, 1.0); let mut tail = tail.at(-172.0, -164.0, 0.0, 1.0);
            tail.line("M168 168C214 176 236 150 222 122C214 106 226 92 236 98", d, 25.0); tail.line("M168 166C212 172 232 148 219 121C211 104 224 90 235 96", c, 20.0); }
            if ears { both(p, &|p| { p.fill(path("M24 8C36 -20 56 -40 70 -47Q78 -50 80 -40C86 -16 88 14 82 40Z"), d); p.fill(path("M22 6C34 -22 54 -42 68 -49Q76 -52 78 -42C84 -18 86 12 80 38Z"), c); p.fill(path("M42 2C50 -14 58 -24 65 -29Q69 -30 70 -24C72 -10 73 6 70 20Z"), inner) }) }
        }
        Back::Fox => {
            if tail_too { let mut tail = p.at(160.0, 176.0, wag * 0.6, 1.0); let mut tail = tail.at(-160.0, -176.0, 0.0, 1.0);
            tail.fill(path("M150 182C196 196 250 168 250 112C250 92 240 78 230 68C226 92 206 104 190 122C176 138 160 152 150 182Z"), d); tail.fill(path("M150 178C194 190 246 164 246 110C246 92 238 78 230 68C226 92 206 104 190 120C174 136 158 150 150 178Z"), c);
            tail.fill(path("M230 68C240 78 247 92 246 112C240 118 234 112 228 118C220 114 212 116 206 108C218 98 228 86 230 68Z"), WHITE); }
            if ears { both(p, &|p| { p.fill(path("M20 6C34 -24 58 -46 74 -52Q82 -54 84 -44C90 -16 92 16 84 44Z"), d); p.fill(path("M18 4C32 -26 56 -48 72 -54Q80 -56 82 -46C88 -18 90 14 82 42Z"), c); p.fill(path("M52 -39C60 -47 67 -52 72 -54Q80 -56 82 -46C84 -38 85 -30 86 -22Q70 -36 52 -39Z"), PATCH); p.fill(path("M42 4C50 -10 58 -20 66 -24C72 -10 74 8 71 22Z"), light) }) }
        }
        Back::Bear | Back::Panda => {
            let (o, i) = if k == Back::Panda { (PATCH, mix(PATCH, WHITE, 0.22)) } else { (c, inner) };
            if tail_too { p.dot(188.0, 158.0, 17.0, if k == Back::Panda { WHITE } else { d }) }
            if ears { both(p, &|p| { p.dot(65.0, 7.0, 31.0, deeper(o)); p.dot(63.0, 3.0, 31.0, o); p.dot(62.0, 5.0, 17.0, i) }) }
        }
        Back::Bunny => {
            if tail_too { p.dot(190.0, 156.0, 20.0, light) }
            for (x, y, s, r) in [(66.0, 26.0, 1.0, -9.0), (134.0, 26.0, -1.0, 11.0)].into_iter().filter(|_| ears) { let mut q = p.at(x, y, r, 1.0); q.fill(path(&format!("M{} 6C{} -40 {} -88 0 -90C{} -88 {} -40 {} 6Z", -23.0 * s, -31.0 * s, -21.0 * s, 21.0 * s, 31.0 * s, 23.0 * s)), d); q.fill(path("M-21 6C-29 -40 -20 -86 -1 -88C18 -86 27 -40 21 6Z"), c); q.fill(path("M-10 0C-15 -36 -10 -70 -1 -72C8 -70 13 -36 10 0Z"), inner) }
        }
        Back::Dog => { let mut tail = p.at(174.0, 158.0, wag, 1.0); tail.line("M-2 2Q40 -6 48 -42", d, 24.0); tail.line("M-2 -1Q38 -9 46 -43", c, 20.0) }
        Back::Penguin => if ears { for (x, y) in [(84.0, -40.0), (101.0, -47.0), (118.0, -39.0)] { p.line(&format!("M100 -14Q{} -30 {x} {y}", (x + 100.0) / 2.0), c, 12.0) } },
        Back::Duck => { p.fill(path("M160 170C196 172 222 150 232 120C236 112 228 108 222 112C206 122 186 124 172 132Z"), d); p.fill(path("M160 166C194 168 220 146 230 118C234 110 226 106 220 110C204 120 184 122 170 130Z"), c); for (x, y) in [(86.0, -28.0), (102.0, -36.0), (120.0, -27.0)].into_iter().filter(|_| ears) { p.line(&format!("M102 2Q{} -16 {x} {y}", (x + 100.0) / 2.0 - 4.0), c, 11.0) } }
        Back::Dino => {
            p.fill(path("M140 186C190 192 236 178 254 138Q257 128 247 131C226 142 200 136 176 122Z"), d); p.fill(path("M140 182C190 188 232 174 251 136Q254 126 244 129C224 140 200 134 176 120Z"), c);
            let s = if alike(c, SUN) || alike(c, ORANGE) { HOT } else { SUN };
            for (x, y, r, k) in [(38.0, 14.0, -44.0, 0.8), (67.0, -4.0, -20.0, 0.95), (100.0, -10.0, 0.0, 1.1), (133.0, -4.0, 20.0, 0.95), (162.0, 14.0, 44.0, 0.8), (222.0, 126.0, 14.0, 0.5)].into_iter().filter(|v| ears || v.0 > 200.0) { p.at(x, y, r, k).fill(path("M-22 12Q-6 -8 -4 -24Q0 -30 4 -24Q6 -8 22 12Z"), s) }
        }
        Back::Frog => both(p, &|p| p.dot(47.0, 21.0, 36.0, d)),
        _ => {}
    }
}
/// And what it has on it: a light belly, a muzzle, patches and a nose.
fn front(p: &mut Pen, b: &Body, look: &Look, c: Rgb) {
    let light = if pale(c) { WHITE } else { mix(c, WHITE, if dark(c) { 0.8 } else { 0.66 }) };
    let (y, girl) = (b.mouth[0], look.girl);
    let belly = |p: &mut Pen, c: Rgb| p.fill(oval(100.0, 163.0, 47.0, 25.0), c);
    let muzzle = |p: &mut Pen| { p.fill(oval(100.0, y - 3.0, 41.0, 28.0), light) };
    let nose = |p: &mut Pen, c: Rgb, k: f32| p.at(100.0, y - 21.0, 0.0, k).fill(path("M-13 -6Q0 -11 13 -6Q16 -1 9 5Q0 12 -9 5Q-16 -1 -13 -6Z"), c);
    match b.back {
        Back::Cat => {
            belly(p, light); muzzle(p); nose(p, PINK, 0.72);
            let m = if pale(c) { if girl { ORANGE } else { (158, 172, 204) } } else { deeper(c) };
            for (d, w) in [("M100 -2L100 20", 10.0), ("M80 2L83 17", 9.0), ("M120 2L117 17", 9.0)] { p.line(d, m, w) }
            for s in [-1.0f32, 1.0] { for (u, v) in [(-9.0, -5.0), (3.0, 4.0)] { p.line(&format!("M{} {}L{} {}", 100.0 + s * 62.0, y - 6.0 + u * 0.7, 100.0 + s * 94.0, y - 6.0 + u + v), if dark(c) { light } else { INK }, 3.6) } }
        }
        Back::Dog => {
            belly(p, light);
            let ear = if dark(c) { mix(c, WHITE, 0.3) } else { mix(c, (110, 62, 40), 0.52) };
            p.fill(oval(if girl { 60.0 } else { 140.0 }, 56.0, 34.0, 36.0), mix(c, ear, 0.6));
            muzzle(p); nose(p, INK, 1.0);
            if look.own.ears == 0 { for s in [-1.0f32, 1.0] { let t = p.t.pre_translate(100.0, 0.0).pre_scale(s, 1.0); let mut q = Pen { px: p.px, t }; q.fill(path("M52 2C74 -12 98 4 104 34C110 62 108 92 94 97C78 102 72 74 68 52C65 34 60 18 52 2Z"), deeper(ear)); q.fill(path("M52 0C74 -14 97 2 102 32C108 60 105 88 92 92C78 96 73 72 69 50C66 32 60 16 52 0Z"), ear) } }
        }
        Back::Bear => { p.heart(100.0, 160.0, 1.25, 0.0, light); muzzle(p); nose(p, (112, 62, 48), 1.0) }
        Back::Bunny => { belly(p, light); p.fill(oval(100.0, y - 4.0, 34.0, 23.0), light); nose(p, HOT, 0.62) }
        Back::Panda => { p.fill(path("M22 118C40 132 160 132 178 118C184 130 187 140 186 150C150 160 50 160 14 150C13 140 16 130 22 118Z"), PATCH); for s in [-1.0f32, 1.0] { p.at(100.0 + s * 42.0, 61.0, s * 24.0, 1.0).fill(oval(0.0, 0.0, 28.0, 34.0), PATCH) } nose(p, INK, 0.85) }
        Back::Fox => { p.fill(path("M-6 90C22 74 54 82 74 96Q88 78 100 78Q112 78 126 96C146 82 178 74 206 90C190 108 170 122 146 126Q100 134 54 126C30 122 10 108 -6 90Z"), light); belly(p, light); nose(p, INK, 0.9) }
        Back::Penguin => p.fill(path("M100 22C112 2 164 6 164 54C164 78 158 92 162 116C166 158 142 184 100 184C58 184 34 158 38 116C42 92 36 78 36 54C36 6 88 2 100 22Z"), (255, 250, 242)),
        Back::Frog => { for s in [-1.0f32, 1.0] { p.dot(100.0 + s * 46.0, 18.0, 35.0, c) } p.fill(oval(100.0, 154.0, 60.0, 33.0), light); for s in [-1.0, 1.0] { p.dot(100.0 + s * 7.0, 54.0, 3.2, deeper(c)) } }
        Back::Dino => { belly(p, light); for y in [152.0, 166.0] { p.line(&format!("M{} {y}Q100 {} {} {y}", 62.0, y + 6.0, 138.0), mix(light, c, 0.45), 4.0) } for (x, y, r) in [(34.0, 40.0, 7.0), (46.0, 22.0, 5.0), (168.0, 44.0, 7.0), (156.0, 24.0, 5.0)] { p.dot(x, y, r, deeper(c)) } for s in [-1.0, 1.0] { p.dot(100.0 + s * 8.0, 80.0, 3.4, deeper(c)) } }
        Back::Duck => belly(p, light),
        _ => {}
    }
}
/// A pattern that you chose. It ends where the body does.
fn marks(p: &mut Pen, b: &Body, own: Own, c: Rgb) {
    let ink = if own.ink == 0 { mix(c, deeper(c), 0.75) } else { INKS[own.ink as usize % INKS.len()] };
    let (Some(shape), Some(mut m)) = (path(b.d), Mask::new(p.px.width(), p.px.height())) else { return };
    m.fill_path(&shape, FillRule::Winding, true, p.t);
    let t = p.t;
    let mut put = |d: Option<Path>, x: f32, y: f32, deg: f32, k: f32, c: Rgb| if let Some(d) = d { p.px.fill_path(&d, &paint(c, 1.0), FillRule::Winding, t.pre_translate(x, y).pre_concat(Transform::from_rotate(deg)).pre_scale(k, k), Some(&m)) };
    let top = (b.head() + b.lift + 174.0) / 0.92;
    let all = [(26.0, top + 34.0, 13.0), (62.0, top + 13.0, 9.0), (150.0, top + 18.0, 14.0), (182.0, top + 62.0, 9.0), (22.0, 138.0, 11.0), (44.0, 168.0, 14.0), (164.0, 150.0, 15.0), (136.0, 178.0, 9.0), (100.0, 160.0, 8.0)];
    match own.marks {
        1 => for (x, y, r) in all { put(oval(0.0, 0.0, r, r), x, y, 0.0, 1.0, ink) },
        2 => { for (i, y) in [top + 30.0, top + 58.0, 128.0, 152.0, 174.0].into_iter().enumerate() { let l = [38.0, 30.0, 34.0, 44.0, 34.0][i]; for s in [-1.0f32, 1.0] { put(path(&format!("M{} {}Q{} {} {} 0Q{} {} {} {}Z", s * -8.0, -8.0, s * l * 0.5, -7.0, s * l, s * l * 0.5, 7.0, s * -8.0, 8.0)), 100.0 - s * 100.0, y, 0.0, 1.0, ink) } } put(path("M-7 -9L7 -9L0 28Z"), 100.0, top, 0.0, 1.0, ink); for x in [-26.0, 26.0] { put(path("M-6 -7L6 -7L0 20Z"), 100.0 + x, top + 2.0, 0.0, 1.0, ink) } }
        3 => for (i, (x, y, r)) in all.into_iter().enumerate() { put(path(HEART), x, y, i as f32 * 37.0 % 50.0 - 25.0, r / 21.0, ink) },
        4 => for (x, y, r) in all { let mut q = PathBuilder::new(); for i in 0..10 { let (a, u) = (i as f32 * 0.6283 - 1.5708, if i % 2 == 1 { r * 0.6 } else { r * 1.25 }); if i == 0 { q.move_to(u * a.cos(), u * a.sin()) } else { q.line_to(u * a.cos(), u * a.sin()) } } q.close(); put(q.finish(), x, y, 0.0, 1.0, ink) },
        5 => { let [ey, gap, er, y1, r1] = b.eyes; if b.one { put(oval(0.0, 0.0, r1 * 1.45, r1 * 1.4), 104.0, y1, 0.0, 1.0, ink) } else { put(oval(0.0, 0.0, er * 1.5, er * 1.65), 100.0 + gap + 3.0, ey + 1.0, 14.0, 1.0, ink) } }
        6 => { let l = if own.ink == 0 { mix(c, WHITE, if dark(c) { 0.8 } else { 0.66 }) } else { ink }; put(oval(0.0, 0.0, 54.0, 34.0), 100.0, 168.0, 0.0, 1.0, l) }
        _ => {}
    }
}
fn cheeks(p: &mut Pen, b: &Body, kind: u8, shy: f32) {
    for k in [-1.0f32, 1.0] {
        let (x, y, more) = (100.0 + k * b.blush.0, b.blush.1, 1.0 + 0.45 * shy);
        match kind {
            1 => {}
            2 => p.heart(x, y, 0.42 * more, k * -8.0, (255, 80, 135)),
            3 => p.star(x, y, 11.5 * more, (255, 176, 20)),
            4 => for (dx, dy) in [(-8.0, -3.0), (0.0, 4.0), (8.0, -3.0)] { p.dot(x + dx * more, y + dy, 2.8, (186, 92, 60)) },
            5 => { p.fade(oval(x, y, 19.0 * more, 14.0 * more), (255, 80, 135), 0.35); p.fade(oval(x, y, 14.0 * more, 10.0 * more), (255, 80, 135), 0.75) }
            _ => p.fade(oval(x, y, 11.0 + 5.0 * shy, 7.5 + 3.5 * shy), (255, 80, 135), 0.75),
        }
    }
}
/// A beak instead of a mouth. It opens as far as a mouth would.
fn beak(p: &mut Pen, b: &Body, o: &Pose) {
    let [y, rx, ry] = b.mouth;
    let duck = b.back == Back::Duck;
    let g = match o.lips { Mouth::Own => o.gape, Mouth::Open => o.gape.max(0.4), Mouth::Oh => 0.55, Mouth::Yawn => 0.4 + o.gape * 0.6, _ => 0.0 }.clamp(0.0, 1.0);
    let zip = o.lips == Mouth::Zip;
    let low = y + 3.0 + ry * (0.5 + 1.25 * g);
    let edge = deeper(BEAK);
    p.fill(path(&format!("M{} {y}Q{} {low} 100 {low}Q{} {low} {} {y}Z", 100.0 - rx * 0.8, 100.0 - rx * 0.62, 100.0 + rx * 0.62, 100.0 + rx * 0.8)), edge);
    if g > 0.1 { let deep = low - 5.0; p.fill(path(&format!("M{} {y}Q{} {deep} 100 {deep}Q{} {deep} {} {y}Z", 100.0 - rx * 0.66, 100.0 - rx * 0.5, 100.0 + rx * 0.5, 100.0 + rx * 0.66)), DEEP); p.fill(oval(100.0, low - 8.0, rx * 0.34, 5.0 * g), PINK) }
    // The corners go up when it's fine and down when it isn't.
    let k = match o.lips { Mouth::Sad | Mouth::Wobble => 7.0, Mouth::Small => 0.0, _ => -4.0 };
    let top = y - ry * if duck { 1.0 } else { 1.35 };
    let d = if duck { format!("M{} {}Q{} {top} 100 {top}Q{} {top} {} {}Q{} {} 100 {}Q{} {} {} {}Z", 100.0 - rx, y + k, 100.0 - rx * 0.5, 100.0 + rx * 0.5, 100.0 + rx, y + k, 100.0 + rx * 0.8, y + 9.0, y + 6.0 - k * 0.6, 100.0 - rx * 0.8, y + 9.0, 100.0 - rx, y + k) } else { format!("M{} {}Q{} {top} 100 {top}Q{} {top} {} {}Q100 {} {} {}Z", 100.0 - rx, y - 2.0 + k, 100.0 - rx * 0.4, 100.0 + rx * 0.4, 100.0 + rx, y - 2.0 + k, y + 17.0 - k, 100.0 - rx, y - 2.0 + k) };
    p.fill(path(&d), BEAK);
    for s in [-1.0, 1.0] { p.dot(100.0 + s * 6.0, top + 7.0, 2.2, edge) }
    if zip { let u = y + 3.0; p.line(&format!("M{} {u}L{} {u}", 100.0 - rx * 0.8, 100.0 + rx * 0.8), (150, 144, 176), 7.0); for i in 0..5 { let x = 100.0 + (i as f32 - 2.0) * rx * 0.34; p.line(&format!("M{x} {}L{x} {}", y - 2.0, y + 8.0), INK, 2.4) } }
}

fn wear(p: &mut Pen, b: &Body, look: &Look, o: &Pose, c: Rgb, brow: f32, head: f32) {
    let w = look.wear;
    let [ey, gap, er, y1, r1] = b.eyes;
    let eyes: Vec<(f32, f32, f32)> = if b.one { vec![(0.0, b.y(y1), r1 * 0.92)] } else { vec![(-gap * 0.92, b.y(ey), er * 0.92), (gap * 0.92, b.y(ey), er * 0.92)] };
    let chin = b.lips() + b.mouth[2] * 0.92 + 9.0;
    let tone = if look.girl { VIOLET } else { HOT };
    let tone = if alike(tone, c) { BLUE } else { tone };
    if w & 1 != 0 {
        for (x, y, r) in &eyes { let q = r * 1.16; if let Some(k) = oval(*x, *y, q, q) { p.px.stroke_path(&k, &paint(INK, 1.0), &Stroke { width: 6.0, ..Default::default() }, p.t, None) } }
        if !b.one { p.line(&format!("M-7 {0}Q0 {1} 7 {0}", brow - 3.0, brow - 9.0), INK, 6.0) }
    }
    if w & 2 != 0 && !matches!(o.eyes, Eyes::Hearts | Eyes::Stars) {
        for (x, y, r) in &eyes { p.fill(boxy(x - r * 1.22, y - r * 0.86, r * 2.44, r * 1.9, r * 0.75), INK); p.line(&format!("M{} {}L{} {}", x - r * 0.62, y + r * 0.1, x - r * 0.2, y - r * 0.4), (120, 108, 160), 5.0) }
        p.line(&format!("M-76 {0}L76 {0}", brow - 8.0), INK, 6.0);
    }
    if w & 4 != 0 {
        let d = deeper(tone);
        p.fill(path(&format!("M30 {}L58 {}L62 {}L36 {}Z", chin + 14.0, chin + 8.0, chin + 58.0, chin + 62.0)), d);
        // As wide as the body is there: a round one gets narrow below.
        let round = !b.horns.1.is_sign_negative() && matches!(b.back, Back::Horns | Back::Bells) || b.back == Back::Bells;
        let half = if round { let q = (chin - b.y(100.0)) / 86.0; 86.0 * (1.0 - q * q).max(0.3).sqrt() } else if b.back == Back::Papers { 66.0 } else if b.beast() { 78.0 } else { 84.0 };
        p.fill(path(&format!("M-{half} {0}Q0 {1} {half} {0}Q{5} {2} {6} {3}Q0 {4} -{6} {3}Q-{5} {2} -{half} {0}Z", chin - 12.0, chin + 14.0, chin, chin + 9.0, chin + 36.0, half + 6.0, half - 5.0)), tone);
    }
    if w & LOVELY != 0 && !matches!(o.eyes, Eyes::Hearts | Eyes::Stars) {
        for (x, y, r) in &eyes { p.heart(*x, y + 2.0, r * 0.062, 0.0, HOT); p.heart(*x, y + 1.0, r * 0.046, 0.0, (255, 150, 186)); p.dot(x - r * 0.42, y - r * 0.3, r * 0.15, WHITE) }
        if !b.one { p.line(&format!("M-9 {0}L9 {0}", brow - 4.0), HOT, 6.0) }
    }
    if w & MEDAL != 0 { let y = chin + 4.0; p.line(&format!("M-22 {}L0 {}L22 {}", y - 6.0, y + 26.0, y - 6.0), BLUE, 10.0); p.dot(0.0, y + 36.0, 19.0, (232, 150, 20)); p.dot(0.0, y + 34.0, 17.0, SUN); p.star(0.0, y + 35.0, 11.0, WHITE) }
    if w & HEADSET != 0 && o.phones < 0.3 {
        let (brow, top) = if b.back == Back::Frog { (b.y(74.0), b.y(-30.0)) } else { (brow, head - 5.0) };
        let k = (62, 54, 92);
        p.line(&format!("M-80 {brow}C-84 {0} -44 {top} 0 {top}C44 {top} 84 {0} 80 {brow}", (brow + top) / 2.0 - 14.0), k, 7.0);
        for h in [-1.0, 1.0] { p.fill(boxy(h * 82.0 - 10.0, brow - 18.0, 20.0, 36.0, 10.0), k) }
        p.line(&format!("M-82 {}Q-80 {} -40 {}", brow + 16.0, b.lips() + 6.0, b.lips() + 8.0), k, 5.0); p.dot(-38.0, b.lips() + 8.0, 7.5, HOT);
    }
    if w & 64 != 0 { let mut q = p.at(0.0, chin + 9.0, 0.0, 0.72); q.at(1.0, 5.0, 0.0, 1.0).fill(path(BOW), deeper(tone)); q.fill(path(BOW), tone); q.dot(0.0, 0.0, 9.0, mix(tone, WHITE, 0.45)) }
    if o.cap > 0.5 { return }
    let y = head + 20.0;
    if w & 8 != 0 {
        p.fill(path(&format!("M-62 {y}C-62 {0} -36 {1} 0 {1}C36 {1} 62 {0} 62 {y}Z", y - 44.0, y - 62.0)), tone);
        p.line(&format!("M-60 {y}Q0 {} 60 {y}", y - 16.0), mix(tone, WHITE, 0.4), 18.0);
        p.dot(0.0, y - 62.0, 15.0, WHITE);
    }
    if w & BERET != 0 { let k = if alike(c, HOT) { VIOLET } else { HOT }; p.line(&format!("M-6 {}L-2 {}", y - 40.0, y - 56.0), k, 8.0); p.fill(path(&format!("M-58 {y}C-96 {0} -70 {1} -14 {1}C44 {1} 78 {0} 52 {y}Q0 {2} -58 {y}Z", y - 12.0, y - 48.0, y - 14.0)), k); p.line(&format!("M-54 {y}Q0 {} 50 {y}", y - 15.0), deeper(k), 8.0) }
    if w & TOPHAT != 0 { let k = (62, 54, 92); p.fill(boxy(-42.0, y - 76.0, 84.0, 72.0, 9.0), k); p.fill(boxy(-42.0, y - 28.0, 84.0, 15.0, 2.0), HOT); p.fill(oval(0.0, y - 6.0, 68.0, 10.0), k) }
    if w & 16 != 0 {
        let y = y - 8.0;
        p.fill(path(&format!("M-36 {y}L-44 {0}L-20 {1}L0 {2}L20 {1}L44 {0}L36 {y}Q0 {3} -36 {y}Z", y - 42.0, y - 22.0, y - 52.0, y + 8.0)), if alike(c, SUN) { (255, 170, 20) } else { SUN });
        for (x, u) in [(-44.0, -44.0), (0.0, -54.0), (44.0, -44.0)] { p.dot(x, y + u, 6.5, HOT) }
    }
    if w & 32 != 0 {
        let mut q = p.at(-48.0, y, -12.0, 1.0);
        for i in 0..5 { let a = i as f32 * 1.2566 - 1.57; q.dot(15.0 * a.cos(), 15.0 * a.sin(), 12.5, WHITE) }
        q.dot(0.0, 0.0, 9.5, SUN);
    }
    if w & (PARTY | WITCH) != 0 {
        let (k, d) = if w & WITCH != 0 { ((92, 60, 168), (255, 150, 50)) } else { (BLUE, SUN) };
        if w & WITCH != 0 { p.fill(oval(0.0, y - 6.0, 74.0, 12.0), k) }
        p.fill(path(&format!("M-38 {0}L4 {1}L38 {0}Q0 {2} -38 {0}Z", y - 8.0, y - 92.0, y + 6.0)), k);
        if w & WITCH != 0 { p.line(&format!("M-33 {0}Q0 {1} 33 {0}", y - 18.0, y - 8.0), d, 9.0) } else { for (x, u) in [(-14.0, -22.0), (12.0, -28.0), (0.0, -52.0)] { p.dot(x, y + u, 6.5, d) } p.dot(4.0, y - 92.0, 11.0, HOT) }
    }
    if w & SANTA != 0 {
        p.fill(path(&format!("M-62 {y}C-58 {0} -20 {1} 20 {2}C62 {3} 88 {4} 98 {5}C78 {6} 68 {7} 60 {y}Z", y - 46.0, y - 70.0, y - 62.0, y - 54.0, y - 26.0, y + 12.0, y - 10.0, y - 12.0)), (236, 52, 66));
        p.line(&format!("M-60 {y}Q0 {} 60 {y}", y - 20.0), WHITE, 18.0);
        p.dot(98.0, y + 16.0, 14.0, WHITE);
    }
}

/// Something to eat, about 60 high and in the middle.
pub(crate) fn food(q: &mut Pen, i: u8) {
    const LEAF: Rgb = (82, 190, 96);
    match i {
        0 => { q.fill(path("M-15 2L15 2L0 36Z"), (232, 170, 98)); q.line("M-8 6L4 24", (204, 136, 70), 2.6); q.line("M8 6L-4 24", (204, 136, 70), 2.6); q.dot(0.0, -9.0, 19.0, PINK); q.dot(-9.0, -3.0, 10.0, PINK); q.dot(9.0, -3.0, 10.0, PINK); q.dot(-6.0, -15.0, 4.5, (255, 190, 214)); q.dot(3.0, -29.0, 6.0, HOT) }
        1 => { q.fill(path("M-30 -22Q0 -36 30 -22L3 32Q0 36 -3 32Z"), (255, 206, 92)); q.line("M-28 -21Q0 -34 28 -21", (218, 142, 74), 11.0); for (x, y, r) in [(-9.0, -7.0, 7.0), (10.0, -9.0, 6.5), (1.0, 10.0, 6.0)] { q.dot(x, y, r, (232, 76, 66)) } }
        2 => { q.fill(path("M14 0L34 -17Q30 0 34 17Z"), (58, 150, 226)); q.fill(oval(-4.0, 0.0, 27.0, 16.0), (92, 182, 255)); q.dot(-18.0, -4.0, 4.4, WHITE); q.dot(-18.5, -4.0, 2.4, INK); q.line("M-6 -9Q0 0 -6 9", (58, 150, 226), 3.0) }
        3 => { for (x, y) in [(-22.0, -8.0), (-22.0, 8.0), (22.0, -8.0), (22.0, 8.0)] { q.dot(x, y, 10.5, (255, 246, 228)) } q.fill(boxy(-22.0, -7.5, 44.0, 15.0, 4.0), (255, 246, 228)); q.line("M-14 4L14 4", (226, 208, 180), 3.0) }
        4 => { q.fill(path("M-22 -14L22 -14C32 6 26 28 14 30L-14 30C-26 28 -32 6 -22 -14Z"), (226, 146, 62)); q.fill(boxy(-25.0, -24.0, 50.0, 13.0, 5.0), (255, 200, 60)); q.fill(path("M-6 -12Q-7 4 -1 4Q5 4 4 -12Z"), (255, 200, 60)); q.fill(boxy(-15.0, 6.0, 30.0, 15.0, 4.0), (255, 243, 214)); q.heart(0.0, 13.0, 0.26, 0.0, HOT) }
        5 => { for d in ["M0 -18Q-14 -26 -14 -38", "M0 -18L0 -42", "M0 -18Q14 -26 14 -38"] { q.line(d, LEAF, 7.0) } q.fill(path("M-15 -14Q0 -26 15 -14Q12 14 0 38Q-12 14 -15 -14Z"), (255, 140, 52)); q.line("M-9 -4L-1 -3", (226, 104, 24), 3.0); q.line("M8 8L2 9", (226, 104, 24), 3.0) }
        6 => { q.line("M0 38L0 -34", (120, 200, 92), 13.0); for y in [-14.0, 10.0] { q.line(&format!("M-6 {y}L6 {y}"), (76, 158, 62), 4.0) } q.fill(path("M4 -20Q22 -40 34 -30Q26 -14 4 -20Z"), LEAF); q.fill(path("M-4 -4Q-24 -20 -34 -8Q-24 6 -4 -4Z"), LEAF) }
        7 => { q.line("M0 -26L4 -38", (128, 92, 60), 5.0); for (x, y) in [(-16.0, -16.0), (0.0, -18.0), (16.0, -16.0), (-9.0, -1.0), (9.0, -1.0), (0.0, 14.0)] { q.dot(x, y, 11.0, VIOLET); q.dot(x - 3.5, y - 3.5, 3.0, (200, 172, 255)) } }
        8 => { q.fill(path("M-30 -2C-30 -28 14 -34 28 -14C38 4 18 26 -4 24C-20 24 -30 14 -30 -2Z"), (255, 214, 206)); q.fill(path("M-24 -1C-24 -22 12 -27 23 -12C31 2 15 19 -4 18C-17 18 -24 10 -24 -1Z"), (224, 84, 84)); q.dot(8.0, -4.0, 7.5, WHITE) }
        9 => { q.fill(path("M-30 -2C-36 -24 -12 -26 0 -26C12 -26 36 -24 30 -2L26 22Q24 26 20 26L-20 26Q-24 26 -26 22Z"), (206, 134, 70)); q.fill(path("M-24 -4C-28 -19 -10 -20 0 -20C10 -20 28 -19 24 -4L21 20L-21 20Z"), (255, 226, 172)) }
        10 => { q.fill(path("M-24 -12C-20 -26 20 -26 24 -12C26 6 10 26 0 32C-10 26 -26 6 -24 -12Z"), (240, 62, 86)); q.fill(path("M-20 -18Q-8 -34 0 -20Q8 -34 20 -18Q8 -10 0 -16Q-8 -10 -20 -18Z"), LEAF); for (x, y) in [(-10.0, -2.0), (8.0, -3.0), (0.0, 11.0)] { q.dot(x, y, 2.4, SUN) } }
        _ => { q.dot(0.0, 0.0, 26.0, (214, 148, 82)); q.dot(0.0, -1.5, 23.0, (236, 178, 112)); for (x, y) in [(-9.0, -7.0), (7.0, -10.0), (10.0, 6.0), (-5.0, 8.0)] { q.dot(x, y, 4.2, (104, 60, 40)) } }
    }
}
pub(crate) fn ball(q: &mut Pen, r: f32, turn: f32) {
    q.dot(0.0, 0.0, r, (226, 96, 22)); q.dot(-r * 0.03, -r * 0.05, r * 0.94, (255, 140, 48));
    let mut q = q.at(0.0, 0.0, turn, r / 30.0);
    for d in ["M-28 0L28 0", "M0 -28L0 28", "M-20 -20Q-6 0 -20 20", "M20 -20Q6 0 20 20"] { q.line(d, (120, 52, 20), 3.0) }
}
pub(crate) fn gift(q: &mut Pen, open: f32) {
    q.fill(boxy(-34.0, -46.0, 68.0, 46.0, 7.0), (122, 78, 232)); q.fill(boxy(-34.0, -46.0, 68.0, 41.0, 7.0), VIOLET); q.fill(boxy(-8.0, -46.0, 16.0, 46.0, 1.0), SUN);
    let mut l = q.at(-38.0, -46.0, -62.0 * open, 1.0);
    l.fill(boxy(0.0, -16.0, 76.0, 18.0, 6.0), (160, 122, 255)); l.fill(boxy(30.0, -16.0, 16.0, 18.0, 1.0), SUN); l.at(38.0, -18.0, 0.0, 0.62).fill(path(BOW), HOT); l.dot(38.0, -18.0, 5.5, (255, 150, 186));
}
/// What it holds in its hands now.
fn holds(p: &mut Pen, b: &Body, o: &Pose, sy: f32, girl: bool) {
    let (mx, my, k, l) = ((o.lx + o.rx) / 2.0, sy + (o.ly + o.ry) / 2.0, o.hold.min(1.0), o.level);
    let (rx, ry) = (o.rx, sy + o.ry);
    match o.prop {
        Prop::Nothing => {}
        Prop::Paper => { let mut q = p.at(mx, my - 14.0, 6.0 * l, k); q.fill(boxy(-25.0, -31.0, 52.0, 66.0, 5.0), (214, 206, 240)); q.fill(boxy(-26.0, -34.0, 52.0, 66.0, 5.0), WHITE); for (i, w) in [34.0, 26.0, 34.0, 18.0].into_iter().enumerate() { q.fill(boxy(-18.0, -24.0 + i as f32 * 13.0, w, 5.5, 2.5), [HOT, (196, 180, 236), (196, 180, 236), BLUE][i]) } }
        Prop::Knob => {
            let mut q = p.at(mx, my - 6.0, 0.0, k);
            q.dot(0.0, 3.0, 45.0, (90, 78, 128)); q.dot(0.0, 0.0, 45.0, (236, 230, 252));
            for i in 0..11 { let a = (-225.0 + 27.0 * i as f32).to_radians(); q.dot(37.0 * a.cos(), 37.0 * a.sin(), 4.0, if i as f32 <= l * 10.0 + 0.2 && l > 0.004 { HOT } else { (196, 184, 224) }) }
            q.dot(0.0, 1.5, 27.0, (100, 58, 206)); q.dot(0.0, 0.0, 26.0, VIOLET);
            let mut n = q.at(0.0, 0.0, -135.0 + 270.0 * l, 1.0); n.line("M0 -9L0 -19", WHITE, 7.0);
        }
        Prop::Broom => { let mut q = p.at(mx, my, 16.0 * l, k); q.line("M0 -78L0 52", (196, 128, 72), 10.0); q.fill(path("M-9 48L9 48L30 92Q0 100 -30 92Z"), SUN); q.fill(boxy(-12.0, 44.0, 24.0, 11.0, 4.0), HOT); for x in [-14.0, 0.0, 14.0] { q.line(&format!("M{} 62L{x} 88", x * 0.5), (232, 164, 30), 3.0) } }
        Prop::Bag => { let mut q = p.at(rx + 6.0, ry + 10.0, 5.0 * l, k); q.fill(path("M-9 -8C-44 14 -48 62 -26 72Q0 80 26 72C48 62 44 14 9 -8Z"), (72, 64, 104)); q.fill(path("M-14 -20Q0 -12 14 -20L9 -4L-9 -4Z"), (72, 64, 104)); q.line("M-11 -5L11 -5", HOT, 6.0); q.line("M-22 24Q-28 40 -22 54", (120, 110, 160), 5.0) }
        Prop::Stick => { let mut q = p.at(mx, my - 10.0, -18.0, k); q.fill(boxy(-15.0, -20.0, 30.0, 46.0, 8.0), BLUE); q.fill(boxy(-10.0, -38.0, 20.0, 20.0, 2.0), (206, 200, 226)); for x in [-5.0, 2.0] { q.fill(boxy(x, -33.0, 4.0, 7.0, 1.0), INK) } q.heart(0.0, 4.0, 0.36, 0.0, WHITE) }
        Prop::Torch => { let s = if girl { -1.0 } else { 1.0 }; let (x, y) = if girl { (o.lx, sy + o.ly) } else { (rx, ry) }; let mut q = p.at(x, y - 4.0, 0.0, k); q.fade(path(&format!("M{} -14L{} -74L{} 66L{} 14Z", 24.0 * s, 74.0 * s, 74.0 * s, 24.0 * s)), (255, 226, 90), 0.55); q.fill(boxy(if s > 0.0 { -20.0 } else { -14.0 }, -9.0, 34.0, 18.0, 6.0), (72, 64, 104)); q.fill(boxy(if s > 0.0 { 12.0 } else { -28.0 }, -15.0, 16.0, 30.0, 5.0), HOT) }
        Prop::Fan => { let mut q = p.at(rx, ry - 6.0, 26.0 * l, k); q.line("M0 10L0 -20", (196, 128, 72), 8.0); q.dot(0.0, -44.0, 30.0, HOT); q.dot(0.0, -45.0, 25.0, (255, 178, 206)); q.heart(0.0, -44.0, 0.6, 0.0, WHITE) }
        Prop::Ball => { let mut q = p.at(mx, my - 8.0, 0.0, k); ball(&mut q, 31.0, l * 90.0) }
        Prop::Food => { let mut q = p.at(mx, my - 12.0, 0.0, k * (1.0 - 0.55 * l.clamp(0.0, 1.0))); food(&mut q, o.food) }
        Prop::Easel => {
            let mut q = p.at(if girl { 118.0 } else { -118.0 }, -4.0, 0.0, k * 0.92);
            for d in ["M-30 0L-8 -128", "M30 0L8 -128", "M0 -8L0 -120"] { q.line(d, (196, 128, 72), 8.0) }
            q.fill(boxy(-46.0, -116.0, 92.0, 74.0, 5.0), (214, 206, 240)); q.fill(boxy(-46.0, -119.0, 92.0, 74.0, 5.0), WHITE);
            if l > 0.1 { q.dot(26.0, -100.0, 9.0, SUN) } if l > 0.3 { q.fill(boxy(-40.0, -62.0, 80.0, 12.0, 4.0), (120, 208, 110)) } if l > 0.5 { q.heart(-20.0, -76.0, 0.5, 0.0, HOT) } if l > 0.75 { q.heart(6.0, -76.0, 0.5, 0.0, BLUE) }
            let (hx, hy) = if girl { (rx, ry) } else { (o.lx, sy + o.ly) };
            let mut q = p.at(hx, hy - 6.0, if girl { 50.0 } else { -50.0 }, k); q.line("M0 12L0 -24", (196, 128, 72), 6.0); q.line("M0 -26L0 -34", [HOT, BLUE, SUN][(l * 9.0) as usize % 3], 11.0)
        }
        Prop::Gift => { let mut q = p.at(mx, my + 16.0, 0.0, k * 0.9); gift(&mut q, 0.0) }
        Prop::Rod => { let mut q = p.at(rx, ry, 0.0, k); q.line(&format!("M-14 16L70 {}", -84.0 + 16.0 * l), (196, 128, 72), 7.0); q.dot(-6.0, 9.0, 9.0, HOT) }
        Prop::Umbrella => { let mut q = p.at(rx, ry, -14.0 + 4.0 * l, k); q.line("M0 20L0 -120", (90, 78, 128), 6.0); q.fill(path("M-108 -108C-100 -186 100 -186 108 -108Q90 -124 72 -108Q54 -124 36 -108Q18 -124 0 -108Q-18 -124 -36 -108Q-54 -124 -72 -108Q-90 -124 -108 -108Z"), HOT); q.fill(path("M-36 -108C-34 -186 34 -186 36 -108Q18 -124 0 -108Q-18 -124 -36 -108Z"), (255, 178, 206)) }
        Prop::Horn => { let s = if girl { 1.0 } else { -1.0 }; let mut q = p.at(20.0 * s, b.lips() + 6.0, 0.0, k); q.fill(path(&format!("M0 -8L{} -34Q{} 0 {} 34L0 8Z", 66.0 * s, 78.0 * s, 66.0 * s)), HOT); q.fill(oval(67.0 * s, 0.0, 8.0, 34.0), (255, 178, 206)); q.fill(boxy(if s > 0.0 { -8.0 } else { -6.0 }, -10.0, 14.0, 20.0, 5.0), VIOLET) }
        Prop::Rope => { let s = if l >= 0.0 { 1.0 } else { -1.0 }; p.line(&format!("M{} {}Q{} {} {} {}", mx, my, mx + 40.0 * s, my + 4.0, 168.0 * s, my), (226, 176, 108), 10.0 * k) }
        Prop::Cup => { let mut q = p.at(rx + 20.0, ry - 8.0, 20.0 * l, k); q.fill(boxy(-15.0, -18.0, 30.0, 34.0, 7.0), HOT); q.fill(oval(0.0, -17.0, 13.0, 4.0), (138, 75, 44)) }
        Prop::Can => { let s = if l >= 0.0 { 1.0f32 } else { -1.0 }; let (x, y) = if s > 0.0 { (rx, ry) } else { (o.lx, sy + o.ly) }; let t = p.t.pre_translate(x, y).pre_scale(s * k, k).pre_concat(Transform::from_rotate(24.0 * l.abs())); let mut q = Pen { px: p.px, t }; q.line("M30 14L62 -14", (28, 148, 104), 10.0); q.fill(path("M52 -26L74 -8L78 -14L58 -32Z"), SUN); q.line("M-2 -14Q-34 -22 -26 16", (28, 148, 104), 7.0); q.fill(boxy(-20.0, -14.0, 54.0, 44.0, 9.0), (28, 148, 104)); q.fill(boxy(-20.0, -17.0, 54.0, 43.0, 9.0), (44, 196, 141)); q.heart(7.0, 4.0, 0.5, 0.0, WHITE) }
        Prop::Juggle => for i in 0..3 { let a = l * std::f32::consts::TAU + i as f32 * 2.094; let mut q = p.at(66.0 * a.cos(), b.peak() - 26.0 + 44.0 * a.sin(), 0.0, k); q.dot(0.0, 0.0, 15.0, [HOT, SUN, BLUE][i]); q.dot(-5.0, -5.0, 4.0, WHITE) },
    }
}

/// Draws one of them. `s` is how many dots a step on the grid is. The room is ROOM, times `s`.
/// `shift` is less than a dot to the right, or walking slowly would go in little jumps.
pub fn draw(px: &mut Pixmap, shift: f32, look: &Look, o: &Pose, specks: &[Speck], say: Option<(&str, f32)>, board: Option<(&str, bool)>, charge: u8, words: &Words, s: f32) {
    let b = &BODIES[look.body.min(BODIES.len() - 1)];
    let (c, bow) = (skin(look.skin), bow_of(look.skin));
    let d = deeper(c);
    let ground = Transform::from_translate(-o.room(), -ROOM.1).post_scale(s, s).post_translate(shift, 0.0);
    if o.hole > 0.02 && o.hang == 0 {
        let mut p = Pen { px, t: ground };
        p.fill(oval(0.0, 3.0, 104.0 * o.hole, 17.0 * o.hole), mix(DEEP, d, 0.45));
        p.fill(oval(0.0, 5.0, 94.0 * o.hole, 13.0 * o.hole), DEEP);
    }
    if o.sink < 0.98 {
        let mut own = if o.sink > 0.01 && o.hang == 0 { Pixmap::new(px.width(), px.height()) } else { None };
        one(own.as_mut().unwrap_or(px), look, o, b, c, bow, words, board, charge, ground, s);
        // What's below the edge of its hole can't be seen.
        if let Some(own) = own {
            let cut = ((6.0 - ROOM.1) * s) as u32;
            if let Some(r) = Rect::from_xywh(0.0, 0.0, px.width() as f32, cut.min(px.height()) as f32) {
                px.fill_rect(r, &Paint { shader: Pattern::new(own.as_ref(), SpreadMode::Pad, FilterQuality::Nearest, 1.0, Transform::identity()), ..Default::default() }, Transform::identity(), None);
            }
        }
    }
    // Beyond the edge there may be another screen, and there it isn't.
    if o.hang > 0 {
        let (w, h) = (px.width() as usize, px.height() as usize);
        let x = (((o.edge - o.room()) * s + shift).round().max(0.0) as usize).min(w);
        let y = (((o.edge - ROOM.1) * s).round().max(0.0) as usize).min(h);
        let dots = px.pixels_mut();
        match o.hang { 3 => dots[..y * w].fill(PremultipliedColorU8::TRANSPARENT), n => for row in dots.chunks_exact_mut(w) { if n == 1 { row[..x].fill(PremultipliedColorU8::TRANSPARENT) } else { row[x..].fill(PremultipliedColorU8::TRANSPARENT) } } }
    }
    if o.hearts > 0.02 && o.hang == 0 {
        let y = b.peak() + o.sink * 330.0 - 34.0;
        for i in 0..3 {
            let k = (o.hearts - 1.0 - i as f32).clamp(0.0, 1.0);
            let mut p = Pen { px, t: ground };
            let (x, a) = ((i as f32 - 1.0) * 44.0, o.hearts.min(1.0));
            p.heart(x, y, 0.94 * a, 0.0, WHITE);
            p.heart(x, y, 0.7 * a, 0.0, (234, 214, 232));
            if k > 0.05 { p.heart(x, y, 0.7 * k * a, 0.0, (240, 52, 120)) }
        }
    }
    for k in specks {
        let q = k.age / k.life;
        let a = (q * 8.0).min((1.0 - q) * 3.0).clamp(0.0, 1.0);
        let grow = k.size * (q * 7.0).min(1.0) * a.max(0.3);
        let mut p = Pen { px, t: ground.pre_translate(k.x, k.y).pre_concat(Transform::from_rotate(k.turn)).pre_scale(grow, grow) };
        match k.what {
            Bit::Heart => p.fade(path(HEART), (240, 52, 120), a),
            Bit::Note => { let c = [PINK, VIOLET, BLUE][(k.life * 100.0) as usize % 3]; p.note(0.0, 0.0, 1.0, c) }
            Bit::Zed => { p.line("M-9 -10L9 -10L-9 10L9 10", WHITE, 11.0); p.line("M-9 -10L9 -10L-9 10L9 10", VIOLET, 6.0) }
            Bit::Star => p.star(0.0, 0.0, 17.0, (255, 190, 30)),
            Bit::Bubble => { p.fade(oval(0.0, 0.0, 15.0, 15.0), (196, 232, 255), 0.75 * a); p.fade(oval(-5.0, -5.0, 4.5, 4.5), WHITE, a) }
            Bit::Bolt => p.fade(path("M4 -20L-12 4L-2 4L-5 20L12 -5L2 -5Z"), (255, 190, 30), a),
            Bit::Wind => p.fade(boxy(-26.0, -2.5, 52.0, 5.0, 2.5), WHITE, 0.9 * a),
            Bit::Paper => { p.fade(boxy(-13.0, -16.0, 26.0, 32.0, 3.0), WHITE, a); p.fade(boxy(-8.0, -9.0, 16.0, 3.5, 1.5), VIOLET, 0.5 * a); p.fade(boxy(-8.0, -2.0, 12.0, 3.5, 1.5), VIOLET, 0.5 * a) }
            Bit::Drop => p.fade(oval(0.0, 0.0, 2.6, 12.0), (90, 170, 245), a),
            Bit::Flake => p.fade(oval(0.0, 0.0, 6.5, 6.5), WHITE, a),
            Bit::Cup => { p.fade(boxy(-13.0, -14.0, 26.0, 28.0, 6.0), HOT, a); p.fade(oval(0.0, -13.0, 11.0, 3.0), (138, 75, 44), a) }
            Bit::Confetti(i) => p.fade(boxy(-8.0, -4.0, 16.0, 8.0, 3.0), [PINK, BLUE, SUN, (44, 196, 141), VIOLET][i as usize % 5], a),
        }
    }
    if let Some((t, a)) = say.filter(|v| v.1 > 0.02) { 
        let sy = b.shoulder();
        match o.hang {
            0 => bubble(px, words, t, a, (0.0, b.peak() - 54.0, 0.0, false), ground, s),
            // Beside its head, or below it when that hangs down.
            3 => bubble(px, words, t, a, (0.0, sy - o.hop + sy - b.peak() + 62.0, 0.0, true), ground, s),
            n => { let d = if n == 1 { 1.0 } else { -1.0 }; let x = o.edge + d * 160.0; bubble(px, words, t, a, (x, sy - (sy - b.peak()) * 0.8 - 66.0, d * 90.0 - x, false), ground, s) }
        }
    }
}
/// What it says: in the middle of this place, with the tip that far beside it, and the tip above or below.
fn bubble(px: &mut Pixmap, words: &Words, t: &str, a: f32, (x, y, tip, down): (f32, f32, f32, bool), ground: Transform, s: f32) {
    let size = 27.0;
    let lines = words.lines(t, size, ROOM.2 - 56.0, 3);
    let w = lines.iter().map(|l| words.wide(l, size)).fold(0.0, f32::max) + 44.0;
    let more = (lines.len().max(1) - 1) as f32 * 31.0;
    // More lines go away from its head.
    let y = if down { y + more } else { y };
    let grow = 0.6 + 0.4 * a;
    let tip = tip.clamp(-w / 2.0 + 30.0, (w / 2.0 - 30.0).max(-w / 2.0 + 30.0));
    let from = if down { -40.0 - more } else { 40.0 };
    let mut p = Pen { px, t: ground.pre_translate(x, y + from).pre_scale(grow, grow).pre_translate(0.0, -from) };
    for (dy, c, k) in [(5.0, INK, 0.18), (0.0, WHITE, 1.0)] {
        p.fade(boxy(-w / 2.0, -26.0 - more + dy, w, 52.0 + more, 26.0), c, k * a);
        let (from, to) = if down { (-20.0 - more, -40.0 - more) } else { (20.0 + dy, 40.0 + dy) };
        p.fade(path(&format!("M{} {from}L{tip} {to}L{} {from}Z", tip - 14.0, tip + 14.0)), c, if down && dy > 0.0 { 0.0 } else { k * a });
    }
    if a > 0.75 { for (i, l) in lines.iter().enumerate() { let f = size * s; let wide = words.wide(l, f); let mut at = Point::from_xy(x, y + 9.5 - more + i as f32 * 31.0); ground.map_point(&mut at); words.write(px, l, f, at.x - wide / 2.0, at.y, INK, (a - 0.75) * 4.0) } }
}

#[allow(clippy::too_many_arguments)]
fn one(px: &mut Pixmap, look: &Look, o: &Pose, b: &Body, c: Rgb, bow: Rgb, words: &Words, board: Option<(&str, bool)>, charge: u8, ground: Transform, s: f32) {
    let d = deeper(c);
    let (limb, foot) = match b.back { Back::Panda => (PATCH, PATCH), Back::Penguin | Back::Duck => (BEAK, BEAK), _ => (c, c) };
    let sy = b.shoulder();
    let up = (1.0 - o.hop / 160.0).clamp(0.3, 1.0);
    if o.hang == 0 && o.sink < 0.02 && o.hole < 0.3 && o.dangle < 0.5 { Pen { px, t: ground }.fade(oval(0.0, 5.0, 78.0 * up, 8.0 * up), (59, 37, 112), 0.2 * up * (1.0 - o.air)) }
    let slide = o.sink * 210.0;
    let all = match o.hang { 1 => ground.pre_translate(-slide, -o.hop), 2 => ground.pre_translate(slide, -o.hop), 3 => ground.pre_translate(0.0, -o.hop - slide), _ => ground.pre_translate(0.0, -o.hop + o.sink * 330.0 + o.dangle * (b.lift - 4.0)) }.pre_concat(Transform::from_rotate_at(o.turn, 0.0, sy));
    let hip = -(b.lift + 8.0) + o.sit * 14.0;
    let mut p = Pen { px, t: all };
    let seated = o.dangle > 0.5 && o.hang == 0;
    if !seated {
        leg(&mut p, -1.0, hip, o.lfx - o.sit * 16.0, o.lfy + o.dangle * 15.0, (limb, foot));
        leg(&mut p, 1.0, hip, o.rfx + o.sit * 16.0, o.rfy + o.dangle * 15.0, (limb, foot));
    }
    // From here on all of it leans, and breathes from the hips.
    p.t = all.pre_translate(0.0, -b.lift + o.sit * 18.0).pre_concat(Transform::from_rotate(o.lean)).pre_scale(o.wide * if seated { 1.02 } else { 1.0 }, o.tall * if seated { 0.97 } else { 1.0 }).pre_translate(0.0, b.lift);
    if look.wear & CAPE != 0 { let (t, k) = (sy - 26.0, if alike(c, HOT) { VIOLET } else { HOT }); for (d, k) in [(5.0, deeper(k)), (0.0, k)] { p.fill(path(&format!("M-66 {t}Q0 {} 66 {t}C92 {} 116 {} 112 {}Q82 {} 56 {}Q28 {} 0 {}Q-28 {} -56 {}Q-82 {} -112 {}C-116 {} -92 {} -66 {t}Z", t - 20.0, t + 30.0, -40.0, -12.0 + d, -26.0 + d, -12.0 + d, -26.0 + d, -12.0 + d, -26.0 + d, -12.0 + d, -26.0 + d, -12.0 + d, -40.0, t + 30.0)), k) } }
    let bare = o.cap < 0.5 && look.wear & HATS == 0;
    if let (false, Some(y), true) = (look.girl, b.hair, bare) { for l in ["M-10 6Q-12 -14 -24 -20", "M2 4Q2 -20 14 -28", "M14 8Q18 -8 32 -10"] { p.at(0.0, y, 0.0, 1.0).line(l, d, 8.0) } }
    {
        let mut m = Pen { t: p.t.pre_translate(-92.0, -(b.lift + 174.0)).pre_scale(0.92, 0.92), px: p.px };
        back(&mut m, b, c, o.wag, look.own.ears);
        m.at(1.5, 7.0, 0.0, 1.0).fill(path(b.d), d);
        m.fill(path(b.d), c);
        match b.back {
            Back::Papers => { m.fill(boxy(4.0, 34.0, 192.0, 26.0, 13.0), mix(c, WHITE, 0.24)) }
            Back::Bristles => m.fill(boxy(26.0, 20.0, 148.0, 20.0, 10.0), if alike(c, ORANGE) || alike(c, SUN) { HOT } else { (226, 98, 15) }),
            _ => {}
        }
        // An eye patch goes on top of what an animal has in its face, and everything else below.
        if !matches!(look.own.marks, 0 | 5) { marks(&mut m, b, look.own, c) }
        front(&mut m, b, look, c);
        if look.own.marks == 5 { marks(&mut m, b, look.own, c) }
        cheeks(&mut m, b, look.own.cheeks, o.shy);
        face(&mut m, b, look, o, c);
        if o.sweat > 0.1 { let [ey, _, er, ..] = b.eyes; for (x, y, r) in [(20.0, ey - er, -24.0), (176.0, ey - er + 12.0, 20.0), (184.0, ey + er + 14.0, 14.0)] { m.at(x, y, r, o.sweat).fill(path("M0 -15C-9 0 -10 4 -9 8C-7 16 7 16 9 8C10 4 9 0 0 -15Z"), (90, 200, 255)) } }
        if o.tears > 0.1 { let [ey, gap, er, ..] = b.eyes; for k in [-1.0, 1.0] { m.at(100.0 + k * (gap + 8.0), ey + er + 9.0, 0.0, o.tears).fill(path("M0 -15C-9 0 -10 4 -9 8C-7 16 7 16 9 8C10 4 9 0 0 -15Z"), (90, 200, 255)) } }
    }
    if seated { let mut q = Pen { px: p.px, t: all }; hanging_leg(&mut q, -1.0, b.lift, o.lfx, o.lfy, (limb, foot)); hanging_leg(&mut q, 1.0, b.lift, o.rfx, o.rfy, (limb, foot)) }
    let (brow, head) = (b.brow(), b.head());
    wear(&mut p, b, look, o, c, brow, head);
    if look.girl && bare { let (x, y, k, r) = b.bow; let mut q = p.at(x, y, r, k); q.at(1.0, 5.0, 0.0, 1.0).fill(path(BOW), deeper(bow)); q.fill(path(BOW), bow); q.dot(0.0, 0.0, 9.0, mix(bow, WHITE, 0.45)) }
    if o.phones > 0.05 {
        let k = o.phones;
        let (brow, head) = if b.back == Back::Frog { (b.y(74.0), b.y(-26.0)) } else { (brow, head) };
        let (tone, dark) = if look.girl { (VIOLET, (95, 52, 196)) } else { (HOT, (196, 40, 92)) };
        let top = head - 10.0 - (1.0 - k) * 60.0;
        p.line(&format!("M-80 {brow}C-86 {0} -46 {top} 0 {top}C46 {top} 86 {0} 80 {brow}", (brow + top) / 2.0 - 16.0), tone, 13.0);
        for h in [-1.0, 1.0] { p.fill(boxy(h * 84.0 - 15.0, brow - 27.0, 30.0, 54.0, 14.0), tone); p.fill(boxy(h * 76.0 - 7.0, brow - 23.0, 14.0, 46.0, 7.0), dark) }
    }
    if o.cap > 0.05 {
        let (cloth, y) = (if look.girl { VIOLET } else { (255, 132, 150) }, head + 24.0 - (1.0 - o.cap) * 70.0);
        p.fill(path(&format!("M-66 {y}C-62 {0} -20 {1} 22 {2}C64 {3} 92 {4} 104 {5}C82 {6} 70 {7} 64 {y}Z", y - 46.0, y - 70.0, y - 62.0, y - 54.0, y - 26.0, y + 14.0, y - 10.0, y - 12.0)), cloth);
        p.line(&format!("M-64 {y}Q0 {} 64 {y}", y - 20.0), WHITE, 17.0);
        p.dot(104.0, y + 18.0, 14.0, WHITE);
    }
    if o.cosy > 0.05 {
        let (t, l, w) = (sy - 8.0, -30.0, 100.0 + 4.0 * o.cosy);
        for (dy, c) in [(6.0, (150, 110, 232)), (0.0, (190, 160, 255))] { p.at(0.0, dy, 0.0, 1.0).fill(path(&format!("M-72 {t}C-{w} {0} -{w} {1} -98 {l}Q0 6 98 {l}C{w} {1} {w} {0} 72 {t}C48 {2} -48 {2} -72 {t}Z", t + 24.0, l - 30.0, t + 46.0)), c) }
        for (x, y) in [(-78.0, -48.0), (-54.0, -34.0), (78.0, -48.0), (54.0, -34.0), (-26.0, -28.0), (26.0, -28.0)] { p.heart(x, y, 0.34, 0.0, WHITE) }
    }
    if let (true, Some((t, dot))) = (o.sign > 0.05, board) {
        let size = 30.0;
        let lines = words.lines(t, size, 270.0 - if dot { 34.0 } else { 0.0 }, 2);
        let wide = lines.iter().map(|l| words.wide(l, size)).fold(0.0, f32::max);
        let (w, h) = ((wide + 42.0 + if dot { 34.0 } else { 0.0 }).max(150.0), 27.0 + 33.0 * lines.len().max(1) as f32);
        let mid = b.peak() - 4.0 - h / 2.0;
        let mut q = p.at(0.0, mid, 0.0, o.sign);
        for (dy, c, a) in [(5.0, INK, 0.2), (0.0, WHITE, 1.0)] { q.fade(boxy(-w / 2.0, -h / 2.0 + dy, w, h, 16.0), c, a) }
        if dot { q.dot(-w / 2.0 + 30.0, 0.0, 11.0, (242, 73, 61)) }
        if o.sign > 0.9 { for (i, l) in lines.iter().enumerate() {
            let mut at = Point::from_xy(if dot { 17.0 } else { 0.0 }, mid + 10.0 + (i as f32 - (lines.len() as f32 - 1.0) / 2.0) * 33.0);
            p.t.map_point(&mut at);
            words.write(p.px, l, size * s, at.x - words.wide(l, size * s) / 2.0, at.y, INK, 1.0)
        } }
    }
    let hold = (o.lx + o.rx) / 2.0;
    if o.water > 0.05 {
        let mut q = p.at(o.rx + 2.0, sy + o.ry - 22.0, 0.0, o.water * 1.05);
        q.line("M6 -22L18 -58L32 -62", PINK, 6.0);
        q.fade(path("M-24 -36L24 -36L18 26Q17 32 11 32L-11 32Q-17 32 -18 26Z"), (226, 244, 255), 0.96);
        q.fill(path("M-22 -16Q-11 -22 0 -16Q11 -10 22 -16L18 24Q17 30 11 30L-11 30Q-17 30 -18 24Z"), (70, 178, 247));
        q.line("M-12 -6L-9 16", WHITE, 5.0);
    }
    if o.popcorn > 0.05 {
        let mut q = p.at(o.lx + 33.0, sy + o.ly, 0.0, o.popcorn * 1.1);
        for (i, (x, y)) in [(-22.0, -26.0), (-8.0, -34.0), (8.0, -34.0), (22.0, -26.0), (0.0, -23.0), (-14.0, -20.0), (14.0, -20.0)].into_iter().enumerate() { q.dot(x, y, 12.0, if i % 2 == 1 { (255, 240, 184) } else { (255, 250, 240) }); q.dot(x - 3.0, y + 2.0, 4.0, (255, 214, 107)) }
        q.fill(path("M-34 -20L34 -20L26 32Q25 38 20 38L-20 38Q-25 38 -26 32Z"), WHITE);
        for x in [-25.0f32, -6.0, 13.0] { q.fill(path(&format!("M{x} -20L{} -20L{} 38L{} 38Z", x + 12.0, (x + 12.0) * 0.78, x * 0.78)), (255, 82, 115)) }
    }
    if o.cosy > 0.05 {
        let mut q = p.at(hold, sy + (o.ly + o.ry) / 2.0 - 4.0, 0.0, o.cosy);
        q.line("M20 -6Q38 -8 36 8Q33 20 18 17", HOT, 8.0);
        q.fill(path("M-24 -20L24 -20L24 14Q24 28 10 28L-10 28Q-24 28 -24 14Z"), HOT);
        q.fill(oval(0.0, -20.0, 24.0, 7.0), WHITE); q.fill(oval(0.0, -19.0, 19.0, 4.5), (138, 75, 44));
        q.heart(0.0, 5.0, 0.5, 0.0, WHITE);
    }
    if o.laptop > 0.05 {
        let mut q = p.at(0.0, sy + (o.ly + o.ry) / 2.0 + 4.0, 0.0, o.laptop);
        q.fill(boxy(-54.0, -26.0, 108.0, 68.0, 9.0), (112, 98, 160)); q.fill(boxy(-50.0, -22.0, 100.0, 58.0, 6.0), (236, 232, 252)); q.fill(boxy(-60.0, 36.0, 120.0, 9.0, 4.0), (176, 166, 214));
        q.heart(0.0, 10.0, 0.62, 0.0, PINK);
    }
    if o.cake > 0.05 {
        let mut q = p.at(hold, sy + (o.ly + o.ry) / 2.0 - 12.0, 0.0, o.cake);
        for x in [-18.0, 0.0, 18.0] { q.line(&format!("M{x} -30L{x} -44"), BLUE, 5.0); q.fill(oval(x, -53.0, 4.5, 7.5), (255, 178, 44)) }
        q.fill(boxy(-42.0, -28.0, 84.0, 46.0, 10.0), (255, 226, 178)); q.fill(path("M-42 -18Q-42 -30 -32 -30L32 -30Q42 -30 42 -18L42 -8Q34 2 28 -8Q20 4 14 -7Q6 6 0 -7Q-8 4 -14 -7Q-22 4 -28 -8Q-34 2 -42 -8Z"), PINK);
    }
    let hand = if b.back == Back::Panda { PATCH } else { c };
    // Looking in from the edge it holds on to that, with the one hand or with both.
    let (left, right) = match o.hang { 0 => (true, true), 2 | 3 => (o.free, false), _ => (false, o.free) };
    if left { arm(&mut p, -1.0, sy, [o.lx, o.ly, o.lbx, o.lby, o.lo], hand) }
    if right { arm(&mut p, 1.0, sy, [o.rx, o.ry, o.rbx, o.rby, o.ro], hand) }
    if o.hang > 0 {
        let mut q = Pen { px: p.px, t: ground };
        let out = (slide * 0.5).min(60.0);
        match o.hang {
            3 => for k in [-1.0f32, 1.0] { if k > 0.0 || !o.free { paw(&mut q, k * 104.0, o.edge - out, 0.0, 1.0, hand) } },
            h => { let d = if h == 1 { 1.0 } else { -1.0 }; for (i, y) in [sy + 24.0, sy + 74.0].into_iter().enumerate() { if i > 0 || !o.free { paw(&mut q, o.edge - d * out, y, d, 0.0, hand) } } }
        }
        return
    }
    if o.hold > 0.05 { holds(&mut p, b, o, sy, look.girl) }
    if o.tub > 0.05 {
        let mut q = Pen { px: p.px, t: ground }; let mut q = q.at(0.0, 10.0, 0.0, 0.7 + 0.3 * o.tub);
        for (x, s) in [(-84.0, 1.0f32), (84.0, -1.0)] { q.fill(path(&format!("M{} -14Q{} 0 {} 4L{} 4Z", x, x - 14.0 * s, x - 16.0 * s, x + 14.0 * s)), SUN) }
        q.fill(path("M-122 -78L122 -78Q118 -6 76 -2L-76 -2Q-118 -6 -122 -78Z"), (214, 204, 244)); q.fill(path("M-122 -78L122 -78Q119 -16 80 -9L-80 -9Q-119 -16 -122 -78Z"), WHITE);
        q.fill(boxy(-130.0, -90.0, 260.0, 18.0, 9.0), (255, 178, 206));
        for (i, x) in [-104.0f32, -74.0, -42.0, -8.0, 26.0, 60.0, 92.0].into_iter().enumerate() { let r = [21.0, 26.0, 20.0, 27.0, 21.0, 25.0, 20.0][i]; q.dot(x, -94.0, r, (238, 248, 255)); q.dot(x - r * 0.3, -94.0 - r * 0.3, r * 0.24, WHITE) }
    }
    // In the hand that's closer to the other one: whichever is lifted.
    let (hx, hy) = if o.asks > 0.5 { (o.lx, o.ly) } else { (o.rx, o.ry) };
    if o.flower > 0.05 {
        let mut q = p.at(hx, sy + hy - 8.0, 0.0, o.flower);
        q.line("M0 14Q3 -8 0 -30", (52, 178, 110), 6.0);
        for i in 0..5 { let a = i as f32 * 1.2566 - 1.57; q.dot(14.0 * a.cos(), -40.0 + 14.0 * a.sin(), 11.0, HOT) }
        q.dot(0.0, -40.0, 8.5, SUN);
    }
    if o.cookie > 0.05 { let mut q = p.at(hold, sy + (o.ly + o.ry) / 2.0 - 8.0, 0.0, o.cookie); q.dot(0.0, 0.0, 25.0, (214, 148, 82)); q.dot(0.0, -1.5, 22.0, (236, 178, 112)); for (x, y) in [(-9.0, -7.0), (7.0, -10.0), (10.0, 6.0), (-5.0, 8.0)] { q.dot(x, y, 4.2, (104, 60, 40)) } }
    if o.mike > 0.05 { let mut q = p.at(o.rx - 3.0, sy + o.ry - 6.0, -24.0, o.mike); q.line("M0 26L0 -8", INK, 11.0); q.dot(0.0, -18.0, 14.0, (170, 160, 200)); q.dot(-4.0, -22.0, 4.0, WHITE) }
    if o.battery > 0.05 {
        let mut q = Pen { px: p.px, t: ground }; let mut q = q.at(0.0, b.peak() - 52.0, 0.0, o.battery);
        for (dy, c, a) in [(5.0, INK, 0.18), (0.0, WHITE, 1.0)] { q.fade(boxy(-76.0, -27.0 + dy, 152.0, 54.0, 27.0), c, a) }
        q.fill(boxy(-56.0, -13.0, 50.0, 26.0, 7.0), INK); q.fill(boxy(-51.5, -8.5, 41.0, 17.0, 4.0), WHITE); q.fill(boxy(-4.0, -6.0, 5.0, 12.0, 2.0), INK);
        q.fill(boxy(-49.0, -6.0, 36.0 * (charge as f32 / 100.0).max(0.18), 12.0, 2.5), (242, 60, 80));
        if o.battery > 0.9 { words.write(px, &format!("{charge}%"), 28.0 * s, (-ROOM.0 + 10.0) * s, (b.peak() - 42.0 - ROOM.1) * s, INK, 1.0) }
    }
}
