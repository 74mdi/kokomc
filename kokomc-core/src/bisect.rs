//! Interactive mod bisection: find which jar breaks a launch by testing halves.
//!
//! `start` disables half the mods (renamed to `.jar.kokooff`) and asks the
//! user to launch. `good` (launch worked) keeps the disabled half as suspects,
//! `bad` keeps the enabled half. The remaining suspects are split again until
//! one jar is left. `stop` re-enables everything and forgets the state.

use crate::{instance::Instance, CoreError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const STATE: &str = "bisect.json";
const OFF: &str = "kokooff";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bisect {
    /// Jars that may still be the culprit (file names only).
    pub suspects: Vec<String>,
    /// Jars enabled for the current round.
    pub enabled: Vec<String>,
    pub round: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// A round is set up; launch the game now.
    Launched {
        round: u32,
        suspects: usize,
        enabled: usize,
    },
    /// One suspect remains: the culprit.
    Found(String),
}

fn state_path(inst: &Instance) -> PathBuf {
    inst.dir.join(STATE)
}

fn jars(inst: &Instance) -> Vec<String> {
    let mut out: Vec<String> = fs::read_dir(inst.mods_dir())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".jar"))
        .collect();
    out.sort();
    out
}

fn set_enabled(inst: &Instance, names: &[String], enabled: bool) -> Result<(), CoreError> {
    for n in names {
        let on = inst.mods_dir().join(n.as_str());
        let off = inst.mods_dir().join(format!("{n}.{OFF}"));
        if enabled && off.is_file() {
            fs::rename(&off, &on)?;
        } else if !enabled && on.is_file() {
            fs::rename(&on, &off)?;
        }
    }
    Ok(())
}

impl Bisect {
    pub fn load(inst: &Instance) -> Result<Option<Bisect>, CoreError> {
        let p = state_path(inst);
        if !p.is_file() {
            return Ok(None);
        }
        let text = fs::read_to_string(&p)?;
        serde_json::from_str(&text)
            .map(Some)
            .map_err(|e| CoreError::Config(e.to_string()))
    }

    fn save(&self, inst: &Instance) -> Result<(), CoreError> {
        let text =
            serde_json::to_string_pretty(self).map_err(|e| CoreError::Config(e.to_string()))?;
        fs::write(state_path(inst), text)?;
        Ok(())
    }

    /// Enable the first half of the suspects, disable the rest.
    fn deal(&mut self, inst: &Instance) -> Result<Outcome, CoreError> {
        self.round += 1;
        if self.suspects.len() == 1 {
            let culprit = self.suspects[0].clone();
            self.enabled = Vec::new();
            self.save(inst)?;
            return Ok(Outcome::Found(culprit));
        }
        let half = self.suspects.len().div_ceil(2);
        self.enabled = self.suspects[..half].to_vec();
        let rest = self.suspects[half..].to_vec();
        set_enabled(inst, &self.enabled, true)?;
        set_enabled(inst, &rest, false)?;
        self.save(inst)?;
        Ok(Outcome::Launched {
            round: self.round,
            suspects: self.suspects.len(),
            enabled: self.enabled.len(),
        })
    }

    /// Begin a bisection over every mod jar in the instance.
    pub fn start(inst: &Instance) -> Result<Outcome, CoreError> {
        let mut b = Bisect {
            suspects: jars(inst),
            enabled: Vec::new(),
            round: 0,
        };
        if b.suspects.is_empty() {
            return Err(CoreError::Invalid("no mod jars to bisect".into()));
        }
        b.deal(inst)
    }

    /// The last launch worked, so the culprit is among the disabled jars.
    pub fn good(inst: &Instance) -> Result<Outcome, CoreError> {
        let mut b =
            Self::load(inst)?.ok_or_else(|| CoreError::Invalid("no bisection running".into()))?;
        let enabled = std::mem::take(&mut b.enabled);
        let on: Vec<String> = b
            .suspects
            .iter()
            .filter(|s| !enabled.contains(s))
            .cloned()
            .collect();
        // Re-enable the innocent half before the next deal.
        set_enabled(inst, &enabled, true)?;
        b.suspects = on;
        b.deal(inst)
    }

    /// The last launch still failed, so the culprit is among the enabled jars.
    pub fn bad(inst: &Instance) -> Result<Outcome, CoreError> {
        let mut b =
            Self::load(inst)?.ok_or_else(|| CoreError::Invalid("no bisection running".into()))?;
        b.suspects = std::mem::take(&mut b.enabled);
        b.deal(inst)
    }

    /// Re-enable every jar and forget the state.
    pub fn stop(inst: &Instance) -> Result<(), CoreError> {
        if let Some(b) = Self::load(inst)? {
            let all: Vec<String> = b.suspects.into_iter().chain(b.enabled).collect();
            set_enabled(inst, &all, true)?;
        }
        // Jars disabled by a crashed run may not be in the state; re-enable any leftover.
        let leftovers: Vec<String> = fs::read_dir(inst.mods_dir())
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(&format!(".{OFF}")))
            .map(|n| n.trim_end_matches(&format!(".{OFF}")).to_string())
            .collect();
        set_enabled(inst, &leftovers, true)?;
        let p = state_path(inst);
        if p.is_file() {
            fs::remove_file(p)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceConfig, Loader, LoaderKind};

    fn instance(dir: &std::path::Path, mods: usize) -> Instance {
        let cfg = InstanceConfig::new(
            "Pack",
            "1.21.4",
            Loader {
                kind: LoaderKind::Fabric,
                version: "0.16.9".into(),
            },
        );
        let inst = Instance::create(dir, cfg).unwrap();
        fs::create_dir_all(inst.mods_dir()).unwrap();
        for i in 0..mods {
            fs::write(inst.mods_dir().join(format!("mod{i:02}.jar")), b"x").unwrap();
        }
        inst
    }

    fn enabled_jars(inst: &Instance) -> Vec<String> {
        jars(inst)
    }

    #[test]
    fn bisects_down_to_one_culprit() {
        let t = tempfile::tempdir().unwrap();
        let inst = instance(t.path(), 8);
        // Say the culprit is mod05. Every round answers "bad" when mod05 is
        // enabled, "good" when it is not.
        let mut out = Bisect::start(&inst).unwrap();
        for _ in 0..10 {
            match out {
                Outcome::Found(name) => {
                    assert_eq!(name, "mod05.jar");
                    Bisect::stop(&inst).unwrap();
                    assert_eq!(enabled_jars(&inst).len(), 8);
                    return;
                }
                Outcome::Launched { .. } => {
                    let b = Bisect::load(&inst).unwrap().unwrap();
                    out = if b.enabled.contains(&"mod05.jar".to_string()) {
                        Bisect::bad(&inst).unwrap()
                    } else {
                        Bisect::good(&inst).unwrap()
                    };
                }
            }
        }
        panic!("never found the culprit");
    }

    #[test]
    fn stop_without_a_run_still_reenables() {
        let t = tempfile::tempdir().unwrap();
        let inst = instance(t.path(), 3);
        Bisect::start(&inst).unwrap();
        assert!(enabled_jars(&inst).len() < 3);
        Bisect::stop(&inst).unwrap();
        assert_eq!(enabled_jars(&inst).len(), 3);
        assert!(!inst.dir.join(STATE).exists());
    }
}
