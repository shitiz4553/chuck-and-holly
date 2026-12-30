//! Everything they can do, in one list: its name, how you make it happen, a small scene of it, and what "Show me" does.
//! The settings draw it. What isn't in here nobody will find.
use crate::act::{self, pose, Beat, Mood};
use crate::feel::Ev;
use crate::life::{App, What};
use crate::notes;
use crate::puppet::{self, *};
use crate::toys;
use tiny_skia::*;

/// What a small scene shows.
#[derive(Clone, Copy, PartialEq)]
pub enum Pic { One(Mood), Two(Mood, Mood), /// A pair of these animals.
    Kind(usize, Mood), Mix, Game(u8), Perch, Sofa, Lights, Gift, Baby, Painting, Food, Rain, Snow, Sun, Say(Mood, &'static str), Sign(&'static str), Book, Headset, /// Looking in from three edges, on a window that you move, over to another screen, a note, the flowers, your own designs, and how loud you are.
    Edge, Wild, Cross, Note, Pots, Design, Meter }
/// What happens when you want to see it for real.
#[derive(Clone, Copy)]
pub enum Go { Ev(Ev), Tell(What), Both(Mood, f32), One(Mood, f32), Dance, Climb, Throw, /// Looks in from an edge, visits your other screen, comes because you sighed, and waits for you to move its window.
    Edge, Visit, Sigh, Wild, Menu(i32), /// A page of the settings.
    Page(usize) }
pub struct Card { pub name: &'static str, pub how: &'static str, pub pic: Pic, pub go: Go }
const fn c(name: &'static str, how: &'static str, pic: Pic, go: Go) -> Card { Card { name, how, pic, go } }
pub const P_LOOKS: usize = 1;
pub const P_DOES: usize = 2;
pub const P_CARE: usize = 5;
pub const P_HOME: usize = 6;
pub const P_SOUND: usize = 7;
pub const P_HELP: usize = 8;
pub const P_TASKS: usize = 9;
pub const P_YOU: usize = 10;
pub const P_DIARY: usize = 11;

const MOUSE: &[Card] = &[
    c("Stroke their heads", "Move your mouse slowly over a head", Pic::One(Mood::Love), Go::One(Mood::Love, 3.0)),
    c("Tickle them", "Move it quickly over a head", Pic::One(Mood::Tickle), Go::One(Mood::Tickle, 3.0)),
    c("Say hello", "Click one of them", Pic::One(Mood::Wave), Go::Both(Mood::Wave, 2.4)),
    c("Carry them", "Hold the left mouse button on one, and move it", Pic::One(Mood::Held), Go::One(Mood::Held, 2.4)),
    c("Throw them", "Let go while the mouse still moves", Pic::One(Mood::Fly), Go::Throw),
    c("Sit on a window", "Let one go on the top of a window", Pic::Perch, Go::Climb),
    c("Peek from the edges", "Drag one to the left, right or top edge of your screen", Pic::Edge, Go::Edge),
    c("Hold on tight", "Move the window they sit on. Not too wildly!", Pic::Wild, Go::Wild),
    c("Make them dizzy", "Carry one, and shake it", Pic::One(Mood::Dizzy), Go::One(Mood::Dizzy, 2.6)),
    c("Cross with you", "Close the window they sit on. Then stroke them", Pic::One(Mood::Angry), Go::One(Mood::Angry, 3.0)),
    c("Jealous", "Stroke only one of them for a while", Pic::Two(Mood::Love, Mood::Angry), Go::One(Mood::Sulk, 3.0)),
    c("Run after your mouse", "Now and then, by themselves", Pic::One(Mood::Run), Go::Page(P_DOES)),
];
const PAIR: &[Card] = &[
    c("Hug", "Put one beside the other, or wait", Pic::Two(Mood::Hug, Mood::Hug), Go::Tell(What::Hug)),
    c("High five", "Now and then, by themselves", Pic::Two(Mood::Five, Mood::Five), Go::Tell(What::Five)),
    c("Share a cookie", "Now and then, by themselves", Pic::Two(Mood::Eat, Mood::Eat), Go::Tell(What::Cookie)),
    c("Tell a secret", "Now and then, by themselves", Pic::Two(Mood::Whisper, Mood::Listen), Go::Tell(What::Secret)),
    c("Tag", "Now and then, by themselves", Pic::Two(Mood::Run, Mood::Run), Go::Tell(What::Tag)),
    c("Boo!", "Now and then, by themselves", Pic::Two(Mood::Boo, Mood::Scared), Go::Tell(What::Boo)),
    c("A small quarrel", "Seldom, and then they make up", Pic::Two(Mood::Angry, Mood::Sorry), Go::Tell(What::Quarrel)),
    c("Rock, paper, scissors", "Now and then, by themselves", Pic::Two(Mood::Fist, Mood::Fist), Go::Tell(What::Rps)),
];
const TYPING: &[Card] = &[
    c("You copy something", "Ctrl + C. They never read what it is", Pic::One(Mood::Catch), Go::Ev(Ev::Copy)),
    c("You paste it", "Ctrl + V", Pic::One(Mood::Toss), Go::Ev(Ev::Paste)),
    c("Undo", "Ctrl + Z", Pic::One(Mood::Rewind), Go::Ev(Ev::Undo)),
    c("Lots of backspace", "Hold it for a second, or press it again and again", Pic::Say(Mood::Comfort, "It’s okay"), Go::Ev(Ev::Erase)),
    c("Caps Lock", "Switch it on", Pic::Say(Mood::Shout, "HELLOOO!"), Go::Ev(Ev::Caps)),
    c("Fast scrolling", "Turn the mouse wheel quickly", Pic::Two(Mood::Blown, Mood::Blown), Go::Ev(Ev::Scroll(1.0))),
    c("Shake the mouse", "Quickly to and fro", Pic::Two(Mood::Dizzy, Mood::Dizzy), Go::Ev(Ev::Shake)),
    c("Hush while you type", "Write for a few seconds", Pic::Two(Mood::Quiet, Mood::Quiet), Go::Both(Mood::Quiet, 4.0)),
];
const THIS_PC: &[Card] = &[
    c("The volume", "Turn your speakers up or down", Pic::One(Mood::Knob), Go::Ev(Ev::Volume(0.7))),
    c("Mute", "Switch the sound off", Pic::Two(Mood::Zip, Mood::Zip), Go::Ev(Ev::Mute)),
    c("A new window", "Open any app", Pic::One(Mood::Peek), Go::Ev(Ev::Open(0.0))),
    c("Tidying up", "Close three windows, one after another", Pic::Two(Mood::Sweep, Mood::Sweep), Go::Ev(Ev::Tidy)),
    c("The recycle bin", "Empty it", Pic::One(Mood::Bag), Go::Ev(Ev::Bin)),
    c("A USB stick", "Plug one in", Pic::One(Mood::Plug), Go::Ev(Ev::Usb)),
    c("Headphones", "Connect them", Pic::Two(Mood::TryOn, Mood::TryOn), Go::Ev(Ev::Phones)),
    c("The charger", "Plug it in, or pull it out", Pic::One(Mood::PowerUp), Go::Ev(Ev::PowerIn)),
    c("Nearly empty", "Below 15 % battery", Pic::One(Mood::Weak), Go::One(Mood::Weak, 4.0)),
    c("No internet", "When it’s gone they look for it", Pic::Two(Mood::Search, Mood::Worry), Go::Ev(Ev::Offline)),
    c("Hard work", "When your PC is very busy for a while", Pic::One(Mood::Hot), Go::Ev(Ev::Hot)),
    c("You’re back!", "Unlock your PC", Pic::Two(Mood::Cheer, Mood::Cheer), Go::Ev(Ev::Unlock)),
    c("A message", "When Windows shows one, in its corner", Pic::One(Mood::Point), Go::Ev(Ev::Toast(9.0e6))),
    c("Dressed for it", "Open a game, a drawing app or a code editor", Pic::Headset, Go::Ev(Ev::Dress(1))),
    c("A download is done", "When a file arrives in Downloads", Pic::Two(Mood::Cheer, Mood::Clap), Go::Both(Mood::Cheer, 3.0)),
    c("Say cheese", "Take a screenshot, and they pose", Pic::Two(Mood::Photo, Mood::Photo), Go::Both(Mood::Photo, 3.0)),
];
const MUSIC: &[Card] = &[
    c("Dance", "Play music in any app: Spotify, your browser, a player", Pic::Two(Mood::Dance, Mood::Dance), Go::Dance),
    c("Next song", "A new song, a new move", Pic::Two(Mood::Spin, Mood::Spin), Go::Ev(Ev::Song)),
    c("Sing along", "Now and then, while music plays", Pic::One(Mood::Sing), Go::One(Mood::Sing, 5.0)),
    c("On a call", "A sign at first, then small headsets, and not a sound", Pic::Two(Mood::Call, Mood::Idle), Go::Both(Mood::Call, 4.0)),
    c("Laugh with you", "Laugh, if they may listen to your microphone", Pic::Two(Mood::Laugh, Mood::Laugh), Go::Both(Mood::Laugh, 3.4)),
    c("Clap twice", "And they clap too", Pic::Two(Mood::Clap, Mood::Clap), Go::Both(Mood::Clap, 3.0)),
    c("Too loud", "A sudden noise, and they cover their ears", Pic::Two(Mood::Ears, Mood::Ears), Go::Both(Mood::Ears, 3.0)),
    c("Hum with me", "Hum or sing, and they sway along. Then they clap", Pic::Two(Mood::Sway, Mood::Sway), Go::Both(Mood::Sway, 5.0)),
    c("A big sigh", "Sigh, and one of them comes to hug you", Pic::Two(Mood::Near, Mood::Comfort), Go::Sigh),
    c("They listen", "Talk, and they nod", Pic::One(Mood::Nod), Go::Page(P_SOUND)),
];
const CARE: &[Card] = &[
    c("Feed them", "Right-click, Feed them. Everybody has a favourite", Pic::Food, Go::Page(P_CARE)),
    c("A bath", "Right-click, Together, A bath. Click for more bubbles", Pic::Two(Mood::Bath, Mood::Bath), Go::Menu(40)),
    c("Teach a trick", "Right-click, Teach a trick. The third time it works", Pic::One(Mood::Flip), Go::Page(P_CARE)),
    c("They paint for you", "Right-click, Together, or wait. Click the picture to keep it", Pic::Painting, Go::Menu(41)),
    c("Take a photo", "Right-click, Together. It’s in your Pictures folder", Pic::Two(Mood::Photo, Mood::Photo), Go::Menu(42)),
    c("Make a clip", "Right-click, Together. Three seconds, to send to friends", Pic::Two(Mood::Dance, Mood::Dance), Go::Menu(43)),
    c("Presents", "One stands there now and then. Click it", Pic::Gift, Go::Page(P_CARE)),
    c("Friendship", "It grows, and brings new clothes and dances", Pic::Two(Mood::Love, Mood::Love), Go::Page(P_YOU)),
    c("Moods that last", "They stay happy, proud or sad for a while, and they know why", Pic::Two(Mood::Proud, Mood::Mope), Go::Page(P_YOU)),
    c("Their diary", "What happened, in their words", Pic::Book, Go::Page(P_DIARY)),
    c("Ask them", "Right-click, Together. Yes or no?", Pic::Say(Mood::Think, "Hmm…"), Go::Menu(23)),
];
const HOME: &[Card] = &[
    c("A sofa", "They like to sit there. Move it with your mouse", Pic::Sofa, Go::Page(P_HOME)),
    c("Lights and a plant", "Switch them on under At home", Pic::Lights, Go::Page(P_HOME)),
    c("A baby", "Any animal you like. It goes where they go", Pic::Baby, Go::Page(P_HOME)),
    c("Your other screen", "Now and then one walks over there, and comes back later", Pic::Cross, Go::Visit),
    c("Rain", "If it rains where you live", Pic::Rain, Go::Page(P_HOME)),
    c("Snow", "If it snows where you live", Pic::Snow, Go::Page(P_HOME)),
    c("Sunshine", "If the sun shines where you live", Pic::Sun, Go::Page(P_HOME)),
    c("A cosy day", "Right-click, A cosy day", Pic::Two(Mood::Cosy, Mood::Cosy), Go::Both(Mood::Cosy, 5.0)),
    c("Films", "They watch with you, or hide while something fills the screen", Pic::Two(Mood::Film, Mood::Film), Go::Both(Mood::Film, 5.0)),
    c("Asleep", "Leave your PC alone for three minutes", Pic::Two(Mood::Sleep, Mood::Sleep), Go::Both(Mood::Sleep, 5.0)),
    c("Up late", "After eleven they get sleepy", Pic::Two(Mood::Late, Mood::Yawn), Go::Both(Mood::Yawn, 2.6)),
    c("Special days", "Your birthday, Halloween, Christmas and New Year", Pic::Two(Mood::Cake, Mood::Cheer), Go::Page(P_YOU)),
    c("Leave me alone", "Right-click. They’re gone for an hour, and come back", Pic::One(Mood::Bow), Go::Menu(44)),
];
const HELP: &[Card] = &[
    c("A glass of water", "After 50 minutes of work", Pic::Two(Mood::Sip, Mood::Sip), Go::Page(P_HELP)),
    c("Rest your eyes", "20 seconds, every 20 minutes", Pic::Two(Mood::Eyebreak, Mood::Eyebreak), Go::Page(P_HELP)),
    c("Focus time", "They work beside you until the time is up", Pic::Two(Mood::Focus, Mood::Focus), Go::Page(P_HELP)),
    c("Breathe", "One quiet minute with them", Pic::Two(Mood::Breathe, Mood::Breathe), Go::Page(P_HELP)),
    c("Remind me", "At a time you choose they hold up a sign", Pic::Sign("Call mum"), Go::Page(P_HELP)),
    c("Sticky notes", "Write one, and they hold it up. Drag it wherever you want it", Pic::Note, Go::Page(P_TASKS)),
    c("Habits", "Every day you keep one, they water its flower, and it grows", Pic::Pots, Go::Page(P_TASKS)),
    c("To do", "They throw confetti for everything you finish", Pic::Two(Mood::Cheer, Mood::Clap), Go::Page(P_TASKS)),
];
const KINDS: &[Card] = &[
    c("Cats", "They purr, and push things over", Pic::Kind(7, Mood::Purr), Go::Page(P_LOOKS)),
    c("Dogs", "Woof! Their tails never stop", Pic::Kind(8, Mood::Wag), Go::Page(P_LOOKS)),
    c("Bears", "Honey, honey, honey", Pic::Kind(9, Mood::Munch), Go::Page(P_LOOKS)),
    c("Bunnies", "They hop about", Pic::Kind(10, Mood::Hop), Go::Page(P_LOOKS)),
    c("Pandas", "There’s always some bamboo", Pic::Kind(11, Mood::Munch), Go::Page(P_LOOKS)),
    c("Foxes", "They’re up to something", Pic::Kind(12, Mood::Giggle), Go::Page(P_LOOKS)),
    c("Penguins", "Why walk, if you can slide?", Pic::Kind(13, Mood::Slide), Go::Page(P_LOOKS)),
    c("Frogs", "Ribbit!", Pic::Kind(14, Mood::Hop), Go::Page(P_LOOKS)),
    c("Baby dinosaurs", "Rawr! Very dangerous", Pic::Kind(15, Mood::Roar), Go::Page(P_LOOKS)),
    c("Ducks", "Quack!", Pic::Kind(16, Mood::Hop), Go::Page(P_LOOKS)),
    c("Your own design", "Any colour, other ears, spots, stripes, hearts and cheeks", Pic::Design, Go::Page(P_LOOKS)),
    c("Mix them", "A cat and a dog? They get along", Pic::Mix, Go::Page(P_LOOKS)),
];
pub const GAMES: [Card; 14] = [
    c("Basketball", "Pull the ball back, let go. Off a window it counts three", Pic::Game(0), Go::Menu(100)),
    c("One minute", "As many as you can. After three the hoop moves", Pic::Game(1), Go::Menu(101)),
    c("Fetch", "Take the ball and throw it. One of them brings it back", Pic::Game(2), Go::Menu(102)),
    c("Football", "Pull the ball back and let go. One of them keeps the goal", Pic::Game(3), Go::Menu(103)),
    c("Balloon", "Touch it with your mouse. Together you keep it in the air", Pic::Game(4), Go::Menu(104)),
    c("Bowling", "Pull back and roll. One of them is a pin", Pic::Game(5), Go::Menu(105)),
    c("Hide and seek", "They hide behind your windows. Find and click them", Pic::Game(6), Go::Menu(106)),
    c("Whack-a-monster", "Click them when they come out of a hole", Pic::Game(7), Go::Menu(107)),
    c("Tic-tac-toe", "You’re the hearts and they’re the stars", Pic::Game(8), Go::Menu(108)),
    c("Catch the snacks", "Move your mouse, and one of them runs along. No chillies!", Pic::Game(9), Go::Menu(109)),
    c("Tug of war", "Take the red ring and pull, again and again", Pic::Game(10), Go::Menu(110)),
    c("Fishing", "Click the float when it dips", Pic::Game(11), Go::Menu(111)),
    c("Duel with Holly", "Five shots each, near and far. Beat her!", Pic::Game(12), Go::Menu(112)),
    c("Duel with Chuck", "Five shots each, near and far. Beat him!", Pic::Game(13), Go::Menu(113)),
];
pub const GROUPS: [(&str, &[Card]); 10] = [("With your mouse", MOUSE), ("Games", &GAMES), ("Keys and wheel", TYPING), ("Your PC", THIS_PC), ("Music and voices", MUSIC), ("Look after them", CARE), ("At home", HOME), ("With each other", PAIR), ("They help you", HELP), ("Who they can be", KINDS)];
/// What each kind of reaction looks like, in the order of `feel::KINDS`.
pub const MOODS: [Mood; crate::feel::KINDS.len()] = [Mood::Catch, Mood::Toss, Mood::Rewind, Mood::Comfort, Mood::Shout, Mood::Knob, Mood::Zip, Mood::Spin, Mood::Blown, Mood::Dizzy, Mood::Peek, Mood::Sweep, Mood::Bag, Mood::Plug, Mood::PowerUp, Mood::Search, Mood::Hot, Mood::Point, Mood::Proud];

/// These go on and on. All others begin, end, and begin again.
fn long(m: Mood) -> bool { matches!(m, Mood::Idle | Mood::Late | Mood::Dance | Mood::Quiet | Mood::Call | Mood::Sip | Mood::Sleep | Mood::Weak | Mood::Film | Mood::Cosy | Mood::Walk | Mood::Run | Mood::Held | Mood::Fly | Mood::Hug | Mood::Focus | Mood::Breathe | Mood::Eyebreak | Mood::Board | Mood::Sing | Mood::Knob | Mood::Sweep | Mood::Search | Mood::Hot | Mood::Bath | Mood::Purr | Mood::Wag | Mood::Sit | Mood::Fish | Mood::Pull | Mood::Ready | Mood::Rain | Mood::Shiver | Mood::Cake | Mood::Dizzy | Mood::Sway | Mood::Lift | Mood::Cling | Mood::Water) }
/// One moment of a mood that has no end: it starts from standing, and goes back to it.
pub fn moment(m: Mood, t: f32, girl: bool, body: usize, way: f32) -> Pose {
    let beat = Beat { at: t * 1.9, loud: 0.6, on: matches!(m, Mood::Dance | Mood::Sing), ..Default::default() };
    let far = if m == Mood::Flip { 1.9 } else { 2.9 };
    let (since, k) = if long(m) { (t + 2.0, 1.0) } else { let q = t % far; (q, (q / 0.22).min((far - 0.35 - q) / 0.22).clamp(0.0, 1.0)) };
    let mut o = pose(Mood::Idle, t, t, girl, body, beat, way);
    let to = pose(m, since, t, girl, body, beat, way);
    if k > 0.0 { o.glide(&to, k) }
    if m == Mood::Knob { o.level = 0.5 + 0.4 * (t * 1.6).sin() }
    if matches!(m, Mood::Idle | Mood::Ready | Mood::Rain | Mood::Shiver | Mood::Lift) { o.blink = if (t + if girl { 0.0 } else { 1.1 }) % 3.7 < 0.12 { 1.0 } else { 0.0 } }
    o
}
/// One of them, standing at x and y in the picture.
#[allow(clippy::too_many_arguments)]
fn actor(to: &mut Pixmap, words: &Words, look: &Look, o: &Pose, say: Option<&str>, board: Option<(&str, bool)>, x: f32, y: f32, s: f32) {
    let Some(mut px) = Pixmap::new((ROOM.2 * s).ceil() as u32, (ROOM.3 * s).ceil() as u32) else { return };
    puppet::draw(&mut px, 0.0, look, o, &[], say.map(|t| (t, 1.0)), board, 9, words, s);
    to.draw_pixmap((x + o.room() * s).round() as i32, (y + ROOM.1 * s).round() as i32, px.as_ref(), &Default::default(), Transform::identity(), None);
}
fn mixed(a: f32, b: f32, q: f32) -> f32 { a + (b - a) * q.clamp(0.0, 1.0) }
/// Draws a scene into the whole picture. `k` is how many dots a step in the settings is.
pub fn scene(px: &mut Pixmap, k: f32, pic: Pic, t: f32, a: &App, sky: Rgb) {
    let (w, h) = (px.width() as f32 / k, px.height() as f32 / k);
    { let mut p = Pen { px, t: Transform::from_scale(k, k) }; p.fill(boxy(0.0, 0.0, w, h, 14.0), sky) }
    let words = &a.words;
    let (mid, low) = (w / 2.0, h - 12.0);
    let s = 0.27 * k;
    let looks = [a.look(true), a.look(false)];
    let at = |x: f32, y: f32, z: f32| Transform::from_scale(z * k, z * k).post_translate(x * k, y * k);
    let put = |px: &mut Pixmap, girl: bool, m: Mood, x: f32, way: f32, s: f32| { let l = looks[!girl as usize]; let o = moment(m, t, girl, l.body, way); actor(px, words, &l, &o, None, if m == Mood::Call { Some(("On a call", true)) } else { None }, x * k, low * k, s) };
    let near = |m: Mood| match m { Mood::Hug => 17.0, Mood::Whisper | Mood::Listen => 26.0, Mood::Eat => 30.0, Mood::Bath => 50.0, _ => 38.0 };
    match pic {
        Pic::One(m) => {
            let girl = !matches!(m, Mood::Angry | Mood::Catch | Mood::Rewind | Mood::Plug | Mood::Hot | Mood::Bag);
            let (mut x, mut way) = (mid, 1.0);
            if matches!(m, Mood::Run | Mood::Bag | Mood::Walk) { let q = t * 0.35 % 2.0; way = if q < 1.0 { 1.0 } else { -1.0 }; x = mid + 48.0 * (if q < 1.0 { q * 2.0 - 1.0 } else { 3.0 - q * 2.0 }) }
            if m == Mood::Fly { x = mid - 60.0 + 120.0 * (t * 0.6 % 1.0) }
            put(px, girl, m, x, way, s);
        }
        Pic::Two(m, n) => {
            if m == Mood::Run { let q = t * 0.4 % 2.0; let way = if q < 1.0 { 1.0 } else { -1.0 }; let x = mid + 40.0 * (if q < 1.0 { q * 2.0 - 1.0 } else { 3.0 - q * 2.0 }); put(px, true, m, x - 34.0 * way, way, s); put(px, false, n, x + 34.0 * way, way, s); return }
            let d = near(m);
            put(px, true, m, mid - d, 1.0, s); put(px, false, n, mid + d, -1.0, s);
        }
        Pic::Headset => { let i = (t / 2.6) as usize % 3; for girl in [true, false] { let mut l = looks[!girl as usize]; l.wear = l.wear & !(HATS | 3 | LOVELY) | [HEADSET, BERET, 1][i]; let o = moment(Mood::Proud, t, girl, l.body, 1.0); actor(px, words, &l, &o, None, None, (mid + if girl { -38.0 } else { 38.0 }) * k, low * k, s) } }
        Pic::Kind(..) | Pic::Mix => {
            for girl in [true, false] {
                let (body, m) = match pic { Pic::Kind(b, m) => (b, m), _ => (if girl { 7 } else { 8 }, if girl { Mood::Love } else { Mood::Wag }) };
                let x = if m == Mood::Slide { let q = (t * 0.35 + if girl { 0.0 } else { 0.5 }) % 1.0; -30.0 + (w + 60.0) * q } else { mid + if girl { -38.0 } else { 38.0 } };
                let look = natural(body, girl);
                let mut o = moment(m, t + if girl { 0.0 } else { 0.4 }, girl, body, 1.0);
                if m == Mood::Munch { o.food = favourite(body, girl) }
                actor(px, words, &look, &o, None, None, x * k, low * k, s);
            }
        }
        Pic::Food => { for girl in [true, false] { let l = looks[!girl as usize]; let mut o = moment(Mood::Munch, t, girl, l.body, 1.0); o.food = favourite(l.body, girl); actor(px, words, &l, &o, None, None, (mid + if girl { -38.0 } else { 38.0 }) * k, low * k, s) } }
        Pic::Say(m, words_) => { let l = looks[0]; let o = moment(m, t, true, l.body, 1.0); actor(px, words, &l, &o, Some(words_), None, mid * k, low * k, 0.245 * k) }
        Pic::Sign(b) => { let l = looks[0]; let o = moment(Mood::Board, t, true, l.body, 1.0); actor(px, words, &l, &o, None, Some((b, false)), mid * k, low * k, 0.245 * k) }
        Pic::Perch => {
            let top = 74.0;
            { let mut p = Pen { px, t: Transform::from_scale(k, k) }; p.fill(boxy(34.0, top, w - 68.0, h, 7.0), WHITE); p.fill(boxy(34.0, top, w - 68.0, 13.0, 6.0), VIOLET); for i in 0..3 { p.dot(w - 44.0 - i as f32 * 9.0, top + 6.5, 2.4, WHITE) } }
            for girl in [true, false] { let l = looks[!girl as usize]; let mut o = moment(Mood::Idle, t, girl, l.body, 1.0); act::seat(&mut o, Mood::Idle, l.body, (t * 2.3 + if girl { 0.0 } else { 0.9 }).sin()); actor(px, words, &l, &o, None, None, (mid + if girl { -30.0 } else { 30.0 }) * k, top * k, 0.19 * k) }
        }
        Pic::Sofa => { toys::sofa(px, at(mid, low, 0.36)); for girl in [true, false] { let l = looks[!girl as usize]; let mut o = moment(Mood::Idle, t, girl, l.body, 1.0); act::seat(&mut o, Mood::Idle, l.body, (t * 2.3 + if girl { 0.0 } else { 0.9 }).sin()); actor(px, words, &l, &o, None, None, (mid + if girl { -30.0 } else { 30.0 }) * k, (low - 29.0) * k, 0.21 * k) } }
        Pic::Lights => { toys::lights(px, at(mid, low, 0.3), 620.0, (t * 1.1) as i32 % 3); toys::plant(px, at(w - 40.0, low, 0.3)); put(px, true, Mood::Idle, mid - 34.0, 1.0, 0.2 * k); put(px, false, Mood::Idle, mid + 16.0, 1.0, 0.2 * k) }
        Pic::Gift => { let q = t % 3.4; let open = ((q - 1.6) * 3.0).clamp(0.0, 1.0); put(px, true, if q < 1.6 { Mood::Idle } else { Mood::Amazed }, mid - 34.0, 1.0, s); toys::present(px, at(mid + 46.0 + if q < 1.4 { (q * 40.0).sin() * 1.2 } else { 0.0 }, low, 0.44), open) }
        Pic::Baby => { put(px, true, Mood::Idle, mid - 26.0, 1.0, s); let b = if a.keep.pet > 0 { (a.keep.pet - 1) as usize } else { 7 }; let l = natural(b, true); let o = moment(Mood::Hop, t, true, b, 1.0); actor(px, words, &l, &o, None, None, (mid + 40.0) * k, low * k, s * 0.46) }
        Pic::Painting => { toys::picture(px, at(mid, h / 2.0, 0.42), 5 + (t / 3.0) as u32 * 7, skin(looks[0].skin), skin(looks[1].skin)) }
        Pic::Rain | Pic::Snow | Pic::Sun => {
            let m = match pic { Pic::Rain => Mood::Rain, Pic::Snow => Mood::Shiver, _ => Mood::Idle };
            for girl in [true, false] { let mut l = looks[!girl as usize]; l.wear |= match pic { Pic::Snow => 4, Pic::Sun => 2, _ => 0 }; let o = moment(m, t, girl, l.body, 1.0); actor(px, words, &l, &o, None, None, (mid + if girl { -38.0 } else { 38.0 }) * k, low * k, s) }
            let mut p = Pen { px, t: Transform::from_scale(k, k) };
            for i in 0..16 { let f = i as f32; let x = (f * 61.0) % w; let v = if pic == Pic::Rain { 1.5 } else { 0.35 }; let y = ((f * 0.37 + t * v) % 1.0) * h; match pic { Pic::Rain => p.line(&format!("M{x} {y}L{} {}", x - 1.6, y + 8.0), (92, 160, 236), 1.7), Pic::Snow => p.dot(x + 5.0 * (t + f).sin(), y, 2.4, WHITE), _ => {} } }
            if pic == Pic::Sun { p.dot(24.0, 24.0, 12.0, SUN); for i in 0..8 { let r = (i as f32 * 45.0 + t * 14.0).to_radians(); p.line(&format!("M{} {}L{} {}", 24.0 + 16.0 * r.cos(), 24.0 + 16.0 * r.sin(), 24.0 + 20.0 * r.cos(), 24.0 + 20.0 * r.sin()), SUN, 2.6) } }
        }
        Pic::Book => {
            let mut p = Pen { px, t: Transform::from_scale(k, k) };
            p.fill(boxy(mid - 64.0, 18.0, 128.0, h - 34.0, 8.0), HOT); p.fill(boxy(mid - 59.0, 22.0, 57.0, h - 43.0, 4.0), WHITE); p.fill(boxy(mid + 2.0, 22.0, 57.0, h - 43.0, 4.0), WHITE);
            let n = (t * 3.0) as i32 % 13;
            for i in 0..5 { let y = 34.0 + i as f32 * 11.0; if i < n { p.line(&format!("M{} {y}L{} {y}", mid - 51.0, mid - 14.0 - (i * 5 % 13) as f32), (190, 178, 220), 2.6) } if i + 5 < n && i < 3 { p.line(&format!("M{} {y}L{} {y}", mid + 10.0, mid + 48.0 - (i * 7 % 11) as f32), (190, 178, 220), 2.6) } }
            p.heart(mid + 31.0, 79.0, 0.36 + 0.03 * (t * 4.0).sin(), 0.0, HOT);
        }
        Pic::Edge => {
            for (i, (side, girl, m)) in [(1u8, true, Mood::Idle), (2, false, Mood::Wave), (3, true, Mood::Idle)].into_iter().enumerate() {
                let girl = if side == 3 { (t / 3.0) as i32 % 2 == 0 } else { girl };
                let l = looks[!girl as usize];
                let mut o = moment(m, t, girl, l.body, 1.0);
                let e = act::hang(&mut o, m, side, l.body);
                o.edge = e;
                // One after the other they hide, and look in again.
                let q = ((t + i as f32 * 1.4) % 4.2 - 3.3).max(0.0) / 0.9;
                o.sink = (q * std::f32::consts::PI).sin() * 0.9;
                let z = 0.2 * k;
                let (x, y) = match side { 1 => (0.0, 96.0 * k), 2 => (w * k, 96.0 * k), _ => (mid * k, 0.0) };
                actor(px, words, &l, &o, None, None, if side < 3 { x - e * z } else { x }, if side < 3 { y } else { y - e * z }, z);
            }
        }
        Pic::Wild => {
            let (v, off) = ((t * 2.6).cos(), (t * 2.6).sin() * 26.0);
            let (l, top) = (40.0 + off, 72.0);
            { let mut p = Pen { px, t: Transform::from_scale(k, k) }; p.fill(boxy(l, top, w - 80.0, h, 7.0), WHITE); p.fill(boxy(l, top, w - 80.0, 13.0, 6.0), VIOLET); for i in 0..3 { p.dot(l + w - 90.0 - i as f32 * 9.0, top + 6.5, 2.4, WHITE) } }
            for girl in [true, false] { let l = looks[!girl as usize]; let mut o = moment(Mood::Cling, t, girl, l.body, 1.0); act::seat(&mut o, Mood::Cling, l.body, 0.0); o.lean = -18.0 * v; (o.lfx, o.rfx) = (-20.0 * v, -20.0 * v); (o.eyes, o.lips, o.gape) = if girl { (Eyes::Happy, Mouth::Open, 0.8) } else { (Eyes::Wide, Mouth::Oh, 0.0) }; actor(px, words, &l, &o, None, None, (mid + off + if girl { -27.0 } else { 27.0 }) * k, top * k, 0.19 * k) }
        }
        Pic::Cross => {
            { let mut p = Pen { px, t: Transform::from_scale(k, k) }; for x in [12.0, mid + 3.0] { let u = mid - 15.0; p.fill(boxy(x, 14.0, u, h - 34.0, 7.0), VIOLET); p.fill(boxy(x + 4.0, 18.0, u - 8.0, h - 42.0, 4.0), WHITE); p.fill(boxy(x + u / 2.0 - 9.0, h - 21.0, 18.0, 11.0, 2.0), VIOLET) } }
            let q = t * 0.2 % 2.0; let (way, u) = if q < 1.0 { (1.0, q) } else { (-1.0, 2.0 - q) };
            let u = ((u - 0.15) / 0.7).clamp(0.0, 1.0); let still = u <= 0.0 || u >= 1.0;
            let l = looks[0]; let o = moment(if still { Mood::Wave } else { Mood::Walk }, t, true, l.body, way);
            actor(px, words, &l, &o, None, None, mixed(48.0, w - 48.0, u) * k, (h - 25.0) * k, 0.2 * k);
        }
        Pic::Note => {
            let l = looks[0]; let o = moment(Mood::Lift, t, true, l.body, 1.0);
            let z = 0.18; let text = ["Buy milk".to_string(), "and eggs".into()];
            let q = t % 4.0; let up = (q / 0.4).min(1.0);
            actor(px, words, &l, &o, None, None, (mid - 30.0) * k, low * k, z * k);
            notes::sticky(px, at(mid - 30.0, low - (284.0 * z + 122.0 * 0.42) * up, 0.42), words, &text, 0, 0.42 * k);
            notes::sticky(px, at(mid + 50.0, 22.0, 0.36), words, &["Call Mia".to_string()], 3, 0.36 * k);
        }
        Pic::Pots => {
            let q = t % 8.4; let step = (q / 1.4) as usize + 1; let u = q % 1.4 / 0.5;
            let one = |step: usize, name: &str, colour: Rgb, done: bool, size: f32| notes::Pot { step, dry: 0, done, name: name.into(), colour, size, clay: done as usize };
            let list = [one(step.min(6), "Read", HOT, true, 1.0 + 0.2 * (u.min(1.0) * std::f32::consts::PI).sin()), one(4, "Water", SUN, false, 1.0)];
            notes::pots(px, at(mid + 32.0, low, 0.47), words, &list, 0.47 * k);
            put(px, false, Mood::Water, 26.0, 1.0, 0.2 * k);
        }
        Pic::Design => {
            let n = (t / 1.5) as usize;
            for i in 0..2 { let n = n + i * 3; let girl = i == 0; let mut l = looks[i]; l.skin = puppet::mixed((n * 77 % 360) as i32, 52 + (n * 13 % 30) as i32); l.wear = 0; l.own = Own { ears: 2 + (n % 6) as u8, marks: 1 + (n % 6) as u8, ink: [1, 3, 5, 6, 2, 7][n % 6], cheeks: (n % 6) as u8 }; let o = moment(Mood::Idle, t, girl, l.body, 1.0); actor(px, words, &l, &o, None, None, (mid + if girl { -38.0 } else { 38.0 }) * k, low * k, s) }
        }
        Pic::Meter => {
            let v = crate::ear::LEVEL.load(std::sync::atomic::Ordering::Relaxed) as f32 / 1000.0;
            let mut p = Pen { px, t: Transform::from_scale(k, k) };
            let n = ((w - 20.0) / 11.0) as i32;
            for i in 0..n { let u = i as f32 / n as f32; let tall = 10.0 + (h - 22.0) * (0.35 + 0.65 * u); let c = if u < v { [(72, 210, 140), SUN, HOT][((u * 3.2) as usize).min(2)] } else { (184, 178, 206) }; let x = 12.0 + i as f32 * 11.0; p.fade(boxy(x, (h - tall) / 2.0, 6.5, tall, 3.2), c, if u < v { 1.0 } else { 0.5 }) }
        }
        Pic::Game(g) => game(px, k, g, t, a, (w, low), &at, &put),
    }
}
/// As they come: the animal's own colours, and hers with a bow.
pub fn natural(body: usize, girl: bool) -> Look { let (h, c) = BODIES[body.min(BODIES.len() - 1)].own().unwrap_or((0, 6)); Look { girl, body, skin: if girl { h } else { c }, mouth: if body >= puppet::MONSTERS { 1 } else { 0 }, ..Default::default() } }

type Put<'a> = &'a dyn Fn(&mut Pixmap, bool, Mood, f32, f32, f32);
#[allow(clippy::too_many_arguments)]
fn game(px: &mut Pixmap, k: f32, g: u8, t: f32, a: &App, (w, low): (f32, f32), at: &dyn Fn(f32, f32, f32) -> Transform, put: Put) {
    let s = 0.27 * k;
    let words = &a.words;
    let ball = |px: &mut Pixmap, x: f32, y: f32, z: f32, turn: f32| puppet::ball(&mut Pen { px, t: at(x, y, z) }, 30.0, turn);
    match g {
        12 | 13 => {
            // You, from below, and then the other one.
            let they = g == 12;
            let (q, yours) = (t % 2.6, (t / 2.6) as i32 % 2 == 0);
            put(px, !they, if yours && q < 0.5 { Mood::Lift } else { Mood::Clap }, w - 78.0, -1.0, 0.22 * k);
            put(px, they, if yours { Mood::Ready } else { Mood::Shoot }, w - 32.0, -1.0, 0.22 * k);
            toys::hoop(px, at(8.0, 54.0, 0.33), 1.0, 0.0);
            let from = if yours { (w - 78.0, low - 322.0 * 0.22) } else { (w - 32.0, low - 300.0 * 0.22) };
            let p = (q - 0.5) / 0.85;
            if p >= 0.0 || yours { let p = p.max(0.0); let (x, y) = if p < 1.0 { (mixed(from.0, 43.6, p), mixed(from.1, 50.0, p) - 66.0 * p * (1.0 - p)) } else { let f = (p - 1.0) * 1.3; if f > 1.0 { return } (43.6, 50.0 + (low - 58.0) * f * f) }; ball(px, x, y, 0.27, t * 300.0); if p > 1.0 { let mut z = Pen { px, t: at(8.0, 54.0, 0.33) }; z.line("M61 0L155 0", (232, 84, 24), 11.0) } }
        }
        0 | 1 => {
            let (q, up) = (t % 2.9, if g == 1 { 11.0 * (t * 1.4).sin() } else { 0.0 });
            put(px, true, Mood::Shoot, w - 48.0, -1.0, s);
            toys::hoop(px, at(8.0, 60.0 + up, 0.36), 1.0, 0.0);
            let p = (q - 0.5) / 0.85;
            let (x, y) = if p < 0.0 { return } else if p < 1.0 { (mixed(w - 48.0, 47.0, p), mixed(26.0, 56.0 + up, p) - 74.0 * p * (1.0 - p)) } else { let f = (p - 1.0) * 1.3; if f > 1.0 { return } (47.0, 56.0 + up + (low - 65.0 - up) * f * f) };
            ball(px, x, y, 0.3, t * 300.0);
            if p > 1.0 { let mut z = Pen { px, t: at(8.0, 60.0 + up, 0.36) }; z.line("M61 0L155 0", (232, 84, 24), 11.0) }
        }
        2 => {
            let q = t % 4.4;
            let far = w - 44.0;
            let (x, m, way) = if q < 0.7 { (40.0, Mood::Ready, 1.0) } else if q < 1.9 { (mixed(40.0, far, (q - 0.7) / 1.2), Mood::Run, 1.0) } else if q < 3.7 { (mixed(far, 40.0, (q - 1.9) / 1.6), Mood::Carry, -1.0) } else { (40.0, Mood::Wag, 1.0) };
            put(px, true, m, x, way, s);
            if q < 1.9 { let p = (q / 1.1).min(1.0); let y = low - 9.0 - (64.0 * (1.0 - p) * (p * 3.0 * 3.1416).cos().abs()).max(0.0); ball(px, mixed(58.0, far + 14.0, p), y, 0.3, q * 400.0) }
        }
        3 => {
            let q = t % 2.9;
            toys::goal(px, at(52.0, low, 0.22), -1.0);
            put(px, false, if q < 0.5 { Mood::Ready } else { Mood::Block }, 82.0, 1.0, s);
            let p = (q - 0.45) / 0.8;
            let (x, y) = if p < 0.0 { (w - 28.0, low - 9.0) } else { (mixed(w - 28.0, 32.0, p), low - 9.0 - 210.0 * p.min(1.0) * (1.0 - 0.62 * p.min(1.0))) };
            toys::football(&mut Pen { px, t: at(x, y.max(12.0), 0.3) }, p.clamp(0.0, 1.0) * -500.0);
        }
        4 => {
            let q = (t * 0.55) % 2.0; let up = (q % 1.0 * std::f32::consts::PI).sin(); let left = q < 1.0;
            for girl in [true, false] { put(px, girl, if q % 1.0 < 0.22 && left == girl { Mood::Block } else { Mood::Ready }, if girl { 42.0 } else { w - 42.0 }, 1.0, 0.22 * k) }
            toys::balloon(px, at(w / 2.0 + if left { -1.0 } else { 1.0 } * mixed(30.0, -30.0, q % 1.0), 52.0 - 26.0 * up, 0.27), 6.0 * (t * 2.0).sin());
        }
        5 => {
            let q = t % 3.2; let x = w - 22.0 - q * 130.0;
            let all: Vec<(f32, f32)> = (0..4).map(|n| { let u = 66.0 + n as f32 * 23.0; ((n as f32) * 56.0, ((u - x) / 26.0).clamp(0.0, 1.0)) }).collect();
            put(px, false, if x > 34.0 { Mood::Zip } else { Mood::Dizzy }, 30.0, 1.0, 0.24 * k);
            toys::pins(px, at(66.0, low, 0.41), &all, -1.0);
            if x > -14.0 { let mut p = Pen { px, t: at(x, low - 11.0, 0.36) }; p.dot(0.0, 0.0, 30.0, (92, 52, 196)); p.dot(-1.0, -1.5, 28.0, VIOLET); let mut z = p.at(0.0, 0.0, -t * 300.0, 1.0); for (x, y) in [(-6.0, -14.0), (6.0, -14.0), (0.0, -4.0)] { z.dot(x, y, 3.8, INK) } }
        }
        6 => {
            let up = |o: f32| ((t * 0.9 + o).sin() * 1.6).clamp(-1.0, 1.0) * 14.0;
            let looks = [a.look(true), a.look(false)];
            for girl in [true, false] { let l = looks[!girl as usize]; let o = moment(Mood::Look, t, girl, l.body, 1.0); actor(px, words, &l, &o, None, None, (if girl { 74.0 } else { w - 66.0 }) * k, (112.0 - up(if girl { 0.0 } else { 2.4 })) * k, 0.24 * k) }
            let mut p = Pen { px, t: Transform::from_scale(k, k) };
            p.fill(boxy(28.0, 62.0, w - 56.0, low, 7.0), WHITE); p.fill(boxy(28.0, 62.0, w - 56.0, 13.0, 6.0), VIOLET); for i in 0..3 { p.dot(w - 38.0 - i as f32 * 9.0, 68.5, 2.4, WHITE) }
            for i in 0..2 { p.line(&format!("M42 {0}L{1} {0}", 86.0 + i as f32 * 11.0, w - 60.0 - i as f32 * 30.0), (226, 218, 244), 4.0) }
        }
        7 => {
            toys::holes(px, at(w / 2.0, low - 4.0, 0.29), 3, 220.0);
            let n = (t / 1.5) as i32; let q = t % 1.5;
            let girl = n % 2 == 0; let l = a.look(girl);
            let mut o = moment(if q > 0.8 { Mood::Dizzy } else { Mood::Look }, t, girl, l.body, 1.0);
            o.hole = 1.0; o.sink = 1.0 - (q / 0.25).min((1.5 - q) / 0.25).clamp(0.0, 0.88);
            actor(px, words, &l, &o, None, None, (w / 2.0 + (n * 2 % 3 - 1) as f32 * 63.8) * k, (low - 4.0) * k, 0.24 * k);
        }
        8 => {
            const MOVES: [(usize, u8); 7] = [(4, 1), (0, 2), (2, 1), (6, 2), (3, 1), (5, 2), (8, 1)];
            let n = ((t * 0.9) as usize % 10).min(7);
            let mut b = [0u8; 9]; for (i, v) in &MOVES[..n] { b[*i] = *v }
            put(px, false, if n < 7 { Mood::Think } else { Mood::Mope }, w - 44.0, -1.0, s);
            toys::tic(px, at(64.0, 57.0, 0.33), &b, None);
        }
        9 => {
            let to = |i: i32| 40.0 + (i * 47 % 100) as f32 / 100.0 * (w - 80.0);
            let n = (t / 1.1) as i32; let q = t / 1.1 % 1.0;
            let x = mixed(to(n), to(n + 1), (q * 1.4 - 0.2).clamp(0.0, 1.0));
            put(px, true, if (0.15..0.8).contains(&q) { Mood::Run } else { Mood::Ready }, x, if to(n + 1) > to(n) { 1.0 } else { -1.0 }, 0.22 * k);
            for i in 1..3 { let y = -16.0 + 76.0 * ((q + 2.0 - i as f32) / 1.0) * if i == 2 { 1.0 } else { 0.9 }; let y = if i == 1 { mixed(26.0, 62.0, q) } else { mixed(-14.0, 26.0, q) }.max(y.min(-99.0)); toys::snack(px, at(to(n + i), y, 0.34), ((n + i) * 5 % 12) as u8, t * 60.0) }
        }
        10 => {
            let off = 7.0 * (t * 2.0).sin();
            put(px, false, Mood::Pull, 46.0 + off, 1.0, s); put(px, true, Mood::Pull, 84.0 + off, 1.0, s);
            let z = 0.27; let (hx, hy) = (84.0 + off + 88.0 * z, low - 62.0 * z);
            toys::rope(px, at(hx, hy, z), (0.0, 0.0), ((w - 26.0 + off - hx) / z, 6.0), 130.0, true);
        }
        _ => {
            let l = a.look(true); let mut o = moment(Mood::Fish, t, true, l.body, 1.0); act::seat(&mut o, Mood::Fish, l.body, (t * 2.0).sin());
            { let mut p = Pen { px, t: Transform::from_scale(k, k) }; p.fill(boxy(-10.0, 72.0, 104.0, 90.0, 7.0), WHITE); p.fill(boxy(-10.0, 72.0, 104.0, 13.0, 6.0), VIOLET); p.fill(boxy(94.0, low - 8.0, w, 40.0, 0.5), (92, 182, 255)); }
            actor(px, words, &l, &o, None, None, 58.0 * k, 72.0 * k, 0.19 * k);
            let q = t % 4.0; let (bob, got) = if q > 2.6 { (-110.0 * ((q - 2.6) * 2.0).min(1.0), 1) } else if q > 1.8 { (12.0 + 8.0 * (t * 16.0).sin(), 0) } else { (4.0 * (t * 1.6).sin(), 0) };
            toys::line(px, at(58.0 + 158.0 * 0.19, 72.0 - 146.0 * 0.19, 0.26), 190.0, bob, got);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_card_says_how() { for (_, all) in GROUPS { for c in all { assert!(!c.name.is_empty() && !c.how.is_empty() && c.name.len() < 28, "{}", c.name) } } }
    #[test]
    fn games_are_in_the_same_order() { for (i, (g, p)) in GAMES.iter().zip(crate::play::GAMES).enumerate() { assert!(matches!(g.pic, Pic::Game(n) if n as usize == i) && matches!(g.go, Go::Menu(n) if n as usize == 100 + i)); if i != 1 { assert_eq!(g.name, p.1) } } }
}
