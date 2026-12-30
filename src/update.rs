//! Keeps them up to date, unless you switched that off. About once a day it reads update.txt in their public repository: which
//! version is the newest, how big its installer is and what its SHA-256 is. That text is signed with a key that isn't on GitHub.
//! Without the right signature nothing is downloaded and nothing is started, whoever put it there.
use crate::web;
use std::io::Read;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
use std::sync::{Mutex, Once, OnceLock};
use std::time::{Duration, Instant};
use windows::Win32::Security::Cryptography::*;

const REPO: &str = "/shitiz4553/chuck-and-holly";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The public half of the key. See sign.ps1 for the other one.
const KEY: &str = include_str!("../update.pub");
/// The first line of what's signed, so that nothing signed for something else counts here.
const TITLE: &str = "Chuck and Holly update";
const SETUP: &str = "Chuck-and-Holly-Setup.exe";
const MOST: usize = 20 << 20;
/// How often one version is tried. If it can't be installed, it doesn't go on for ever.
const TRIES: u32 = 3;

/// What to tell about it: 0 nothing yet, 1 it's the newest, 2 a new one waits, 3 no answer, 4 one that isn't from us, 5 not installed by the installer.
pub static STATE: AtomicI32 = AtomicI32::new(0);
static WANT: AtomicBool = AtomicBool::new(false);
static GAME: AtomicBool = AtomicBool::new(false);
static WAITS: AtomicBool = AtomicBool::new(false);
static NEXT: Mutex<Option<Latest>> = Mutex::new(None);
static THREAD: OnceLock<std::thread::Thread> = OnceLock::new();
static ON: Once = Once::new();

#[derive(Clone, PartialEq, Debug)]
struct Latest { version: String, size: usize, sha: String }

fn sha(b: &[u8]) -> Option<[u8; 32]> { let mut h = [0u8; 32]; unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut h) }.is_ok().then_some(h) }
fn hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }
fn bytes(t: &str) -> Option<Vec<u8>> { let t = t.trim(); if !t.is_ascii() || t.len() % 2 != 0 { return None } (0..t.len()).step_by(2).map(|i| u8::from_str_radix(&t[i..i + 2], 16).ok()).collect() }
/// Was exactly this signed with the private half of this key? ECDSA with P-256 and SHA-256, and Windows does the sums.
fn signed(text: &[u8], signature: &[u8], key: &str) -> bool {
    let (Some(key), Some(hash)) = (bytes(key).filter(|k| k.len() == 64), sha(text)) else { return false };
    if signature.len() != 64 { return false }
    let mut blob = vec![];
    blob.extend(BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes());
    blob.extend(32u32.to_le_bytes());
    blob.extend(key);
    unsafe {
        let mut k = BCRYPT_KEY_HANDLE::default();
        if BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, None, BCRYPT_ECCPUBLIC_BLOB, &mut k, &blob, 0).is_err() { return false }
        let ok = BCryptVerifySignature(k, None, &hash, signature, BCRYPT_FLAGS(0)).is_ok();
        let _ = BCryptDestroyKey(k);
        ok
    }
}
fn number(v: &str) -> Option<[u32; 3]> { let n = v.split('.').map(|p| if p.bytes().all(|b| b.is_ascii_digit()) { p.parse().ok() } else { None }).collect::<Option<Vec<u32>>>()?; n.try_into().ok() }
/// Compares numbers, so 0.4.10 is newer than 0.4.9.
fn newer(a: &str, b: &str) -> bool { matches!((number(a), number(b)), (Some(a), Some(b)) if a > b) }
/// The first line is the signature, and everything after it is what was signed. Only that counts.
fn read(file: &[u8], key: &str) -> Option<Latest> {
    let end = file.iter().position(|b| *b == b'\n')?;
    let sig = std::str::from_utf8(&file[..end]).ok()?.strip_prefix("signature=")?;
    let text = &file[end + 1..];
    if !signed(text, &bytes(sig)?, key) { return None }
    let text = std::str::from_utf8(text).ok()?;
    let mut lines = text.lines();
    if lines.next()? != TITLE { return None }
    let get = |n: &str| text.lines().find_map(|l| l.strip_prefix(n)?.strip_prefix('='));
    let l = Latest { version: get("version")?.into(), size: get("size")?.parse().ok()?, sha: get("sha256")?.to_ascii_lowercase() };
    (number(&l.version).is_some() && l.size <= MOST && l.sha.len() == 64).then_some(l)
}
fn whole(b: &[u8], l: &Latest) -> bool { b.len() == l.size && sha(b).is_some_and(|h| hex(&h) == l.sha) }

fn dir() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("ChuckAndHolly").join("update")) }
/// The installer puts its other half beside the app. A copy that you built yourself isn't replaced.
fn installed() -> bool {
    #[cfg(debug_assertions)]
    if test().is_some() { return true }
    !cfg!(debug_assertions) && !crate::desk::hidden_test() && std::env::current_exe().is_ok_and(|p| p.with_file_name("Uninstall.exe").exists())
}
/// For tests: a folder instead of the internet, and a key of its own in it. A released one doesn't know this.
#[cfg(debug_assertions)]
fn test() -> Option<PathBuf> { std::env::var_os("CH_UPDATE").map(PathBuf::from) }
fn key() -> String {
    #[cfg(debug_assertions)]
    if let Some(d) = test() { return std::fs::read_to_string(d.join("update.pub")).unwrap_or_default() }
    KEY.into()
}
fn news() -> Option<Vec<u8>> {
    #[cfg(debug_assertions)]
    if let Some(d) = test() { return std::fs::read(d.join("update.txt")).ok() }
    web::get("raw.githubusercontent.com", &format!("{REPO}/main/update.txt"), 4096).filter(|a| a.0 == 200).map(|a| a.1)
}
fn installer(v: &str) -> Option<Vec<u8>> {
    #[cfg(debug_assertions)]
    if let Some(d) = test() { return std::fs::read(d.join(SETUP)).ok() }
    web::get("github.com", &format!("{REPO}/releases/download/v{v}/{SETUP}"), MOST).filter(|a| a.0 == 200).map(|a| a.1)
}
fn tries(d: &Path, v: &str) -> u32 { std::fs::read_to_string(d.join("tries.txt")).ok().and_then(|t| t.trim().split_once(' ').filter(|t| t.0 == v)?.1.parse().ok()).unwrap_or(0) }

/// Looks, and gets the new one if there is one. It isn't started here.
fn look() -> i32 {
    let (Some(d), Some(n)) = (dir(), news()) else { return 3 };
    let Some(l) = read(&n, &key()) else { return 4 };
    // An old one, signed long ago, can't be put back.
    if !newer(&l.version, VERSION) { let _ = std::fs::remove_dir_all(d); return 1 }
    if tries(&d, &l.version) >= TRIES { return 3 }
    let at = d.join(SETUP);
    if !std::fs::read(&at).is_ok_and(|b| whole(&b, &l)) {
        let Some(b) = installer(&l.version) else { return 3 };
        if !whole(&b, &l) { return 4 }
        if std::fs::create_dir_all(&d).is_err() || std::fs::write(&at, b).is_err() { return 3 }
    }
    if let Ok(mut n) = NEXT.lock() { *n = Some(l) }
    WAITS.store(true, Relaxed);
    2
}
/// As you set it.
pub fn want(on: bool) {
    let was = WANT.swap(on, Relaxed);
    if !on { WAITS.store(false, Relaxed); STATE.store(0, Relaxed); return }
    if !installed() { STATE.store(5, Relaxed); return }
    ON.call_once(|| { let _ = std::thread::Builder::new().name("update".into()).stack_size(256 * 1024).spawn(run); });
    if !was { wake() }
}
fn wake() { if let Some(t) = THREAD.get() { t.unpark() } }
/// Nothing is asked and nothing is downloaded behind a game.
pub fn game(on: bool) { if GAME.swap(on, Relaxed) && !on { wake() } }
fn run() {
    let _ = THREAD.set(std::thread::current());
    // Not while everything else starts too.
    let mut next = Instant::now() + Duration::from_secs(if cfg!(debug_assertions) { 1 } else { 180 });
    loop {
        let left = next.saturating_duration_since(Instant::now());
        if GAME.load(Relaxed) || !WANT.load(Relaxed) { std::thread::park(); continue }
        if !left.is_zero() { std::thread::park_timeout(left); continue }
        let s = look();
        if WANT.load(Relaxed) { STATE.store(s, Relaxed) } else { WAITS.store(false, Relaxed) }
        // No answer: maybe there's no internet yet.
        next = Instant::now() + Duration::from_secs(if s == 3 { 3600 } else { 24 * 3600 });
    }
}
pub fn waits() -> bool { WAITS.load(Relaxed) }
/// Starts the installer, which closes them, puts the new ones in their place and lets them out again.
pub fn install() -> bool {
    WAITS.store(false, Relaxed);
    let (Some(d), Some(l)) = (dir(), NEXT.lock().ok().and_then(|n| n.clone())) else { return false };
    let at = d.join(SETUP);
    // Looked at again, and nobody can write to it between that and its start.
    let Ok(mut f) = std::fs::OpenOptions::new().read(true).share_mode(1).open(&at) else { return false };
    let mut b = vec![];
    if f.read_to_end(&mut b).is_err() || !whole(&b, &l) { return false }
    let n = tries(&d, &l.version) + 1;
    if n > TRIES || std::fs::write(d.join("tries.txt"), format!("{} {n}", l.version)).is_err() { return false }
    std::process::Command::new(&at).args(["/S", "/R"]).spawn().is_ok()
}
pub fn words() -> String {
    match STATE.load(Relaxed) {
        1 => format!("{VERSION} is the newest version"),
        2 => format!("{} comes when you take a break", NEXT.lock().ok().and_then(|n| n.as_ref().map(|l| l.version.clone())).unwrap_or_default()),
        3 => format!("{VERSION}. No answer, they’ll ask again"),
        4 => "One that isn’t from us was refused".into(),
        5 => format!("{VERSION}, a copy you built yourself"),
        _ => format!("{VERSION}. They look about once a day"),
    }
}
/// For tests: what's really there on the internet.
#[cfg(debug_assertions)]
pub fn probe(v: &str) -> String { let a = web::get("raw.githubusercontent.com", &format!("{REPO}/main/update.txt"), 4096); let b = installer(v); format!("update.txt {:?}, setup {v}: {:?} bytes {:?}", a.map(|a| (a.0, read(&a.1, KEY))), b.as_ref().map(Vec::len), b.and_then(|b| sha(&b)).map(|h| hex(&h))) }

#[cfg(test)]
mod tests {
    use super::*;
    /// A key only for tests, and what it signs, the way sign.ps1 does it.
    fn maker() -> (String, impl Fn(&str) -> Vec<u8>) {
        unsafe {
            let mut k = BCRYPT_KEY_HANDLE::default();
            assert!(BCryptGenerateKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, &mut k, 256, 0).is_ok() && BCryptFinalizeKeyPair(k, 0).is_ok());
            let (mut b, mut n) = ([0u8; 72], 0);
            assert!(BCryptExportKey(k, None, BCRYPT_ECCPUBLIC_BLOB, Some(&mut b), &mut n, 0).is_ok());
            (hex(&b[8..]), move |t: &str| { let (mut s, mut n) = ([0u8; 64], 0); assert!(BCryptSignHash(k, None, &sha(t.as_bytes()).unwrap(), Some(&mut s), &mut n, BCRYPT_FLAGS(0)).is_ok()); format!("signature={}\n{t}", hex(&s)).into_bytes() })
        }
    }
    fn text(v: &str) -> String { format!("{TITLE}\nversion={v}\nsize=3\nsha256={}\n", hex(&sha(b"abc").unwrap())) }
    #[test]
    fn only_what_we_signed_counts() {
        let ((key, sign), (_, other)) = (maker(), maker());
        let good = sign(&text("0.4.2"));
        let l = read(&good, &key).unwrap();
        assert!(l.version == "0.4.2" && whole(b"abc", &l) && !whole(b"abd", &l) && !whole(b"abcd", &l));
        assert_eq!(read(&other(&text("0.4.2")), &key), None, "somebody else's key");
        let mut bad = good.clone();
        let n = bad.len() - 5;
        bad[n] ^= 1;
        assert_eq!(read(&bad, &key), None, "changed afterwards");
        assert_eq!(read(text("0.4.2").as_bytes(), &key), None, "not signed at all");
        assert_eq!(read(&sign(&text("0.4.2").replace(TITLE, "Something else")), &key), None, "signed for something else");
        for t in ["0.4", "0.4.2.1", "../../x", "0.4.x", "+1.0.0", ""] { assert_eq!(read(&sign(&text(t)), &key), None, "{t}") }
        assert!(read(b"", &key).is_none() && read(b"signature=\n", &key).is_none() && read(&good, "").is_none());
    }
    #[test]
    fn versions_are_numbers() { assert!(newer("0.4.10", "0.4.9") && newer("1.0.0", "0.9.9") && !newer("0.4.1", "0.4.1") && !newer("0.4.0", "0.4.1") && !newer("x", "0.4.1")) }
    /// What's in the repository has to be right before anybody gets it.
    #[test]
    fn our_own_update_can_be_read() {
        assert!(bytes(KEY).is_some_and(|k| k.len() == 64), "update.pub");
        if let Ok(b) = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/update.txt")) { assert!(read(&b, KEY).is_some(), "update.txt isn't signed with the key in update.pub") }
    }
}
