//! Mojang's allow/disallow rules, used on libraries and on launch arguments.

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    Allow,
    Disallow,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct OsRule {
    pub name: Option<String>,
    pub arch: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rule {
    pub action: RuleAction,
    #[serde(default)]
    pub os: Option<OsRule>,
    #[serde(default)]
    pub features: Option<HashMap<String, bool>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Linux,
    Windows,
    Osx,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(target_os = "windows") {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::Osx
        } else {
            Os::Linux
        }
    }
    /// The name Mojang uses in rules and natives maps.
    pub fn mojang_name(self) -> &'static str {
        match self {
            Os::Linux => "linux",
            Os::Windows => "windows",
            Os::Osx => "osx",
        }
    }
}

/// Where the rules are evaluated: operating system, CPU and launch features.
#[derive(Debug, Clone)]
pub struct Env {
    pub os: Os,
    /// "x86_64", "aarch64", "x86". Mojang's "x86" rule means 32-bit.
    pub arch: String,
    pub features: HashMap<String, bool>,
}

impl Env {
    pub fn current() -> Env {
        Env {
            os: Os::current(),
            arch: std::env::consts::ARCH.to_string(),
            features: HashMap::new(),
        }
    }

    pub fn with_feature(mut self, name: &str, on: bool) -> Env {
        self.features.insert(name.to_string(), on);
        self
    }

    fn feature(&self, name: &str) -> bool {
        self.features.get(name).copied().unwrap_or(false)
    }

    fn os_matches(&self, rule: &OsRule) -> bool {
        if let Some(name) = &rule.name {
            if name != self.os.mojang_name() {
                return false;
            }
        }
        if let Some(arch) = &rule.arch {
            // Only "x86" shows up in real manifests, and it means a 32-bit x86 host.
            let host_is_x86 = self.arch == "x86";
            if (arch == "x86") != host_is_x86 {
                return false;
            }
        }
        true
    }

    /// No rules means allowed. Otherwise the last matching rule decides, and no match means disallowed.
    pub fn allows(&self, rules: &[Rule]) -> bool {
        if rules.is_empty() {
            return true;
        }
        let mut allowed = false;
        for r in rules {
            let os_ok = r.os.as_ref().is_none_or(|o| self.os_matches(o));
            let feat_ok = r
                .features
                .as_ref()
                .is_none_or(|f| f.iter().all(|(k, v)| self.feature(k) == *v));
            if os_ok && feat_ok {
                allowed = r.action == RuleAction::Allow;
            }
        }
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(s: &str) -> Vec<Rule> {
        serde_json::from_str(s).unwrap_or_default()
    }

    fn env(os: Os) -> Env {
        Env {
            os,
            arch: "x86_64".into(),
            features: HashMap::new(),
        }
    }

    #[test]
    fn empty_allows() {
        assert!(env(Os::Linux).allows(&[]));
    }

    #[test]
    fn osx_only_rule() {
        let r = rules(r#"[{"action":"allow","os":{"name":"osx"}}]"#);
        assert!(env(Os::Osx).allows(&r));
        assert!(!env(Os::Linux).allows(&r));
    }

    #[test]
    fn allow_all_but_windows() {
        let r = rules(r#"[{"action":"allow"},{"action":"disallow","os":{"name":"windows"}}]"#);
        assert!(env(Os::Linux).allows(&r));
        assert!(!env(Os::Windows).allows(&r));
    }

    #[test]
    fn feature_rule_defaults_off() {
        let r = rules(r#"[{"action":"allow","features":{"is_demo_user":true}}]"#);
        assert!(!env(Os::Linux).allows(&r));
        assert!(env(Os::Linux).with_feature("is_demo_user", true).allows(&r));
    }

    #[test]
    fn x86_arch_rule_does_not_match_64_bit() {
        let r = rules(r#"[{"action":"allow","os":{"name":"windows","arch":"x86"}}]"#);
        assert!(!env(Os::Windows).allows(&r));
        let mut e = env(Os::Windows);
        e.arch = "x86".into();
        assert!(e.allows(&r));
    }
}
