//! Log4Shell (CVE-2021-44228) protection for old Minecraft versions.
//!
//! Versions before 1.18.1 ship log4j-core older than 2.17.1. Mojang published fixed logging
//! configs for them. kokomc adds the lookup-off flag for every affected version, and for versions
//! that have no logging config at all (1.7 to 1.11) it also downloads Mojang's fixed config.

use crate::meta::VersionJson;

/// A fixed logging config published by Mojang (the object id is its sha1).
pub struct FixedConfig {
    pub file: &'static str,
    pub url: &'static str,
    pub sha1: &'static str,
}

const CONFIG_1_7_TO_1_11: FixedConfig = FixedConfig {
    file: "log4j2_17-111.xml",
    url: "https://launcher.mojang.com/v1/objects/4bb89a97a66f350bc9f73b3ca8509632682aea2e/log4j2_17-111.xml",
    sha1: "4bb89a97a66f350bc9f73b3ca8509632682aea2e",
};
const CONFIG_1_12_TO_1_16: FixedConfig = FixedConfig {
    file: "log4j2_112-116.xml",
    url: "https://launcher.mojang.com/v1/objects/02937d122c86ce73319ef9975b58896fc1b491d1/log4j2_112-116.xml",
    sha1: "02937d122c86ce73319ef9975b58896fc1b491d1",
};

/// The fixed config for log4j versions where the lookup flag does nothing (before 2.10).
/// Mojang's stock configs for those versions print `%msg`; the fixed ones print `%msg{nolookups}`.
pub fn fixed_config(log4j: &str) -> Option<&'static FixedConfig> {
    let mut n = log4j
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u32>().unwrap_or(0));
    let minor = {
        n.next();
        n.next().unwrap_or(0)
    };
    match minor {
        0..=6 => Some(&CONFIG_1_7_TO_1_11),
        7..=9 => Some(&CONFIG_1_12_TO_1_16),
        _ => None,
    }
}

/// The `log4j-core` version of a version json, when it is older than 2.17.1.
pub fn vulnerable_log4j(v: &VersionJson) -> Option<String> {
    let lib = v
        .libraries
        .iter()
        .find(|l| l.name.starts_with("org.apache.logging.log4j:log4j-core:"))?;
    let ver = lib.name.rsplit(':').next()?.to_string();
    is_older_than_2_17_1(&ver).then_some(ver)
}

/// Compare `major.minor.patch` numerically; "2.0-beta9" counts as 2.0.0.
pub fn is_older_than_2_17_1(ver: &str) -> bool {
    let mut n = ver
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u32>().unwrap_or(0));
    let (a, b, c) = (
        n.next().unwrap_or(0),
        n.next().unwrap_or(0),
        n.next().unwrap_or(0),
    );
    (a, b, c) < (2, 17, 1)
}

/// The lookup-off flag. It works from log4j 2.10 on; older log4j needs the fixed config instead.
pub fn flags(log4j: &str) -> Vec<String> {
    let mut v = vec!["-Dlog4j2.formatMsgNoLookups=true".to_string()];
    // Defence in depth for 2.0 to 2.9 where the flag does nothing.
    if !is_at_least_2_10(log4j) {
        v.push("-Dlog4j.formatMsgNoLookups=true".to_string());
    }
    v
}

fn is_at_least_2_10(ver: &str) -> bool {
    let mut n = ver
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u32>().unwrap_or(0));
    (n.next().unwrap_or(0), n.next().unwrap_or(0)) >= (2, 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(is_older_than_2_17_1("2.0-beta9"));
        assert!(is_older_than_2_17_1("2.8.1"));
        assert!(is_older_than_2_17_1("2.14.1"));
        assert!(is_older_than_2_17_1("2.17.0"));
        assert!(!is_older_than_2_17_1("2.17.1"));
        assert!(!is_older_than_2_17_1("2.19.0"));
        assert!(!is_older_than_2_17_1("3.0.0"));
    }

    #[test]
    fn config_by_version() {
        assert_eq!(fixed_config("2.0-beta9").unwrap().file, "log4j2_17-111.xml");
        assert_eq!(fixed_config("2.8.1").unwrap().file, "log4j2_112-116.xml");
        assert!(fixed_config("2.14.1").is_none());
    }

    #[test]
    fn flags_by_version() {
        assert_eq!(flags("2.14.1"), vec!["-Dlog4j2.formatMsgNoLookups=true"]);
        assert_eq!(flags("2.0-beta9").len(), 2);
    }

    #[test]
    fn finds_the_library() {
        let j = r#"{"id":"x","libraries":[{"name":"org.apache.logging.log4j:log4j-core:2.8.1"}]}"#;
        let v = VersionJson::parse(j).unwrap();
        assert_eq!(vulnerable_log4j(&v).as_deref(), Some("2.8.1"));
        let j = r#"{"id":"x","libraries":[{"name":"org.apache.logging.log4j:log4j-core:2.19.0"}]}"#;
        assert_eq!(vulnerable_log4j(&VersionJson::parse(j).unwrap()), None);
    }
}
