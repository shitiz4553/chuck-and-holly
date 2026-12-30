//! What they do: a pose for every mood at every moment.
use crate::puppet::*;
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    /// Nothing's going on. `Late` is the same, after eleven.
    Idle, Late, Dance, Quiet, Call, Sip, Sleep, Weak, Film, Cosy,
    // Short ones, of one of them.
    Wave, Look, Hop, Yawn, Walk, Cheer, Love, Tickle, Giggle, Held, Land,
    // With the other one.
    Hug, Five, Boo, Scared, Whisper, Listen, Sorry, Eat, Fist, Run,
    // Because of you, or a window.
    Fly, Cling, Dizzy, Angry, Sulk, Laugh, Ears, Nod, Clap, Photo, Amazed, Lonely, Think,
    // To help you.
    Board, Focus, Breathe, Eyebreak, Cake, Sing,
    // Because of something small that you did.
    Catch, Toss, Rewind, Comfort, Shout, Knob, Zip, Spin, Blown, Peek, Sweep, Bag, Plug, TryOn, PowerUp, Worry, Search, Hot, Point,
    // What you give them, and what they can.
    Munch, Bath, Paint, Show, Flip, Stand, Juggle, Bow, Shiver, Rain, Proud, Mope,
    // In a game.
    Carry, Shoot, Block, Kick, Fish, Pull, Ready,
    // What only some animals do.
    Purr, Knock, Slide, Roar, Wag,
    /// On their sofa.
    Sit,
    // You hum, you sigh, a note above its head, a flower that's thirsty, and only its hands still hold on.
    Sway, Near, Lift, Water, Slip,
}
/// The music: which beat it's at, how loud it is, and whether there is any.
#[derive(Clone, Copy, Default)]
pub struct Beat { pub at: f32, pub loud: f32, pub on: bool, /// A slow song, an ordinary one or a fast one: -1, 0 or 1. Then how many dances they know besides the first four.
    pub kind: i8, pub more: u8 }

fn wave(t: f32, hz: f32) -> f32 { (t * hz * 2.0 * PI).sin() }

impl Pose {
    /// Both hands the same: across and from the shoulder down, the elbow, and how open.
    fn both(&mut self, x: f32, y: f32, bx: f32, by: f32, o: f32) { self.left(x, y, bx, by, o); self.right(x, y, bx, by, o) }
    fn left(&mut self, x: f32, y: f32, bx: f32, by: f32, o: f32) { (self.lx, self.ly, self.lbx, self.lby, self.lo) = (-x, y, -bx, by, o) }
    fn right(&mut self, x: f32, y: f32, bx: f32, by: f32, o: f32) { (self.rx, self.ry, self.rbx, self.rby, self.ro) = (x, y, bx, by, o) }
    /// The hand on the side of the other one. Less than 0 across is over its own middle.
    fn near(&mut self, way: f32, x: f32, y: f32, bx: f32, by: f32, o: f32) { self.asks = if way < 0.0 { 1.0 } else { 0.0 }; if way < 0.0 { self.left(x, y, bx, by, o) } else { self.right(x, y, bx, by, o) } }
    fn far(&mut self, way: f32, x: f32, y: f32, bx: f32, by: f32, o: f32) { if way < 0.0 { self.right(x, y, bx, by, o) } else { self.left(x, y, bx, by, o) } }
    /// The hand on the outside: Holly's left one and Chuck's right one.
    fn outer(&mut self, girl: bool, x: f32, y: f32, bx: f32, by: f32, o: f32) { if girl { self.left(x, y, bx, by, o) } else { self.right(x, y, bx, by, o) } }
}

/// `t` is since the mood began and `clock` just goes on, so that they breathe on. `way` is where it walks, or where the other one is: -1 or 1.
pub fn pose(m: Mood, t: f32, clock: f32, girl: bool, body: usize, beat: Beat, way: f32) -> Pose {
    let b = &BODIES[body.min(BODIES.len() - 1)];
    let sy = b.shoulder();
    let lips = b.lips() - sy;
    // Not lower than this above the ground: some of them are short.
    let low = |v: f32, over: f32| v.min(-sy - over);
    let s = if girl { 1.0 } else { -1.0 };
    let clock = clock + if girl { 0.0 } else { 1.3 };
    let mut p = Pose::default();
    let breath = wave(clock, 0.28);
    p.tall = 1.0 + 0.012 * breath;
    p.wide = 1.0 - 0.006 * breath;
    p.ly += breath * 1.5;
    p.ry += breath * 1.5;
    match m {
        Mood::Idle => {}
        Mood::Late => { p.cap = 1.0; p.eyes = Eyes::Sleepy; p.lips = Mouth::Small }
        Mood::Dance => {
            let (k, ph) = (0.55 + 0.45 * beat.loud, beat.at);
            let up = (PI * ph).sin().abs();
            let side = (PI * ph).sin();
            p.phones = 1.0;
            p.eyes = Eyes::Happy;
            p.hop = up * 15.0 * k;
            p.lean = side * 8.0 * k * s;
            p.tall = 0.97 + 0.05 * up;
            p.wide = 1.03 - 0.05 * up;
            p.lips = Mouth::Open;
            p.gape = 0.15 + 0.75 * beat.loud * (0.6 + 0.4 * wave(clock, 1.7));
            if beat.kind < 0 {
                // A slow song: from one foot to the other, and close to themselves.
                let slow = (PI * ph / 2.0).sin();
                (p.hop, p.lean, p.tall, p.wide) = (0.0, slow * 9.0 * s, 1.0, 1.0);
                (p.lips, p.gape, p.shy) = (Mouth::Own, 0.0, 0.6);
                p.eyes = if (ph / 8.0) as i32 % 2 == 0 { Eyes::Shut } else { Eyes::Happy };
                if (ph / 16.0) as i32 % 2 == 0 { p.both(44.0, lips + 40.0 + 4.0 * slow, 114.0, lips + 66.0, 0.0) } else { p.left(108.0, -58.0 - 18.0 * slow, 124.0, -8.0, 1.0); p.right(108.0, -58.0 + 18.0 * slow, 124.0, -8.0, 1.0) }
                (p.lfy, p.rfy) = (-7.0 * (-slow * s).max(0.0), -7.0 * (slow * s).max(0.0));
                p.wag = 10.0 * slow;
                return p
            }
            if beat.kind > 0 { p.hop = up * 30.0 * k; p.tall = 0.94 + 0.1 * up }
            match (ph / 16.0) as i32 % (4 + beat.more.min(3) as i32) {
                // These come with friendship: a robot, a twirl and a big wave.
                4 => { let k = if (ph as i32) % 2 == 0 { 1.0 } else { -1.0 }; p.lean = 6.0 * k; p.hop *= 0.3; p.left(104.0, if k > 0.0 { -62.0 } else { 52.0 }, 104.0, 0.0, 1.0); p.right(104.0, if k > 0.0 { 52.0 } else { -62.0 }, 104.0, 0.0, 1.0) }
                5 => { let q = ph % 4.0; if q < 1.0 { p.wide = (q * 2.0 * PI).cos().abs().max(0.14); p.hop = 26.0 * (PI * q).sin() } p.both(96.0, -80.0, 122.0, -18.0, 1.0) }
                6 => { let v = |o: f32| (PI * ph + o).sin(); p.left(120.0, -30.0 + 40.0 * v(0.0), 112.0, 10.0 + 26.0 * v(0.8), 1.0); p.right(120.0, -30.0 + 40.0 * v(3.0), 112.0, 10.0 + 26.0 * v(2.2), 1.0); p.lean = 10.0 * v(1.5) }
                0 => { p.left(110.0, -66.0 - 26.0 * side, 122.0, -10.0, 1.0); p.right(110.0, -66.0 + 26.0 * side, 122.0, -10.0, 1.0) }
                1 => { p.left(96.0, 10.0 + 26.0 * side, 128.0, 20.0, 0.0); p.right(96.0, 10.0 - 26.0 * side, 128.0, 20.0, 0.0) }
                2 => { let c = 14.0 + 52.0 * (PI * ph).cos().abs(); p.both(c, 22.0, 112.0, 40.0, 1.0) }
                _ => { p.outer(girl, 108.0, -78.0 + 14.0 * side, 124.0, -14.0, 1.0); p.outer(!girl, 84.0, 30.0, 122.0, 6.0, 0.0) }
            }
            let kick = (PI * ph / 2.0).sin();
            if kick > 0.5 { p.lfx = -8.0; p.lfy = -10.0 * k } else if kick < -0.5 { p.rfx = 8.0; p.rfy = -10.0 * k }
        }
        Mood::Quiet => {
            // Both hands over its mouth. With music on, it only nods.
            p.lips = Mouth::Small;
            p.left(16.0, lips + 5.0, 104.0, lips + 40.0, 0.9);
            p.right(16.0, lips - 1.0, 104.0, lips + 34.0, 0.9);
            p.look_y = -0.25;
            if beat.on { p.phones = 1.0; p.lean = (PI * beat.at).sin() * 2.5 * s }
        }
        Mood::Call => {
            let h = b.peak() - sy - 8.0;
            if girl { p.right(20.0, lips + 4.0, 104.0, lips + 40.0, 0.0); p.lips = Mouth::Small; if (t % 6.0) > 5.3 { p.eyes = Eyes::Happy } }
            else { p.sign = 1.0; p.both(62.0, h, 134.0, h * 0.35, 0.0) }
        }
        Mood::Sip => {
            p.eyes = if (t % 5.0) > 4.0 { Eyes::Happy } else { Eyes::Round };
            p.lips = Mouth::Open;
            p.gape = 0.35;
            if girl { p.water = 1.0; p.right(104.0, 2.0 + 4.0 * wave(t, 0.8), 122.0, 34.0, 0.0); p.left(108.0, -70.0 + 10.0 * wave(t, 1.6), 124.0, -14.0, 1.0) }
            else { let k = wave(t, 0.35); let h = b.peak() - sy; p.both(56.0, h * 0.86 - 6.0, 132.0, h * 0.4, 1.0); p.lean = 9.0 * k; p.tall = 1.04; p.eyes = Eyes::Happy; p.gape = 0.0; p.lips = Mouth::Own }
        }
        Mood::Sleep => {
            let slow = wave(clock, 0.16);
            p.sit = 1.0;
            p.eyes = Eyes::Shut;
            p.lips = if slow > 0.2 { Mouth::Oh } else { Mouth::Small };
            p.tall = 0.96 + 0.025 * slow;
            p.wide = 1.02 - 0.012 * slow;
            p.lean = 7.0 * s;
            p.both(62.0, 46.0 - slow * 2.0, 112.0, 36.0, 0.0);
        }
        Mood::Weak => {
            p.eyes = Eyes::Sad;
            p.lips = Mouth::Wobble;
            if girl { p.battery = 1.0; p.both(58.0, lips + 24.0, 116.0, lips + 60.0, 0.0) }
            else { p.sit = 1.0; p.tall = 0.93; p.lean = 5.0 * wave(clock, 0.2); p.both(92.0, low(62.0, 44.0), 112.0, 20.0, 1.0); p.lips = Mouth::Sad }
        }
        Mood::Film => {
            p.sit = 1.0;
            p.look_y = -0.9;
            if girl { p.eyes = Eyes::Wide; p.lips = Mouth::Oh; p.both(66.0, lips + 26.0, 118.0, lips + 56.0, 0.0) }
            else { let bite = (t % 3.0) < 0.8; p.popcorn = 1.0; p.left(33.0, low(60.0, 62.0), 108.0, 56.0, 0.0); if bite { p.right(18.0, lips + 8.0, 112.0, lips + 40.0, 0.0); p.lips = Mouth::Oh } else { p.right(33.0, low(60.0, 62.0), 108.0, 56.0, 0.0) } }
        }
        Mood::Cosy => {
            p.sit = 1.0;
            p.cosy = 1.0;
            p.lean = 3.0 * wave(clock, 0.12);
            let sip = (t % 9.0) > 7.0;
            let y = if sip { lips + 24.0 } else { low(52.0, 56.0) };
            p.lips = Mouth::Small;
            p.both(27.0, y, 96.0, y + 26.0, 0.0);
            p.eyes = if sip { Eyes::Shut } else { Eyes::Happy };
        }
        Mood::Wave => { p.outer(girl, 112.0 + 9.0 * wave(t, 1.9), -72.0, 126.0, -12.0, 1.0); p.lips = Mouth::Open; p.gape = 0.4; p.lean = -3.0 * s }
        Mood::Look => { let k = if (t % 3.0) < 1.5 { 1.0 } else { -1.0 }; p.look_x = k; p.lean = 4.0 * k; p.lips = Mouth::Small; p.outer(!girl, 60.0, lips - 34.0, 118.0, lips + 20.0, 0.0) }
        Mood::Hop => { let u = (PI * t * 1.7).sin().abs(); p.hop = 34.0 * u; p.tall = 0.94 + 0.1 * u; p.wide = 1.05 - 0.08 * u; p.both(108.0, -30.0 - 44.0 * u, 124.0, 0.0, 1.0); p.eyes = Eyes::Happy }
        Mood::Yawn => { let k = (PI * (t / 2.6).min(1.0)).sin(); p.lips = Mouth::Yawn; p.gape = k; p.eyes = Eyes::Shut; p.tall = 1.0 + 0.05 * k; p.lean = -4.0 * k * s; p.outer(!girl, 30.0, lips + 12.0, 110.0, lips + 42.0, 1.0); p.outer(girl, 104.0, -50.0 * k + 20.0, 124.0, -4.0, 0.0); p.cap = 0.0 }
        Mood::Walk => {
            let w = 2.0 * PI * t * 1.7;
            p.look_x = 0.9 * way;
            p.lean = 3.0 * way + 3.0 * w.sin();
            p.hop = 5.0 * w.sin().abs();
            (p.lfx, p.lfy) = (12.0 * w.cos() * way, -13.0 * w.sin().max(0.0));
            (p.rfx, p.rfy) = (-12.0 * w.cos() * way, -13.0 * (-w.sin()).max(0.0));
            p.ly += 12.0 * w.sin();
            p.ry -= 12.0 * w.sin();
        }
        Mood::Cheer => { let u = (PI * t * 1.9).sin().abs(); p.hop = 42.0 * u; p.both(106.0 + 6.0 * wave(t, 3.0), -86.0, 126.0, -20.0, 1.0); p.eyes = Eyes::Stars; p.lips = Mouth::Open; p.gape = 0.9; p.tall = 0.96 + 0.08 * u; p.lfx = -8.0 * u; p.rfx = 8.0 * u }
        Mood::Love => { p.eyes = if girl { Eyes::Hearts } else { Eyes::Happy }; p.shy = 1.0; p.lean = 5.0 * wave(t, 0.7); p.tall = 0.97; p.wide = 1.03; p.both(64.0, lips + 16.0, 118.0, lips + 52.0, 0.0) }
        Mood::Tickle => { p.eyes = Eyes::Squeezed; p.lips = Mouth::Open; p.gape = 1.0; p.shy = 0.6; p.lean = 9.0 * wave(t, 3.6); p.hop = 6.0 * wave(t, 5.0).abs(); p.both(34.0, 46.0 + 5.0 * wave(t, 6.0), 110.0, 44.0, 1.0) }
        Mood::Giggle => { p.eyes = Eyes::Happy; p.lips = Mouth::Open; p.gape = 0.6 + 0.3 * wave(t, 4.0); p.hop = 7.0 * wave(t, 2.6).abs(); p.outer(!girl, 40.0, lips + 14.0, 112.0, lips + 44.0, 0.0) }
        Mood::Held => {
            // Somebody has it by the horns.
            let k = wave(t, 1.6);
            p.eyes = Eyes::Wide;
            p.lips = Mouth::Oh;
            p.tall = 1.06;
            p.wide = 0.96;
            p.both(116.0 + 6.0 * k, -40.0 + 16.0 * k, 122.0, -8.0, 1.0);
            (p.lfx, p.lfy, p.rfx, p.rfy) = (7.0 * k, 10.0 + 6.0 * k, 7.0 * k, 10.0 - 6.0 * k);
        }
        Mood::Land => { let k = (1.0 - t * 3.0).max(0.0); p.tall = 1.0 - 0.24 * k; p.wide = 1.0 + 0.16 * k; p.eyes = if t < 0.5 { Eyes::Squeezed } else { Eyes::Happy }; p.both(108.0, 20.0, 124.0, 0.0, 1.0) }
        Mood::Hug => { let k = wave(t, 0.55); p.eyes = Eyes::Happy; p.shy = 1.0; p.lean = 8.0 * way + 1.5 * k; p.tall = 0.97 + 0.015 * k; p.wide = 0.98; p.near(way, 126.0, 6.0 + 3.0 * k, 118.0, 34.0, 0.4); p.far(way, -34.0, 26.0, 96.0, 58.0, 0.4) }
        Mood::Five => { p.eyes = if t > 0.45 { Eyes::Happy } else { Eyes::Round }; p.lips = Mouth::Open; p.gape = 0.5; p.look_x = 0.8 * way; if t > 0.45 { p.near(way, 122.0, -62.0, 124.0, -10.0, 1.0); p.lean = 5.0 * way; p.hop = 16.0 * (1.0 - (t - 0.45) * 2.5).clamp(0.0, 1.0) } else { p.near(way, 92.0, -84.0, 122.0, -14.0, 1.0); p.lean = -5.0 * way } }
        Mood::Boo => { p.eyes = Eyes::Wide; p.lips = Mouth::Open; p.gape = 1.0; p.lean = 7.0 * way; p.hop = 22.0 * (1.0 - t * 2.0).max(0.0); p.both(104.0 + 5.0 * wave(t, 4.0), -74.0, 126.0, -16.0, 1.0) }
        Mood::Scared => { p.eyes = Eyes::Wide; p.lips = Mouth::Oh; p.hop = 46.0 * (PI * (t * 1.9).min(1.0)).sin(); p.lean = -7.0 * way; p.tall = 1.05; p.both(74.0 + 3.0 * wave(t, 7.0), lips + 10.0, 122.0, lips + 40.0, 1.0) }
        Mood::Whisper => { p.look_x = way; p.lean = 10.0 * way; p.lips = if wave(t, 2.6) > 0.0 { Mouth::Oh } else { Mouth::Small }; p.near(way, 46.0, lips - 6.0, 112.0, lips + 26.0, 1.0) }
        Mood::Listen => { p.look_x = 0.5 * way; p.lean = 7.0 * way; p.lips = if t > 1.5 { Mouth::Oh } else { Mouth::Small }; if t > 1.5 { p.eyes = Eyes::Wide } p.near(way, 86.0, lips - 46.0, 126.0, lips + 6.0, 1.0) }
        Mood::Sorry => { p.eyes = Eyes::Sad; p.lips = Mouth::Small; p.shy = 0.7; p.look_x = way * 0.7; p.lean = 4.0 * way; p.flower = 1.0; p.near(way, 104.0, 0.0 + 3.0 * wave(t, 1.0), 122.0, 34.0, 0.0) }
        Mood::Eat => { p.eyes = Eyes::Happy; p.cookie = 1.0; let c = wave(t, 1.8); p.lips = if c > 0.0 { Mouth::Open } else { Mouth::Small }; p.gape = 0.3; p.both(22.0, lips + 26.0 - 4.0 * c.max(0.0), 100.0, lips + 56.0, 0.0) }
        Mood::Fist => { let u = (PI * t / 0.6).sin().abs(); p.look_x = 0.8 * way; p.lips = Mouth::Small; p.near(way, 92.0, 26.0 - 46.0 * u, 122.0, 30.0, 0.0); p.tall = 1.0 + 0.02 * u }
        Mood::Run => {
            let w = 2.0 * PI * t * 3.1;
            p.look_x = 0.9 * way;
            p.lean = 8.0 * way + 2.0 * w.sin();
            p.hop = 9.0 * w.sin().abs();
            p.lips = Mouth::Open;
            p.gape = 0.4;
            (p.lfx, p.lfy) = (20.0 * w.cos() * way, -18.0 * w.sin().max(0.0));
            (p.rfx, p.rfy) = (-20.0 * w.cos() * way, -18.0 * (-w.sin()).max(0.0));
            p.near(way, 106.0, -8.0 + 12.0 * w.sin(), 118.0, 20.0, 1.0);
            p.far(way, 104.0, 4.0 - 12.0 * w.sin(), 120.0, 20.0, 1.0);
        }
        Mood::Fly => { p.eyes = Eyes::Wide; p.lips = Mouth::Open; p.gape = 0.9; p.tall = 1.05; p.both(110.0 + 6.0 * wave(t, 4.0), -72.0 + 10.0 * wave(t, 5.0), 126.0, -14.0, 1.0); (p.lfx, p.rfx) = (-8.0 + 5.0 * wave(t, 4.0), 8.0 + 5.0 * wave(t, 4.0)) }
        Mood::Cling => { p.eyes = Eyes::Squeezed; p.lips = Mouth::Wobble; p.lean = 5.0 * wave(t, 3.0); p.both(88.0, low(78.0, 6.0), 116.0, 36.0, 0.0) }
        Mood::Dizzy => { p.eyes = Eyes::Dizzy; p.lips = Mouth::Wobble; p.lean = 9.0 * wave(t, 0.8); p.tall = 0.96; p.both(112.0, 24.0 + 10.0 * wave(t, 0.8), 124.0, 4.0, 1.0) }
        Mood::Angry => { let w = (2.0 * PI * t * 1.9).sin(); p.eyes = Eyes::Cross; p.lips = Mouth::Sad; p.shy = 1.0; p.lfy = -15.0 * w.max(0.0); p.rfy = -15.0 * (-w).max(0.0); p.lean = 2.0 * w; p.wide = 1.03; p.look_x = -0.5 * way; p.left(-16.0, 40.0, 104.0, 62.0, 0.0); p.right(-16.0, 34.0, 104.0, 58.0, 0.0) }
        Mood::Sulk => { p.eyes = Eyes::Cross; p.lips = Mouth::Sad; p.look_x = if (t % 7.0) < 5.0 { -0.8 * way } else { 0.6 * way }; p.look_y = 0.1 }
        Mood::Laugh => { p.eyes = Eyes::Happy; p.lips = Mouth::Open; p.gape = 0.8 + 0.2 * wave(t, 5.0); p.hop = 9.0 * wave(t, 2.5).abs(); p.lean = -5.0 * s + 4.0 * wave(t, 1.2); p.tears = 0.7; p.tall = 0.98 + 0.03 * wave(t, 5.0); p.both(36.0, 50.0, 110.0, 48.0, 1.0) }
        Mood::Ears => { let h = b.brow() - sy; p.eyes = Eyes::Squeezed; p.lips = Mouth::Wobble; p.tall = 0.95; p.both(84.0, h + 4.0, 138.0, h * 0.4, 1.0) }
        Mood::Nod => { let n = wave(t, 0.8).max(0.0); p.look_y = 0.5 * n - 0.2; p.tall = 1.0 - 0.035 * n; p.lean = 3.0 * s; p.lips = Mouth::Small; p.outer(!girl, 40.0, lips + 26.0, 112.0, lips + 56.0, 0.0) }
        Mood::Clap => { let c = (PI * t * 3.4).sin().abs(); p.eyes = Eyes::Happy; p.lips = Mouth::Open; p.gape = 0.5; p.hop = 22.0 * (PI * t * 1.7).sin().abs(); p.both(9.0 + 36.0 * c, 8.0, 112.0, 34.0, 1.0) }
        Mood::Photo => { p.eyes = Eyes::Happy; p.lips = Mouth::Open; p.gape = 0.35; p.shy = 1.0; p.lean = -7.0 * s; p.outer(girl, 98.0, -72.0, 126.0, -12.0, 1.0); p.outer(!girl, 74.0, 46.0, 118.0, 24.0, 0.0) }
        Mood::Amazed => { p.eyes = Eyes::Stars; p.lips = Mouth::Open; p.gape = 0.8; p.tall = 1.03; p.both(74.0, lips + 6.0, 122.0, lips + 40.0, 1.0) }
        Mood::Lonely => { p.eyes = Eyes::Sad; p.lips = Mouth::Wobble; p.lean = 3.0 * wave(t, 0.4); p.outer(girl, 110.0 + 6.0 * wave(t, 1.2), -56.0, 126.0, -8.0, 1.0) }
        Mood::Think => { p.look_y = -0.9; p.look_x = 0.6 * wave(t, 0.5); p.lips = Mouth::Small; p.lean = 4.0 * wave(t, 0.5); p.outer(!girl, 32.0, lips + 22.0, 108.0, lips + 54.0, 0.0) }
        Mood::Board => { let h = b.peak() - sy - 8.0; p.sign = 1.0; p.both(62.0, h, 134.0, h * 0.35, 0.0) }
        Mood::Focus => { let k = wave(t, 3.3); p.sit = 1.0; p.laptop = 1.0; p.look_y = 0.75; p.lips = Mouth::Small; let y = low(56.0, 46.0); p.left(40.0, y - 3.0 * k.max(0.0), 108.0, y + 6.0, 0.0); p.right(40.0, y - 3.0 * (-k).max(0.0), 108.0, y + 6.0, 0.0) }
        Mood::Breathe => { let k = breath_at(t); p.eyes = Eyes::Shut; p.tall = 0.96 + 0.10 * k; p.wide = 0.97 + 0.07 * k; p.lips = if t % 10.0 < 4.0 { Mouth::Small } else { Mouth::Oh }; p.both(40.0 + 24.0 * k, 44.0 - 14.0 * k, 112.0, 46.0, 1.0) }
        Mood::Eyebreak => { let h = b.brow() - sy; p.eyes = Eyes::Shut; p.lips = Mouth::Small; p.lean = 3.0 * wave(t, 0.3); p.both(30.0, h + 6.0, 112.0, h + 44.0, 1.0) }
        Mood::Cake => { p.eyes = Eyes::Happy; p.lips = Mouth::Open; p.gape = 0.5; p.cake = 1.0; p.hop = 8.0 * wave(t, 1.0).abs(); let y = low(48.0, 52.0); p.both(42.0, y, 108.0, y + 14.0, 0.0) }
        Mood::Sing => { let up = (PI * beat.at).sin(); p.phones = 1.0; p.mike = 1.0; p.eyes = if (t % 5.0) < 3.4 { Eyes::Happy } else { Eyes::Shut }; p.lips = Mouth::Open; p.gape = (0.2 + 0.9 * beat.loud).min(1.0); p.lean = 7.0 * up * s; p.hop = 7.0 * up.abs(); p.right(36.0, lips + 30.0, 112.0, lips + 58.0, 0.0); p.left(110.0, -52.0 + 20.0 * up, 126.0, -8.0, 1.0) }
        Mood::Catch => { p.look_y = if t < 0.4 { -0.9 } else { 0.5 }; if t < 0.4 { p.hop = 40.0 * (PI * t / 0.4).sin(); p.both(26.0, b.peak() - sy - 10.0, 128.0, -40.0, 1.0); p.lips = Mouth::Oh } else { p.eyes = Eyes::Happy; p.prop = Prop::Paper; p.hold = 1.0; p.level = wave(t, 1.2); p.both(27.0, lips + 44.0, 104.0, lips + 66.0, 0.0) } }
        Mood::Toss => { let k = ((t - 0.35) * 4.0).clamp(0.0, 1.0); p.look_x = 0.8 * way; if t < 0.5 { p.prop = Prop::Paper; p.hold = 1.0 } p.lean = way * (-7.0 + 15.0 * k); if way > 0.0 { p.left(-8.0 - 60.0 * k, 24.0 - 70.0 * k, 90.0, 40.0, k); p.right(34.0 + 84.0 * k, 24.0 - 80.0 * k, 118.0, 20.0, k) } else { p.right(-8.0 - 60.0 * k, 24.0 - 70.0 * k, 90.0, 40.0, k); p.left(34.0 + 84.0 * k, 24.0 - 80.0 * k, 118.0, 20.0, k) } p.lips = Mouth::Open; p.gape = 0.3 + 0.4 * k; p.hop = 16.0 * (PI * k).sin() }
        Mood::Rewind => { let w = 2.0 * PI * t * 2.0; p.look_x = 0.9 * way; p.lean = -7.0 * way; p.lips = Mouth::Oh; (p.lfx, p.lfy) = (-15.0 * w.cos() * way, -9.0 * w.sin().max(0.0)); (p.rfx, p.rfy) = (15.0 * w.cos() * way, -9.0 * (-w.sin()).max(0.0)); p.both(104.0, -14.0 + 8.0 * w.sin(), 122.0, 16.0, 1.0) }
        Mood::Comfort => { p.eyes = Eyes::Happy; p.lean = 5.0 * wave(t, 0.5); p.shy = 0.6; p.lips = Mouth::Small; p.outer(!girl, 30.0, lips + 40.0, 108.0, lips + 66.0, 0.0); p.outer(girl, 112.0, -18.0 + 9.0 * wave(t, 1.1), 122.0, 24.0, 1.0) }
        Mood::Shout => { p.prop = Prop::Horn; p.hold = 1.0; p.eyes = Eyes::Squeezed; p.lips = Mouth::Open; p.gape = 0.9; p.lean = -5.0 * s + 1.6 * wave(t, 7.0); p.hop = 5.0 * wave(t, 3.0).abs(); p.outer(!girl, 40.0, lips + 14.0, 112.0, lips + 44.0, 0.0); p.outer(girl, 104.0, -64.0, 124.0, -10.0, 1.0) }
        Mood::Knob => { p.prop = Prop::Knob; p.hold = 1.0; p.look_y = 0.6; p.lips = Mouth::Small; let k = 5.0 * wave(t, 2.2); p.left(42.0, 34.0 + k, 114.0, 50.0, 0.4); p.right(42.0, 34.0 - k, 114.0, 50.0, 0.4) }
        Mood::Zip => { let k = (t * 2.0).min(1.0); if t < 0.6 { p.lips = Mouth::Small; p.outer(!girl, 34.0 - 62.0 * k, lips + 2.0, 104.0, lips + 40.0, 0.0) } else { p.lips = Mouth::Zip; p.eyes = if (t % 1.8) < 1.2 { Eyes::Wide } else { Eyes::Round }; p.look_x = 0.6 * way; p.both(100.0, 34.0, 114.0, 6.0, 0.0) } }
        Mood::Spin => { let q = (t / 0.62).min(2.0); let a = q * 2.0 * PI; p.wide = if q < 2.0 { a.cos().abs().max(0.12) } else { 1.0 }; p.hop = if q < 2.0 { 20.0 * (PI * q).sin().abs() } else { 0.0 }; p.eyes = Eyes::Happy; p.lips = Mouth::Open; p.gape = 0.6; p.both(if q < 2.0 { 70.0 } else { 112.0 }, -84.0, 122.0, -20.0, 1.0); if beat.on { p.phones = 1.0 } if q >= 2.0 { p.lean = -5.0 * s } }
        Mood::Blown => { p.eyes = Eyes::Squeezed; p.lips = Mouth::Wobble; p.lean = 17.0 + 3.0 * wave(t, 6.0); p.left(-30.0, -30.0 + 6.0 * wave(t, 7.0), 30.0, -10.0, 1.0); p.right(116.0, -40.0 + 9.0 * wave(t, 8.0), 118.0, -8.0, 1.0); p.lfx = 8.0; p.rfx = 14.0; p.wag = 24.0 + 5.0 * wave(t, 8.0) }
        Mood::Peek => { p.look_x = way; p.look_y = -0.4; p.tall = 1.06; p.lean = 9.0 * way; p.lips = Mouth::Oh; p.hop = 3.0; p.near(way, 58.0, b.brow() - sy - 18.0, 124.0, -10.0, 1.0) }
        Mood::Sweep => { let k = wave(t, 1.3); p.prop = Prop::Broom; p.hold = 1.0; p.level = k; p.look_y = 0.7; p.lips = Mouth::Small; p.lean = 4.0 * k; p.left(-14.0 + 16.0 * k, 8.0, 80.0, 40.0, 0.0); p.right(14.0 + 16.0 * k, 36.0, 110.0, 50.0, 0.0) }
        Mood::Bag => { let w = 2.0 * PI * t * 1.7; p.prop = Prop::Bag; p.hold = 1.0; p.level = w.sin(); p.look_x = 0.9 * way; p.lean = -4.0 * s + 2.0 * w.sin(); p.lips = Mouth::Small; p.hop = 4.0 * w.sin().abs(); (p.lfx, p.lfy) = (12.0 * w.cos() * way, -12.0 * w.sin().max(0.0)); (p.rfx, p.rfy) = (-12.0 * w.cos() * way, -12.0 * (-w.sin()).max(0.0)); p.right(98.0, 8.0, 114.0, -4.0, 0.0) }
        Mood::Plug => { p.prop = Prop::Stick; p.hold = 1.0; p.look_y = 0.5; p.eyes = if t > 1.4 { Eyes::Stars } else { Eyes::Wide }; p.lips = if t > 1.4 { Mouth::Open } else { Mouth::Oh }; p.gape = 0.5; p.lean = 4.0 * wave(t, 0.8); p.both(24.0, lips + 46.0, 104.0, lips + 68.0, 0.0) }
        Mood::TryOn => { p.phones = 1.0; p.eyes = if t > 0.8 { Eyes::Happy } else { Eyes::Wide }; p.lips = Mouth::Open; p.gape = 0.4; let h = b.brow() - sy; p.lean = 7.0 * wave(t, 1.0); p.both(96.0, h + 4.0, 138.0, h * 0.4, 0.4) }
        Mood::PowerUp => { let k = wave(t, 5.0); p.eyes = Eyes::Stars; p.lips = Mouth::Open; p.gape = 0.9; p.tall = 1.05 + 0.03 * k; p.wide = 1.04; p.both(118.0, -46.0 + 3.0 * k, 134.0, 20.0, 0.0); p.hop = 9.0 * k.abs() }
        Mood::Worry => { p.battery = if girl { 1.0 } else { 0.0 }; p.eyes = Eyes::Sad; p.lips = Mouth::Wobble; p.lean = 3.0 * wave(t, 0.8); p.both(30.0, lips + 26.0, 110.0, lips + 56.0, 0.3) }
        Mood::Search => { let k = wave(t, 0.35); p.prop = Prop::Torch; p.hold = 1.0; p.look_x = if girl { -0.8 } else { 0.8 }; p.look_y = 0.5 * k; p.lips = Mouth::Oh; p.lean = -6.0 * s * k.abs(); if girl { p.left(96.0, 6.0 + 26.0 * k, 118.0, 30.0, 0.0) } else { p.right(96.0, 6.0 + 26.0 * k, 118.0, 30.0, 0.0) } }
        Mood::Hot => { let k = wave(t, 2.6); p.sweat = 1.0; p.eyes = if (t % 4.0) < 2.6 { Eyes::Sleepy } else { Eyes::Shut }; p.lips = Mouth::Oh; p.shy = 1.0; p.prop = Prop::Fan; p.hold = 1.0; p.level = k; p.right(92.0 + 6.0 * k, -2.0, 122.0, 34.0, 0.0); p.left(98.0, 48.0, 112.0, 14.0, 1.0); p.tall = 0.96 }
        Mood::Point => { p.look_x = way; p.look_y = -0.6; p.lips = Mouth::Oh; p.lean = 5.0 * way; p.hop = 7.0 * wave(t, 1.6).abs(); p.near(way, 126.0, -64.0 + 5.0 * wave(t, 2.4), 122.0, -10.0, 0.0) }
        Mood::Munch => { let c = wave(t, 2.0); p.prop = Prop::Food; p.hold = 1.0; p.level = (t / 3.4).min(1.0); p.eyes = Eyes::Happy; p.lips = if c > 0.0 { Mouth::Open } else { Mouth::Small }; p.gape = 0.35; p.shy = 0.6; p.both(20.0, lips + 30.0 - 5.0 * c.max(0.0), 100.0, lips + 58.0, 0.0) }
        Mood::Bath => { let k = wave(t, 1.5); p.tub = 1.0; p.eyes = if (t % 5.0) < 3.4 { Eyes::Happy } else { Eyes::Shut }; p.lips = Mouth::Own; p.shy = 0.7; p.lean = 3.0 * k; if (t % 8.0) < 4.0 { p.left(70.0, lips - 40.0 + 10.0 * k, 126.0, lips, 1.0); p.right(70.0, lips - 40.0 - 10.0 * k, 126.0, lips, 1.0) } else { p.left(104.0, -40.0 + 20.0 * k, 122.0, 0.0, 1.0); p.right(24.0, lips + 30.0 + 8.0 * k, 104.0, lips + 40.0, 1.0) } }
        Mood::Paint => { let k = wave(t, 1.9); p.prop = Prop::Easel; p.hold = 1.0; p.level = (t / 6.0).min(1.0); p.look_x = 0.9 * s; p.look_y = 0.1; p.lips = if (t % 3.0) < 1.5 { Mouth::Small } else { Mouth::Own }; if girl { p.right(94.0 + 9.0 * k, -8.0 - 12.0 * wave(t, 1.1), 116.0, 34.0, 0.0) } else { p.left(94.0 + 9.0 * k, -8.0 - 12.0 * wave(t, 1.1), 116.0, 34.0, 0.0) } }
        Mood::Show => { p.prop = Prop::Gift; p.hold = 1.0; p.eyes = Eyes::Happy; p.lips = Mouth::Open; p.gape = 0.4; p.shy = 1.0; p.lean = 3.0 * wave(t, 0.8); p.both(32.0, low(50.0, 50.0), 108.0, 46.0, 0.0) }
        Mood::Flip => { let q = (t / 0.75).min(1.0); let e = q * q * (3.0 - 2.0 * q); p.turn = 360.0 * e * way; p.hop = 120.0 * (PI * q).sin(); p.eyes = if q < 1.0 { Eyes::Squeezed } else { Eyes::Stars }; p.lips = Mouth::Open; p.gape = 0.7; p.both(if q < 1.0 { 60.0 } else { 108.0 }, if q < 1.0 { 40.0 } else { -84.0 }, 120.0, 0.0, 1.0) }
        Mood::Stand => { let k = wave(t, 1.1); p.turn = 180.0 + 4.0 * k; p.hop = 26.0; p.eyes = Eyes::Happy; p.lips = Mouth::Open; p.gape = 0.4; p.both(66.0, sy + 16.0, 108.0, sy * 0.45, 1.0); (p.lfx, p.rfx) = (-14.0 + 8.0 * k, 14.0 + 8.0 * k) }
        Mood::Juggle => { p.prop = Prop::Juggle; p.hold = 1.0; p.level = t * 0.9 % 1.0; p.look_y = -0.9; p.lips = Mouth::Oh; let k = wave(t, 2.7); let h = b.peak() - sy; p.left(72.0, h * 0.5 + 14.0 * k, 128.0, -8.0, 1.0); p.right(72.0, h * 0.5 - 14.0 * k, 128.0, -8.0, 1.0) }
        Mood::Bow => { let k = (PI * (t / 1.7).min(1.0)).sin(); p.eyes = Eyes::Happy; p.lean = 26.0 * k * way; p.tall = 1.0 - 0.08 * k; p.look_y = 0.5; p.near(way, 20.0, 34.0, 100.0, 50.0, 0.0); p.far(way, 118.0, -10.0 - 40.0 * k, 122.0, 10.0, 1.0) }
        Mood::Shiver => { p.eyes = Eyes::Squeezed; p.lips = Mouth::Wobble; p.lean = 1.6 * wave(t, 9.0); p.left(-20.0, 26.0, 100.0, 54.0, 0.0); p.right(-20.0, 20.0, 100.0, 50.0, 0.0) }
        Mood::Rain => { p.prop = Prop::Umbrella; p.hold = 1.0; p.level = wave(t, 0.5); p.look_y = -0.5; p.lips = Mouth::Own; p.right(52.0, 6.0, 108.0, 40.0, 0.0) }
        Mood::Proud => { p.eyes = Eyes::Happy; p.tall = 1.04; p.both(76.0, 34.0, 128.0, 22.0, 0.0); p.lean = -3.0 * s }
        Mood::Mope => { p.eyes = Eyes::Sad; p.lips = Mouth::Small; p.tall = 0.95; p.look_y = 0.7; p.lean = 3.0 * wave(t, 0.25); p.both(100.0, 52.0, 108.0, 20.0, 0.0) }
        Mood::Carry => { p.prop = Prop::Ball; p.hold = 1.0; p.level = 0.0; p.look_y = -0.2; p.both(33.0, low(46.0, 60.0), 108.0, 50.0, 0.3) }
        Mood::Shoot => { let h = b.peak() - sy; p.look_x = 0.7 * way; p.look_y = -0.8; if t < 0.45 { p.prop = Prop::Ball; p.hold = 1.0; let k = (t / 0.45).min(1.0); p.tall = 1.0 - 0.1 * (PI * k).sin(); p.both(30.0, 40.0 + (h - 40.0) * k, 124.0, 10.0 - 20.0 * k, 0.6) } else { let k = ((t - 0.45) * 3.0).min(1.0); p.hop = 34.0 * (PI * k).sin(); p.both(44.0, h - 6.0, 128.0, -30.0, 1.0); p.lips = Mouth::Oh } }
        Mood::Block => { let h = b.peak() - sy; p.eyes = Eyes::Wide; p.lips = Mouth::Open; p.gape = 0.8; p.both(56.0 + 6.0 * wave(t, 5.0), h - 26.0, 132.0, h * 0.4, 1.0); p.tall = 1.05; (p.lfx, p.rfx) = (-12.0, 12.0) }
        Mood::Ready => { let k = wave(t, 1.7); p.tall = 0.93; p.wide = 1.04; p.lean = 5.0 * k; p.look_y = -0.3; p.lips = Mouth::Small; p.both(112.0, 6.0 + 8.0 * k, 124.0, 34.0, 1.0); (p.lfx, p.rfx) = (-10.0, 10.0) }
        Mood::Kick => { let k = ((t - 0.2) * 5.0).clamp(0.0, 1.0); p.lean = -9.0 * way * k; p.lips = Mouth::Oh; let d = way * (-16.0 + 58.0 * k); if way > 0.0 { p.rfx = d; p.rfy = -26.0 * k } else { p.lfx = d; p.lfy = -26.0 * k } p.both(110.0, -10.0, 124.0, 14.0, 1.0) }
        Mood::Fish => { p.prop = Prop::Rod; p.hold = 1.0; p.level = 0.4 * wave(t, 0.3); p.sit = 1.0; p.look_x = 0.7; p.look_y = 0.7; p.lips = Mouth::Small; p.right(88.0, 6.0, 116.0, 34.0, 0.0); p.left(-26.0, 30.0, 96.0, 56.0, 0.0) }
        Mood::Pull => { let k = wave(t, 1.6); p.prop = Prop::Rope; p.hold = 1.0; p.level = way; p.eyes = Eyes::Squeezed; p.lips = Mouth::Wobble; p.sweat = 0.8; p.lean = -15.0 * way + 3.0 * k; p.near(way, 88.0, 14.0, 112.0, 26.0, 0.0); p.far(way, -52.0, 22.0, 60.0, 50.0, 0.0); (p.lfx, p.rfx) = (6.0 * way, 14.0 * way) }
        Mood::Purr => { p.eyes = Eyes::Shut; p.shy = 1.0; p.sit = 1.0; p.lean = 5.0 * wave(t, 0.5) + 0.7 * wave(t, 12.0); p.near(way, 60.0, lips - 14.0 + 12.0 * wave(t, 0.9), 116.0, lips + 30.0, 0.0); p.wag = 10.0 * wave(t, 0.6) }
        Mood::Knock => { let k = ((t - 1.0) * 5.0).clamp(0.0, 1.0); p.look_x = if t < 1.0 { 1.0 } else { -0.7 * s }; p.eyes = if t > 1.5 { Eyes::Wide } else { Eyes::Round }; p.lips = Mouth::Small; p.right(92.0 + 34.0 * k, 10.0, 118.0, 30.0, 0.0); if t < 1.1 { p.prop = Prop::Cup; p.hold = 1.0; p.level = 0.4 * wave(t, 2.0) } }
        Mood::Slide => { p.turn = 74.0 * way; p.eyes = Eyes::Happy; p.lips = Mouth::Open; p.gape = 0.6; p.hop = -14.0; p.both(118.0, -8.0, 122.0, 6.0, 1.0) }
        Mood::Roar => { p.eyes = if t > 1.3 { Eyes::Happy } else { Eyes::Cross }; p.lips = Mouth::Open; p.gape = if t > 1.3 { 0.3 } else { 1.0 }; p.lean = 1.5 * wave(t, 8.0); p.tall = 1.05; p.both(108.0, -50.0 + 4.0 * wave(t, 6.0), 126.0, -4.0, 1.0) }
        Mood::Sit => { p.look_x = 0.5 * wave(t, 0.09); p.lean = 2.0 * wave(t, 0.2); p.both(70.0, low(58.0, 52.0), 108.0, 40.0, 0.0) }
        Mood::Sway => { let k = wave(clock, 0.36); p.lean = 11.0 * k; p.eyes = if (t % 7.0) < 4.6 { Eyes::Happy } else { Eyes::Shut }; p.lips = if (t % 3.2) < 1.7 { Mouth::Oh } else { Mouth::Own }; p.shy = 0.6; p.left(96.0 - 14.0 * k, -78.0, 126.0, -14.0, 1.0); p.right(96.0 + 14.0 * k, -78.0, 126.0, -14.0, 1.0); (p.lfy, p.rfy) = (-7.0 * k.max(0.0), -7.0 * (-k).max(0.0)); p.wag = 12.0 * k }
        // First with its arms wide open, and then it holds you.
        Mood::Near => { let k = (t / 0.5).min(1.0); let h = ((t - 1.0) * 2.6).clamp(0.0, 1.0); p.tall += 0.15 * k; p.wide += 0.15 * k; p.eyes = Eyes::Happy; p.shy = 1.0; p.lips = Mouth::Own; p.lean = 4.0 * h * wave(t, 0.5); p.left(122.0 - 104.0 * h, -30.0 + 70.0 * h, 124.0 - 20.0 * h, 8.0 + 52.0 * h, 1.0 - h); p.right(122.0 - 104.0 * h, -30.0 + 62.0 * h, 124.0 - 20.0 * h, 8.0 + 46.0 * h, 1.0 - h) }
        Mood::Lift => { let h = b.peak() - sy - 8.0; p.look_y = -0.6 + 0.5 * wave(t, 0.16); p.lips = Mouth::Own; p.lean = 1.6 * wave(t, 0.3); p.both(60.0, h, 134.0, h * 0.35, 0.3) }
        Mood::Water => { let k = (t * 2.0).min(1.0); p.prop = Prop::Can; p.hold = 1.0; p.level = way * (0.2 + 0.8 * k); p.look_x = 0.8 * way; p.look_y = 0.7; p.lips = Mouth::Small; p.lean = 6.0 * way * k; p.near(way, 100.0, -8.0 + 3.0 * wave(t, 1.4), 118.0, 26.0, 0.0) }
        Mood::Slip => { let k = wave(t, 1.9); p.eyes = Eyes::Wide; p.lips = if (t % 1.6) < 0.9 { Mouth::Oh } else { Mouth::Wobble }; p.tall = 1.07; p.wide = 0.95; p.lean = 5.0 * k; let h = b.peak() - sy - 8.0; p.both(62.0, h, 124.0, h * 0.4, 0.0); p.air = 1.0; (p.lfx, p.lfy, p.rfx, p.rfy) = (9.0 * k, 12.0 + 8.0 * k, 9.0 * k, 12.0 - 8.0 * k) }
        Mood::Wag => { p.eyes = Eyes::Happy; p.lips = Mouth::Open; p.gape = 0.5; p.hop = 8.0 * wave(t, 2.2).abs(); p.wag = 34.0 * wave(t, 4.0); p.both(52.0, 22.0, 114.0, 44.0, 0.0) }
    }
    // A tail tells how it is.
    if p.wag == 0.0 { p.wag = match m { Mood::Dance | Mood::Sing | Mood::Love | Mood::Cheer | Mood::Hop | Mood::Giggle | Mood::Laugh | Mood::Munch | Mood::Carry | Mood::Tickle => 20.0 * wave(t, 2.6), Mood::Run | Mood::Walk => 9.0 * wave(t, 1.7), Mood::Sleep | Mood::Quiet | Mood::Focus | Mood::Weak | Mood::Mope => 0.0, _ => 7.0 * wave(clock, 0.22) } }
    p
}

/// Sitting on an edge: its legs hang over it and swing, and hands with nothing to do hold on to it. `k` is where they swing to, from -1 to 1.
pub fn seat(o: &mut Pose, m: Mood, body: usize, k: f32) {
    let b = &BODIES[body.min(BODIES.len() - 1)];
    (o.dangle, o.sit, o.hop) = (1.0, 0.0, o.hop.clamp(0.0, 4.0));
    (o.lfx, o.rfx) = (7.0 * k, 7.0 * k);
    (o.lfy, o.rfy) = (-5.0 * k.max(0.0), -5.0 * (-k).max(0.0));
    if matches!(m, Mood::Idle | Mood::Late | Mood::Nod | Mood::Sit | Mood::Cling | Mood::Sulk) { let y = -b.shoulder() - 34.0; o.both(90.0, y, 116.0, y * 0.45, 0.2) }
}
/// Looking in from the edge of your screen: 1 is the left one, 2 the right one, and from above it hangs upside down. Gives back where that edge is for it.
pub fn hang(o: &mut Pose, m: Mood, side: u8, body: usize) -> f32 {
    let b = &BODIES[body.min(BODIES.len() - 1)];
    let deg = 42.0;
    (o.sit, o.dangle, o.hole, o.sign, o.water, o.popcorn, o.battery, o.cosy, o.flower, o.cookie, o.cake, o.mike, o.laptop, o.hold, o.tub) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    o.prop = Prop::Nothing;
    o.hang = side;
    o.free = matches!(m, Mood::Wave | Mood::Cheer | Mood::Dance | Mood::Sing | Mood::Sway | Mood::Point | Mood::Toss | Mood::Catch | Mood::Clap | Mood::Lonely | Mood::Shout | Mood::Hop);
    let sway = o.lean.clamp(-12.0, 12.0) * 0.5;
    o.lean = 0.0;
    if o.free { let y = -58.0 + 14.0 * (o.ly - o.ry).clamp(-1.0, 1.0) + sway; o.both(112.0, y, 126.0, -8.0, 1.0) }
    match side {
        3 => { o.turn = 180.0 + sway; o.hop = 200.0; b.shoulder() - o.hop + b.peep_down() }
        n => { let d = if n == 1 { 1.0 } else { -1.0 }; o.turn = d * deg + sway; o.hop = 0.0; -d * b.peep(deg) }
    }
}

/// How full its belly is: four seconds in, six out. From 0 to 1.
pub fn breath_at(t: f32) -> f32 { let t = t % 10.0; let k = if t < 4.0 { t / 4.0 } else { 1.0 - (t - 4.0) / 6.0 }; k * k * (3.0 - 2.0 * k) }
