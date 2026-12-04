//! Suggest a max heap size from total RAM and how modded the instance is.

/// Total system memory in MiB, from /proc/meminfo. None where that does not
/// exist (Windows, macOS) or cannot be read.
pub fn total_ram_mb() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let kb: u64 = text
        .lines()
        .find(|l| l.starts_with("MemTotal:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()?;
    Some(kb / 1024)
}

/// Suggested max heap in MiB.
///
/// Vanilla is fine at 2 GiB. Each mod adds weight; a big pack can want 8 GiB
/// or more. Never suggest more than half of RAM, never less than 1 GiB, and
/// cap at 16 GiB because giant heaps mostly buy GC pauses.
pub fn suggest_mem_mb(total_ram_mb: Option<u64>, mod_count: usize) -> u64 {
    let want = 2048 + (mod_count as u64) * 24;
    let half_ram = total_ram_mb.map_or(16384, |r| r / 2);
    want.clamp(1024, half_ram.clamp(1024, 16384))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_gets_2gib() {
        assert_eq!(suggest_mem_mb(Some(32768), 0), 2048);
    }

    #[test]
    fn mods_raise_the_cap_slowly() {
        assert_eq!(suggest_mem_mb(Some(32768), 100), 2048 + 2400);
    }

    #[test]
    fn never_more_than_half_of_ram() {
        assert_eq!(suggest_mem_mb(Some(4096), 500), 2048);
        assert_eq!(suggest_mem_mb(Some(8192), 500), 4096);
    }

    #[test]
    fn unknown_ram_caps_at_16gib() {
        assert_eq!(suggest_mem_mb(None, 100000), 16384);
    }
}
