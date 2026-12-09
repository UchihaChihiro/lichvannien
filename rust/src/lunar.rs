//! Âm lịch Việt Nam (múi giờ UTC+7), thuật toán Hồ Ngọc Đức.
use std::f64::consts::PI;
const TZ: f64 = 7.0;
const DAY_MS: i64 = 86_400_000;
const UNIX_JD: i32 = 2_440_588; // JD của 1970-01-01
const MONTHS: [&str; 12] = ["Giêng", "Hai", "Ba", "Tư", "Năm", "Sáu", "Bảy", "Tám", "Chín", "Mười", "Một", "Chạp"];
const CAN: [&str; 10] = ["Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý"];
const CHI: [&str; 12] = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lunar { pub day: i32, pub month: i32, pub year: i32, pub leap: bool }

pub fn jd_from_date(dd: i32, mm: i32, yy: i32) -> i32 {
    let a = (14 - mm) / 12;
    let y = yy + 4800 - a;
    let m = mm + 12 * a - 3;
    let jd = dd + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045;
    if jd < 2_299_161 { dd + (153 * m + 2) / 5 + 365 * y + y / 4 - 32083 } else { jd }
}

pub fn jd_to_date(jd: i32) -> (i32, i32, i32) {
    let (b, c) = if jd > 2_299_160 {
        let a = jd + 32044;
        let b = (4 * a + 3) / 146_097;
        (b, a - b * 146_097 / 4)
    } else { (0, jd + 32083) };
    let d = (4 * c + 3) / 1461;
    let e = c - 1461 * d / 4;
    let m = (5 * e + 2) / 153;
    (e - (153 * m + 2) / 5 + 1, m + 3 - 12 * (m / 10), b * 100 + d - 4800 + m / 10)
}

fn new_moon(k: i32) -> f64 {
    let kf = k as f64;
    let t = kf / 1236.85;
    let (t2, t3) = (t * t, t * t * t);
    let dr = PI / 180.0;
    let mut jd1 = 2415020.75933 + 29.53058868 * kf + 0.0001178 * t2 - 0.000000155 * t3;
    jd1 += 0.00033 * ((166.56 + 132.87 * t - 0.009173 * t2) * dr).sin();
    let m = 359.2242 + 29.10535608 * kf - 0.0000333 * t2 - 0.00000347 * t3;
    let mp = 306.0253 + 385.81691806 * kf + 0.0107306 * t2 + 0.00001236 * t3;
    let f = 21.2964 + 390.67050646 * kf - 0.0016528 * t2 - 0.00000239 * t3;
    let mut c1 = (0.1734 - 0.000393 * t) * (m * dr).sin() + 0.0021 * (2.0 * dr * m).sin();
    c1 += -0.4068 * (mp * dr).sin() + 0.0161 * (dr * 2.0 * mp).sin() - 0.0004 * (dr * 3.0 * mp).sin();
    c1 += 0.0104 * (dr * 2.0 * f).sin() - 0.0051 * (dr * (m + mp)).sin();
    c1 += -0.0074 * (dr * (m - mp)).sin() + 0.0004 * (dr * (2.0 * f + m)).sin();
    c1 += -0.0004 * (dr * (2.0 * f - m)).sin() - 0.0006 * (dr * (2.0 * f + mp)).sin();
    c1 += 0.0010 * (dr * (2.0 * f - mp)).sin() + 0.0005 * (dr * (2.0 * mp + m)).sin();
    let dt = if t < -11.0 {
        0.001 + 0.000839 * t + 0.0002261 * t2 - 0.00000845 * t3 - 0.000000081 * t * t3
    } else { -0.000278 + 0.000265 * t + 0.000262 * t2 };
    jd1 + c1 - dt
}

fn sun_longitude(jdn: f64) -> f64 {
    let t = (jdn - 2451545.0) / 36525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.52910 + 35999.05030 * t - 0.0001559 * t2 - 0.00000048 * t * t2;
    let l0 = 280.46645 + 36000.76983 * t + 0.0003032 * t2;
    let mut dl = (1.914600 - 0.004817 * t - 0.000014 * t2) * (dr * m).sin();
    dl += (0.019993 - 0.000101 * t) * (dr * 2.0 * m).sin() + 0.000290 * (dr * 3.0 * m).sin();
    let l = (l0 + dl) * dr;
    l - PI * 2.0 * (l / (PI * 2.0)).floor()
}

fn sun_term(day: i32) -> i32 { (sun_longitude(day as f64 - 0.5 - TZ / 24.0) / PI * 6.0).floor() as i32 }
fn new_moon_day(k: i32) -> i32 { (new_moon(k) + 0.5 + TZ / 24.0).floor() as i32 }

fn month11(yy: i32) -> i32 {
    let off = jd_from_date(31, 12, yy) - 2_415_021;
    let k = (off as f64 / 29.530588853).floor() as i32;
    let nm = new_moon_day(k);
    if sun_term(nm) >= 9 { new_moon_day(k - 1) } else { nm }
}

fn leap_offset(a11: i32) -> i32 {
    let k = ((a11 as f64 - 2415021.076998695) / 29.530588853 + 0.5).floor() as i32;
    let mut i = 1;
    let mut arc = sun_term(new_moon_day(k + i));
    loop {
        let last = arc;
        i += 1;
        arc = sun_term(new_moon_day(k + i));
        if !(arc != last && i < 14) { break; }
    }
    i - 1
}

pub fn solar_to_lunar(jd: i32) -> Lunar {
    let (_, _, yy) = jd_to_date(jd);
    let k = ((jd as f64 - 2415021.076998695) / 29.530588853).floor() as i32;
    let mut start = new_moon_day(k + 1);
    if start > jd { start = new_moon_day(k); }
    let mut a11 = month11(yy);
    let mut b11 = a11;
    let mut year;
    if a11 >= start { year = yy; a11 = month11(yy - 1); } else { year = yy + 1; b11 = month11(yy + 1); }
    let day = jd - start + 1;
    let diff = (start - a11) / 29;
    let (mut month, mut leap) = (diff + 11, false);
    if b11 - a11 > 365 {
        let lo = leap_offset(a11);
        if diff >= lo { month = diff + 10; if diff == lo { leap = true; } }
    }
    if month > 12 { month -= 12; }
    if month >= 11 && diff < 4 { year -= 1; }
    Lunar { day, month, year, leap }
}

pub fn month_name(m: i32) -> &'static str { MONTHS[((m - 1).rem_euclid(12)) as usize] }
pub fn can_chi_year(y: i32) -> String { format!("{} {}", CAN[((y + 6).rem_euclid(10)) as usize], CHI[((y + 8).rem_euclid(12)) as usize]) }
pub fn can_chi_day(jd: i32) -> String { format!("{} {}", CAN[((jd + 9).rem_euclid(10)) as usize], CHI[((jd + 1).rem_euclid(12)) as usize]) }

pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}
pub fn jd_of_ms(ms: i64) -> i32 { UNIX_JD + (ms + 7 * 3_600_000).div_euclid(DAY_MS) as i32 }
pub fn today_jd() -> i32 { jd_of_ms(now_ms()) }

/// Thời điểm (epoch ms) 07:00 giờ VN của ngày mùng 1/rằm kế tiếp, lớn hơn `from_ms`.
pub fn next_reminder(from_ms: i64) -> i64 {
    let d0 = (from_ms + 7 * 3_600_000).div_euclid(DAY_MS);
    for d in d0..d0 + 45 {
        let at = d * DAY_MS; // 00:00 UTC == 07:00 UTC+7
        if at <= from_ms { continue; }
        let l = solar_to_lunar(UNIX_JD + d as i32);
        if l.day == 1 || l.day == 15 { return at; }
    }
    0
}

/// "tiêu đề\nnội dung" cho thông báo tại thời điểm `at_ms`.
pub fn reminder_text(at_ms: i64) -> String {
    let jd = jd_of_ms(at_ms);
    let l = solar_to_lunar(jd);
    let (dd, mm, yy) = jd_to_date(jd);
    let nhuan = if l.leap { " nhuận" } else { "" };
    let title = if l.day == 1 { format!("Mùng 1 tháng {}{}", month_name(l.month), nhuan) } else { format!("Rằm tháng {}{}", month_name(l.month), nhuan) };
    format!("{}\nHôm nay {:02}/{:02}/{} dương lịch · năm {}. Chúc bạn một ngày an lành.", title, dd, mm, yy, can_chi_year(l.year))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lu(d: i32, m: i32, y: i32) -> Lunar { solar_to_lunar(jd_from_date(d, m, y)) }
    #[test]
    fn known_dates() {
        assert_eq!(lu(17, 2, 2026), Lunar { day: 1, month: 1, year: 2026, leap: false }); // Tết Bính Ngọ
        assert_eq!(lu(29, 1, 2025), Lunar { day: 1, month: 1, year: 2025, leap: false }); // Tết Ất Tỵ
        assert_eq!(lu(22, 1, 2023), Lunar { day: 1, month: 1, year: 2023, leap: false });
        assert_eq!(lu(22, 3, 2023), Lunar { day: 1, month: 2, year: 2023, leap: true }); // nhuận 2
        assert_eq!(lu(3, 3, 2026), Lunar { day: 15, month: 1, year: 2026, leap: false }); // Rằm tháng Giêng
        assert_eq!(can_chi_year(2026), "Bính Ngọ");
        assert_eq!(can_chi_day(jd_from_date(1, 1, 2000)), "Mậu Ngọ");
    }
    #[test]
    fn reminder() {
        let from = (jd_from_date(1, 12, 2026) - UNIX_JD) as i64 * DAY_MS; // 1/12/2026
        let at = next_reminder(from);
        let l = solar_to_lunar(jd_of_ms(at));
        assert!(l.day == 1 || l.day == 15);
        println!("{}", reminder_text(at));
    }
}
