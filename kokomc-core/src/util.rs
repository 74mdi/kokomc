//! Small helpers shared by modules.

/// Percent-encode for a URL query value or a form body.
pub fn urlenc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// One decimal place, and none when the value is whole: 12.5, 12, 1.2.
pub fn one_dp(v: f64) -> String {
    let tenths = (v * 10.0).round() / 10.0;
    if (tenths - tenths.round()).abs() < 1e-9 {
        format!("{}", tenths.round() as u64)
    } else {
        format!("{tenths:.1}")
    }
}

/// Bytes in decimal megabytes with one decimal, as the window writes them everywhere else:
/// "169.1 MB". The download line used binary megabytes, so one download read smaller there
/// than on the instance page.
pub fn mb(bytes: u64) -> String {
    format!("{} MB", one_dp(bytes as f64 / 1_000_000.0))
}

/// "1 mod", "3 mods": a count with its noun, so no sentence has to carry "(s)".
/// Pass both forms when the plural is not just an "s".
pub fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::count;

    #[test]
    fn a_count_carries_its_noun() {
        assert_eq!(count(0, "mod", "mods"), "0 mods");
        assert_eq!(count(1, "mod", "mods"), "1 mod");
        assert_eq!(count(2, "mod", "mods"), "2 mods");
        assert_eq!(count(1, "pack", "packs"), "1 pack");
        assert_eq!(
            count(12, "private item", "private items"),
            "12 private items"
        );
        assert_eq!(count(1, "old backup", "old backups"), "1 old backup");
    }

    #[test]
    fn megabytes_read_the_same_everywhere() {
        assert_eq!(super::one_dp(12.0), "12");
        assert_eq!(super::one_dp(12.5), "12.5");
        assert_eq!(super::one_dp(1.25), "1.3");
        assert_eq!(super::mb(0), "0 MB");
        assert_eq!(super::mb(169_100_000), "169.1 MB");
        assert_eq!(super::mb(380_000_000), "380 MB");
    }
}
