//! Days: which one it is, what's special about it, and how long until another.
use windows::Win32::System::SystemInformation::GetLocalTime;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Now { pub y: i32, pub m: i32, pub d: i32, pub hour: i32, pub min: i32, pub week: i32 }
pub fn now() -> Now { let t = unsafe { GetLocalTime() }; Now { y: t.wYear as i32, m: t.wMonth as i32, d: t.wDay as i32, hour: t.wHour as i32, min: t.wMinute as i32, week: t.wDayOfWeek as i32 } }
/// A number for a day, one more for the next.
pub fn count(y: i32, m: i32, d: i32) -> i32 { let y = if m <= 2 { y - 1 } else { y }; let e = y.div_euclid(400); let u = y - e * 400; let n = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1; e * 146097 + u * 365 + u / 4 - u / 100 + n }
pub fn long(m: i32, y: i32) -> i32 { match m { 2 => if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 } }

/// Day, month and maybe a year, as people write them here: 24.12., 24/12/2027 or 2027-12-24.
pub fn day(t: &str, now: Now) -> Option<(i32, i32, i32)> {
    let n: Vec<i32> = t.split(|c: char| !c.is_ascii_digit()).filter(|v| !v.is_empty()).map(|v| v.parse().unwrap_or(0)).collect();
    let (d, m, y) = match n[..] { [y, m, d] if y > 31 => (d, m, y), [d, m, y] => (d, m, if y < 100 { y + 2000 } else { y }), [d, m] => (d, m, if (m, d) < (now.m, now.d) { now.y + 1 } else { now.y }), _ => return None };
    ((1..=12).contains(&m) && d >= 1 && d <= long(m, y) && (2000..3000).contains(&y)).then_some((y, m, d))
}
/// "17:30", "5 pm" or "in 20" minutes: when that is next, as year, month, day, hour and minute in one number.
pub fn when(t: &str, now: Now) -> Option<i64> {
    let low = t.trim().to_ascii_lowercase();
    let n: Vec<i32> = low.split(|c: char| !c.is_ascii_digit()).filter(|v| !v.is_empty()).filter_map(|v| v.parse().ok()).collect();
    let mut at = if low.starts_with("in") { let k = *n.first()?; now.hour * 60 + now.min + if low.contains('h') { k.checked_mul(60)? } else { k } } else {
        let (mut h, m) = (*n.first()?, n.get(1).copied().unwrap_or(0));
        if low.contains("pm") && h < 12 { h += 12 } else if low.contains("am") && h == 12 { h = 0 }
        if h > 23 || m > 59 { return None }
        let v = h * 60 + m;
        if v <= now.hour * 60 + now.min { v + 1440 } else { v }
    };
    if !(0..=1440 * 7).contains(&at) { return None }
    let (mut y, mut m, mut d) = (now.y, now.m, now.d);
    while at >= 1440 { at -= 1440; d += 1; if d > long(m, y) { d = 1; m += 1; if m > 12 { m = 1; y += 1 } } }
    Some(stamp(Now { y, m, d, hour: at / 60, min: at % 60, week: 0 }))
}
pub fn stamp(n: Now) -> i64 { ((n.y as i64 * 100 + n.m as i64) * 100 + n.d as i64) * 10000 + (n.hour * 100 + n.min) as i64 }
/// How long until that day, and what it's called: "12 days until Goa!"
pub fn until(name: &str, to: (i32, i32, i32), now: Now) -> Option<String> {
    let n = count(to.0, to.1, to.2) - count(now.y, now.m, now.d);
    let name = if name.trim().is_empty() { "the big day" } else { name.trim() };
    match n { 0 => Some(format!("Today: {name}!")), 1 => Some(format!("1 day until {name}!")), 2.. => Some(format!("{n} days until {name}!")), _ => None }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fest { Birthday, NewYear, Valentine, Halloween, Christmas }
pub fn fest(n: Now, birthday: i32) -> Option<Fest> {
    if birthday > 0 && birthday == n.m * 100 + n.d { return Some(Fest::Birthday) }
    match (n.m, n.d) { (12, 31) | (1, 1) => Some(Fest::NewYear), (2, 14) => Some(Fest::Valentine), (10, 25..=31) => Some(Fest::Halloween), (12, 18..=26) => Some(Fest::Christmas), _ => None }
}
#[cfg(test)]
mod tests {
    use super::*;
    const T: Now = Now { y: 2026, m: 12, d: 30, hour: 14, min: 20, week: 3 };
    #[test]
    fn days_are_counted() { assert_eq!(count(2027, 1, 1) - count(2026, 12, 30), 2); assert_eq!(count(2028, 3, 1) - count(2028, 2, 28), 2); assert_eq!(until("Goa", (2027, 1, 11), T).as_deref(), Some("12 days until Goa!")); assert_eq!(until("Goa", (2026, 12, 29), T), None) }
    #[test]
    fn days_are_read() { assert_eq!(day("24/12/2027", T), Some((2027, 12, 24))); assert_eq!(day("5.1.", T), Some((2027, 1, 5))); assert_eq!(day("2027-02-28", T), Some((2027, 2, 28))); assert_eq!(day("30.2.2027", T), None); assert_eq!(day("soon", T), None) }
    #[test]
    fn times_are_read() { assert_eq!(when("17:30", T), Some(202612301730)); assert_eq!(when("5 pm", T), Some(202612301700)); assert_eq!(when("9:05", T), Some(202612310905)); assert_eq!(when("in 20", T), Some(202612301440)); assert_eq!(when("in 40 h", T), Some(202701010620)); assert_eq!(when("25:00", T), None); assert_eq!(when("", T), None); assert_eq!(when("in 99999999 h", T), None) }
}
