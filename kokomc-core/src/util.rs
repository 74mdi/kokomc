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
}
