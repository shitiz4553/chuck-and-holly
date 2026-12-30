<div align="center">

# Chuck & Holly

**Free desktop pets for Windows: two little monsters who live on your taskbar.**<br>
They dance to your music, sit on your windows, bring you water, and hide when you watch a film.

<img src="media/hero.webp" width="760" alt="Holly and Chuck wave, dance, hug, laugh and fall asleep on a taskbar">

[**Download for Windows**](https://github.com/shitiz4553/chuck-and-holly/releases/latest/download/Chuck-and-Holly-Setup.exe) · Windows 10 and 11 · about 1 MB · free and open source · [Website](https://chuckhole.appweblabs.com/chuck-and-holly)

</div>

## You won't notice they're running

**Under 1 % of the processor and about 25 MB of memory**, even while you play with them. They're drawn by a small program written in Rust. There's no browser inside, and nothing to install besides it.

| What they're doing | Processor | Memory |
|---|---|---|
| Out of the way, while a game fills the screen | 0.00 % | 14 MB |
| Asleep | 0.1 % | 25 MB |
| Standing about | 0.1 % | 25 MB |
| Dancing | 0.5 % | 25 MB |
| Reacting to a PC in use | 0.5 to 0.6 % | 26 MB |
| In a game with you (three of them measured) | 0.3 to 0.8 % | 26 MB |

<sub>Share of the whole processor, averaged over 40 to 45 seconds, on an Intel Core i5-13400F with 16 threads, version 0.4.0, and 0.4.1 for the first row. The graphics card wasn't measured. A slower PC will show more, and **Save power** in the settings brings it down.</sub>

**In a game they're gone.** When one fills the screen, also without a border, they disappear at once and stop drawing, listening and watching the mouse. All that's left is one short look a second at whether you're still playing. A reminder still rings, and you read it afterwards.

They move only as often as they need to: 12 pictures a second asleep, 20 standing about, and more only while something happens.

## Play with them

Stroke them, throw them, put them on a window, or shake them until they're dizzy.

<img src="media/mouse.webp" width="760" alt="Stroking, throwing, sitting on a window, peeking from the edges, holding on tight and getting dizzy">

## They notice what you do

Copy something and they catch it. Lean on backspace and they tell you it's okay. Caps Lock? THEY SHOUT TOO. Each of these can be switched off by itself.

<img src="media/pc.webp" width="760" alt="Reactions to copying, backspace, Caps Lock, the volume, a busy PC and a finished download">

## They dance

Play music in any app. On a call they hold up a sign, put on small headsets and don't make a sound.

<img src="media/music.webp" width="760" alt="Dancing, singing along, and being quiet on a call">

## Fourteen games

Basketball, football, bowling, fishing, tic-tac-toe, hide and seek behind your real windows, and more. Right-click either of them and choose **Play**.

<img src="media/games.webp" width="760" alt="Basketball, football, bowling, whack-a-monster, tic-tac-toe and fishing">

## They look after you

A glass of water after 50 minutes, a rest for your eyes, a focus timer, reminders, sticky notes that they hold up, and a flower for each habit that grows when you keep it.

<img src="media/help.webp" width="760" alt="Water, eye breaks, reminders, sticky notes, habits and focus time">

## They can be anybody

Monsters, cats, dogs, bears, bunnies, pandas, foxes, penguins, frogs, baby dinosaurs or ducks. Or design your own, with any colour, other ears, spots and stripes.

<img src="media/animals.webp" width="760" alt="Cats, dogs, pandas, penguins, baby dinosaurs and a design of your own">

## Install

1. [Download the installer](https://github.com/shitiz4553/chuck-and-holly/releases/latest/download/Chuck-and-Holly-Setup.exe) and open it. It doesn't need an administrator.
2. Windows may say it doesn't know the publisher, because the app isn't signed. Choose **More info**, then **Run anyway**. If you'd rather not, [build it yourself](#build-it).
3. Right-click Holly or Chuck for the menu. **Settings** shows everything they can do, with a small moving picture of each.

From 0.4.1 on they update by themselves: a new version is fetched quietly, and put in when you've been away for two minutes, never while something fills the screen. It has to be signed with our own key, or it isn't installed. You can switch that off in **Settings**, **What they do**. If you have 0.4.0, install the newest one once by hand. Your settings stay.

To remove them, uninstall **Chuck & Holly** in Windows' settings.

## What they know about you

An app that reacts to what you do has to notice things. This is what it looks at, and where in the code:

- **Keys** ([`feel.rs`](src/feel.rs)): copy, paste, undo, backspace, Caps Lock and the ones that take a screenshot, and that you're typing at all. Never what you write, and never what you copied.
- **Microphone** ([`ear.rs`](src/ear.rs)): **off until you switch it on.** Then it's only how loud and how high the sound is, to notice a laugh, a clap, humming or a sigh. No words, and no recording.
- **Music and calls** ([`senses.rs`](src/senses.rs)): how loud your speakers are, whether the song changed, and whether an app for calls is using the microphone.
- **Windows and files** ([`desk.rs`](src/desk.rs), [`senses.rs`](src/senses.rs)): where your windows are, which program is in front, and whether a new file is in Downloads. It doesn't open files.
- **The internet** ([`update.rs`](src/update.rs), [`sky.rs`](src/sky.rs)): used for two things. About once a day it reads a small file here on GitHub to see whether there's a new version. If you type in your town, its name and then its place on the map go to [Open-Meteo](https://open-meteo.com) for the weather. Switch updates off and leave the town empty, and it never goes online.

There's no account, no tracking and no ads. Your settings and their diary are two text files in `%LOCALAPPDATA%\ChuckAndHolly`.

## Build it

You need [Rust](https://rustup.rs) on Windows.

```
cargo run --release
cargo test
```

`./build.sh` in Git Bash makes the installer, with Python and [NSIS](https://nsis.sourceforge.io) (set `MAKENSIS` to where `makensis.exe` is). A copy you build yourself doesn't update itself. `./clips.sh` makes the moving pictures on this page out of the app's own drawings, with ffmpeg.

<details>
<summary>Releasing a version</summary>

1. Change the version in `Cargo.toml`, `Cargo.lock` and `app.rc`, push it, and push a tag like `v0.4.2`. GitHub tests it, builds it and puts it under Releases.
2. Try that installer.
3. `powershell -ExecutionPolicy Bypass -File sign.ps1 sign 0.4.2` writes `update.txt`. Push that, and installed copies get the new version within about a day.

The key for step 3 is never on GitHub, so somebody who gets in there can't send anything to people's PCs. `sign.ps1` says how to back it up. If it's lost, everybody has to update by hand once.

</details>

<details>
<summary>Where things are</summary>

| File | What's in it |
|---|---|
| `puppet.rs`, `act.rs` | How they're drawn, and how they stand and move in each mood |
| `life.rs` | What they do and when |
| `feel.rs`, `senses.rs`, `ear.rs`, `sky.rs` | What they notice |
| `play.rs`, `toys.rs` | The games, and everything that isn't alive |
| `home.rs`, `notes.rs` | The sofa, the baby, presents, sticky notes and habits |
| `panel.rs`, `guide.rs` | The settings, and the list of all they can do |
| `update.rs`, `web.rs`, `sign.ps1` | New versions, and the signature they need |
| `show.rs`, `desk.rs` | Their windows, the menu, and where your other windows are |
| `film.rs` | The moving pictures on this page |

</details>

Ideas, bugs and pull requests are welcome. A new animal, dance or game is a good place to start.

## Licence

[GPL-3.0](LICENSE). Use it, change it and share it. If you share a changed version, share its code too. [THIRD-PARTY.txt](THIRD-PARTY.txt) lists what others made. Weather data by [Open-Meteo.com](https://open-meteo.com), CC BY 4.0.

Chuck and Holly come from [Chuckhole](https://chuckhole.appweblabs.com), a hole in your screen that drops files onto your friends' desktops. They don't need it. Made by [AppWeb Labs](https://www.appweblabs.com).
