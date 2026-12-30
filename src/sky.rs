//! The weather outside, only if you told them your town. Then the town's name goes to Open-Meteo, a free weather service, and nothing else does.
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Duration;

/// 0 is not known, 1 sun, 2 clouds, 3 rain, 4 snow, 5 a thunderstorm. Then how warm it is.
pub static SKY: AtomicI32 = AtomicI32::new(0);
pub static WARM: AtomicI32 = AtomicI32::new(0);
/// What to tell about it in the settings: 0 nothing, 1 asking, 2 fine, 3 no such town, 4 no answer.
pub static STATE: AtomicI32 = AtomicI32::new(0);
static TOWN: Mutex<String> = Mutex::new(String::new());
static NEW: AtomicU32 = AtomicU32::new(0);
static THREAD: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();
static ON: std::sync::Once = std::sync::Once::new();

pub fn kind(code: i32) -> i32 { match code { 0 | 1 => 1, 2 | 3 | 45 | 48 => 2, 51..=67 | 80..=82 => 3, 71..=77 | 85 | 86 => 4, 95..=99 => 5, _ => 0 } }
/// The number after this name, in an answer that's always built the same way.
fn number(t: &str, name: &str) -> Option<f64> { let i = t.find(&format!("\"{name}\":"))? + name.len() + 3; let r = &t[i..]; r[..r.find([',', '}', ']'])?].trim().parse().ok() }
fn encoded(t: &str) -> String { t.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn get(host: &str, path: &str) -> Option<String> { String::from_utf8(crate::web::get(host, path, 64_000)?.1).ok() }
/// Another town, or none.
pub fn town(t: &str) {
    let t = t.trim();
    if let Ok(mut now) = TOWN.lock() { if *now == t { return } *now = t.into() }
    SKY.store(0, Relaxed);
    STATE.store(if t.is_empty() { 0 } else { 1 }, Relaxed);
    NEW.fetch_add(1, Relaxed);
    if let Some(t) = THREAD.get() { t.unpark() }
    if t.is_empty() || crate::desk::hidden_test() { return }
    ON.call_once(|| { let _ = std::thread::Builder::new().name("sky".into()).spawn(run); });
}
fn run() {
    let _ = THREAD.set(std::thread::current());
    let mut at: Option<(u32, f64, f64)> = None;
    loop {
        let n = NEW.load(Relaxed);
        // Until you've finished writing it.
        std::thread::sleep(Duration::from_secs(3));
        if NEW.load(Relaxed) != n { continue }
        let t = TOWN.lock().map(|t| t.clone()).unwrap_or_default();
        let mut wait = 45 * 60;
        if !t.is_empty() {
            if at.is_none_or(|a| a.0 != n) {
                at = None;
                match get("geocoding-api.open-meteo.com", &format!("/v1/search?count=1&format=json&name={}", encoded(&t))) {
                    Some(a) => match (number(&a, "latitude"), number(&a, "longitude")) { (Some(x), Some(y)) => at = Some((n, x, y)), _ => { STATE.store(3, Relaxed); wait = 24 * 3600 } },
                    None => { STATE.store(4, Relaxed); wait = 300 }
                }
            }
            if let Some((_, x, y)) = at {
                match get("api.open-meteo.com", &format!("/v1/forecast?latitude={x}&longitude={y}&current=temperature_2m,weather_code")).as_deref().and_then(|a| a.find("\"current\":").map(|i| a[i..].to_string())).and_then(|a| Some((number(&a, "weather_code")?, number(&a, "temperature_2m")?))) {
                    Some((c, w)) => { WARM.store(w.round() as i32, Relaxed); SKY.store(kind(c as i32), Relaxed); STATE.store(2, Relaxed) }
                    None => { STATE.store(4, Relaxed); wait = 300 }
                }
            }
        }
        let until = std::time::Instant::now() + Duration::from_secs(wait);
        while NEW.load(Relaxed) == n { let left = until.saturating_duration_since(std::time::Instant::now()); if left.is_zero() { break } std::thread::park_timeout(left) }
    }
}
/// For tests: asks once.
#[cfg(debug_assertions)]
pub fn ask(t: &str) -> String { let a = get("geocoding-api.open-meteo.com", &format!("/v1/search?count=1&format=json&name={}", encoded(t))).unwrap_or("no answer".into()); let (x, y) = (number(&a, "latitude"), number(&a, "longitude")); let b = get("api.open-meteo.com", &format!("/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code", x.unwrap_or(0.0), y.unwrap_or(0.0))).unwrap_or("no answer".into()); let c = b.find("\"current\":").map_or("", |i| &b[i..]); format!("{x:?} {y:?} code {:?} warm {:?}", number(c, "weather_code"), number(c, "temperature_2m")) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn answers_are_read() {
        let a = r#"{"latitude":19.12,"longitude":72.87,"current_units":{"weather_code":"wmo code"},"current":{"time":"2026-12-30T10:00","temperature_2m":27.4,"weather_code":61}}"#;
        let c = &a[a.find("\"current\":").unwrap()..];
        assert_eq!((number(a, "latitude"), number(c, "temperature_2m"), number(c, "weather_code")), (Some(19.12), Some(27.4), Some(61.0)));
        assert_eq!((kind(61), kind(0), kind(75), kind(95), kind(3)), (3, 1, 4, 5, 2));
        assert_eq!(encoded("São Paulo"), "S%C3%A3o%20Paulo");
    }
}
