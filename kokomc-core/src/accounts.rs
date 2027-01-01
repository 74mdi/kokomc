//! Signed-in accounts. Names and ids live in `accounts.json`, refresh tokens only in the system keychain.

use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

/// Where secrets go. The real one is the OS keychain, see `koko-platform`.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, CoreError>;
    fn set(&self, key: &str, value: &str) -> Result<(), CoreError>;
    fn delete(&self, key: &str) -> Result<(), CoreError>;
}

/// For tests and for `--no-keychain` runs. Lives only as long as the process.
#[derive(Default)]
pub struct MemoryStore(Mutex<BTreeMap<String, String>>);

impl SecretStore for MemoryStore {
    fn get(&self, key: &str) -> Result<Option<String>, CoreError> {
        Ok(self
            .0
            .lock()
            .map_err(|_| CoreError::Invalid("lock".into()))?
            .get(key)
            .cloned())
    }
    fn set(&self, key: &str, value: &str) -> Result<(), CoreError> {
        self.0
            .lock()
            .map_err(|_| CoreError::Invalid("lock".into()))?
            .insert(key.into(), value.into());
        Ok(())
    }
    fn delete(&self, key: &str) -> Result<(), CoreError> {
        self.0
            .lock()
            .map_err(|_| CoreError::Invalid("lock".into()))?
            .remove(key);
        Ok(())
    }
}

/// Microsoft is the way onto online-mode servers and Realms. Offline profiles
/// need no account and no network, and sit next to Microsoft ones.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountKind {
    #[default]
    Microsoft,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountRecord {
    pub uuid: String,
    pub name: String,
    #[serde(default)]
    pub kind: AccountKind,
}

/// The UUID Minecraft itself gives an offline player, so worlds and
/// servers see the same id as the real game would.
pub fn offline_uuid(name: &str) -> String {
    use md5::Digest;
    let mut h = md5::Md5::new();
    h.update(format!("OfflinePlayer:{name}").as_bytes());
    let out = h.finalize();
    let mut b: [u8; 16] = out.into();
    b[6] = (b[6] & 0x0f) | 0x30; // version 3 (name-based md5)
    b[8] = (b[8] & 0x3f) | 0x80; // ietf variant
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A Minecraft player name: 3 to 16 letters, digits or underscore.
pub fn valid_offline_name(name: &str) -> Result<String, CoreError> {
    let name = name.trim();
    if name.len() < 3
        || name.len() > 16
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(CoreError::Invalid(
            "a player name is 3-16 letters, digits or _".into(),
        ));
    }
    Ok(name.to_string())
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accounts {
    pub accounts: Vec<AccountRecord>,
    /// UUID of the account used by default.
    #[serde(default)]
    pub active: String,
}

fn key(uuid: &str) -> String {
    format!("refresh-token:{uuid}")
}

impl Accounts {
    pub fn load(path: &Path) -> Result<Accounts, CoreError> {
        match std::fs::read_to_string(path) {
            Ok(t) => serde_json::from_str(&t)
                .map_err(|e| CoreError::Config(format!("{}: {e}", path.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Accounts::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), CoreError> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(
            &tmp,
            serde_json::to_string_pretty(self).map_err(|e| CoreError::Config(e.to_string()))?,
        )?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }

    /// Add or update an account and keep its refresh token in the store. The first account becomes active.
    pub fn upsert(
        &mut self,
        rec: AccountRecord,
        refresh_token: &str,
        store: &dyn SecretStore,
    ) -> Result<(), CoreError> {
        store.set(&key(&rec.uuid), refresh_token)?;
        if self.active.is_empty() {
            self.active = rec.uuid.clone();
        }
        match self.accounts.iter_mut().find(|a| a.uuid == rec.uuid) {
            Some(a) => *a = rec,
            None => self.accounts.push(rec),
        }
        Ok(())
    }

    pub fn refresh_token(
        &self,
        uuid: &str,
        store: &dyn SecretStore,
    ) -> Result<Option<String>, CoreError> {
        store.get(&key(uuid))
    }

    pub fn has_microsoft(&self) -> bool {
        self.accounts
            .iter()
            .any(|a| a.kind == AccountKind::Microsoft)
    }

    /// Add an offline profile. No Microsoft account or network is needed.
    /// It becomes the active one so it can be used right away.
    pub fn add_offline(&mut self, name: &str) -> Result<AccountRecord, CoreError> {
        let name = valid_offline_name(name)?;
        if self.find_offline(&name).is_some() {
            return Err(CoreError::Invalid(format!(
                "a local profile named {name} already exists"
            )));
        }
        let rec = AccountRecord {
            uuid: offline_uuid(&name),
            name,
            kind: AccountKind::Offline,
        };
        self.accounts.push(rec.clone());
        self.active = rec.uuid.clone();
        Ok(rec)
    }

    fn find_offline(&self, name: &str) -> Option<&AccountRecord> {
        self.accounts
            .iter()
            .find(|a| a.kind == AccountKind::Offline && a.name.eq_ignore_ascii_case(name))
    }

    /// An account by exact uuid or by name (case-insensitive). A name shared
    /// by a Microsoft and an offline account is ambiguous and not matched.
    pub fn find(&self, who: &str) -> Result<&AccountRecord, CoreError> {
        if let Some(a) = self.accounts.iter().find(|a| a.uuid == who) {
            return Ok(a);
        }
        let hits: Vec<_> = self
            .accounts
            .iter()
            .filter(|a| a.name.eq_ignore_ascii_case(who))
            .collect();
        match hits.as_slice() {
            [one] => Ok(one),
            [] => Err(CoreError::Invalid(format!("no account called {who}"))),
            _ => Err(CoreError::Invalid(format!(
                "{who} matches more than one account, use its uuid"
            ))),
        }
    }

    /// Rename an offline profile. Its uuid follows the name, as in the game,
    /// so worlds saved under the old name keep the old uuid.
    pub fn rename_offline(
        &mut self,
        who: &str,
        new_name: &str,
    ) -> Result<AccountRecord, CoreError> {
        let old = self.find(who)?.clone();
        if old.kind != AccountKind::Offline {
            return Err(CoreError::Invalid(
                "only local profiles can be renamed; a Microsoft name comes from Minecraft".into(),
            ));
        }
        let name = valid_offline_name(new_name)?;
        if self.find_offline(&name).is_some_and(|a| a.uuid != old.uuid) {
            return Err(CoreError::Invalid(format!(
                "a local profile named {name} already exists"
            )));
        }
        let rec = AccountRecord {
            uuid: offline_uuid(&name),
            name,
            kind: AccountKind::Offline,
        };
        let was_active = self.active == old.uuid;
        if let Some(slot) = self.accounts.iter_mut().find(|a| a.uuid == old.uuid) {
            *slot = rec.clone();
        }
        if was_active {
            self.active = rec.uuid.clone();
        }
        Ok(rec)
    }

    pub fn set_active(&mut self, uuid: &str) -> bool {
        if self.accounts.iter().any(|a| a.uuid == uuid) {
            self.active = uuid.to_string();
            true
        } else {
            false
        }
    }

    pub fn active_account(&self) -> Option<&AccountRecord> {
        self.accounts
            .iter()
            .find(|a| a.uuid == self.active)
            .or_else(|| self.accounts.first())
    }

    pub fn remove(&mut self, uuid: &str, store: &dyn SecretStore) -> Result<Removed, CoreError> {
        // Offline profiles hold no secret, so removing one never touches the keychain.
        if self
            .accounts
            .iter()
            .any(|a| a.uuid == uuid && a.kind == AccountKind::Microsoft)
        {
            store.delete(&key(uuid))?;
        }
        self.accounts.retain(|a| a.uuid != uuid);
        if self.active != uuid {
            return Ok(Removed::Other);
        }
        match self.accounts.first() {
            Some(next) => {
                let name = next.name.clone();
                self.active = next.uuid.clone();
                Ok(Removed::NowActive(name))
            }
            None => {
                self.active = String::new();
                Ok(Removed::NoAccountLeft)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_works_on_a_fresh_install() {
        let mut a = Accounts::default();
        let r = a.add_offline("DevTest").unwrap();
        assert_eq!(r.kind, AccountKind::Offline);
        assert_eq!(a.active, r.uuid);
        assert!(!a.has_microsoft());
        assert!(a.add_offline("x").is_err(), "name too short");
        assert!(a.add_offline("bad name!").is_err(), "bad chars");
        assert!(a.add_offline("devtest").is_err(), "duplicate, any case");
    }

    #[test]
    fn the_errors_call_a_profile_local_and_never_offline() {
        let mut a = Accounts::default();
        a.add_offline("Alex").unwrap();
        let dup = a.add_offline("alex").unwrap_err().to_string();
        assert!(
            dup.contains("a local profile named alex already exists"),
            "{dup}"
        );
        assert!(!dup.contains("offline"), "{dup}");
        a.accounts.push(rec("u1", "Steve"));
        let named = a.rename_offline("u1", "Other").unwrap_err().to_string();
        assert!(
            named.contains("only local profiles can be renamed"),
            "{named}"
        );
        assert!(!named.contains("offline"), "{named}");
    }

    #[test]
    fn offline_and_microsoft_sit_side_by_side() {
        let mut a = Accounts::default();
        a.accounts.push(rec("u1", "Steve"));
        a.active = "u1".into();
        let o = a.add_offline("Alex").unwrap();
        assert_eq!(a.accounts.len(), 2);
        assert!(a.set_active("u1"));
        assert_eq!(a.find("alex").unwrap().uuid, o.uuid);
        assert_eq!(a.find("u1").unwrap().name, "Steve");
        assert!(a.find("nobody").is_err());
    }

    #[test]
    fn rename_moves_the_uuid_and_keeps_active() {
        let mut a = Accounts::default();
        let old = a.add_offline("Alex").unwrap();
        let new = a.rename_offline("Alex", "Alexa").unwrap();
        assert_ne!(old.uuid, new.uuid);
        assert_eq!(new.uuid, offline_uuid("Alexa"));
        assert_eq!(a.active, new.uuid);
        assert_eq!(a.accounts.len(), 1);
        a.add_offline("Bob").unwrap();
        assert!(a.rename_offline("Bob", "alexa").is_err(), "taken");
        a.accounts.push(rec("u1", "Steve"));
        assert!(a.rename_offline("Steve", "Other").is_err(), "microsoft");
    }

    #[test]
    fn removing_the_active_offline_profile_picks_another() {
        let store = MemoryStore::default();
        let mut a = Accounts::default();
        let x = a.add_offline("Alex").unwrap();
        let b = a.add_offline("Bob").unwrap();
        assert_eq!(a.active, b.uuid);
        a.remove(&b.uuid, &store).unwrap();
        assert_eq!(a.active, x.uuid);
        a.remove(&x.uuid, &store).unwrap();
        assert!(a.active_account().is_none());
    }

    #[test]
    fn offline_uuid_is_the_known_vanilla_value() {
        // Computed with the same rule the game uses: md5("OfflinePlayer:Notch"),
        // version 3, IETF variant. Known vanilla result for Notch.
        assert_eq!(offline_uuid("Notch"), "b50ad385829d3141a2167e7d7539ba7f");
    }

    #[test]
    fn offline_uuid_matches_minecrafts_scheme() {
        // name-based md5 UUID of "OfflinePlayer:<name>", no dashes
        let u = offline_uuid("DevTest");
        assert_eq!(u.len(), 32);
        assert_eq!(u.chars().nth(12), Some('3'));
        assert!(matches!(u.chars().nth(16), Some('8' | '9' | 'a' | 'b')));
    }

    #[test]
    fn set_active_only_for_known_accounts() {
        let mut a = Accounts::default();
        a.accounts.push(rec("u1", "Steve"));
        assert!(a.set_active("u1"));
        assert_eq!(a.active, "u1");
        assert!(!a.set_active("nope"));
    }

    fn rec(u: &str, n: &str) -> AccountRecord {
        AccountRecord {
            uuid: u.into(),
            name: n.into(),
            kind: AccountKind::Microsoft,
        }
    }

    #[test]
    fn tokens_stay_out_of_the_file() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("accounts.json");
        let store = MemoryStore::default();
        let mut a = Accounts::default();
        a.upsert(rec("u1", "Steve"), "SECRET-REFRESH", &store)
            .unwrap();
        a.save(&p).unwrap();
        let on_disk = std::fs::read_to_string(&p).unwrap();
        assert!(!on_disk.contains("SECRET-REFRESH"));
        let back = Accounts::load(&p).unwrap();
        assert_eq!(back.active_account().unwrap().name, "Steve");
        assert_eq!(
            back.refresh_token("u1", &store).unwrap().as_deref(),
            Some("SECRET-REFRESH")
        );
    }

    #[test]
    fn remove_moves_the_active_account_and_clears_the_token() {
        let store = MemoryStore::default();
        let mut a = Accounts::default();
        a.upsert(rec("u1", "A"), "t1", &store).unwrap();
        a.upsert(rec("u2", "B"), "t2", &store).unwrap();
        assert_eq!(a.active, "u1");
        assert_eq!(
            a.remove("u1", &store).unwrap(),
            Removed::NowActive("B".to_string())
        );
        assert_eq!(a.active, "u2");
        assert_eq!(a.refresh_token("u1", &store).unwrap(), None);
        a.upsert(rec("u2", "B2"), "t2b", &store).unwrap();
        assert_eq!(a.accounts.len(), 1);
        assert_eq!(a.accounts[0].name, "B2");
    }

    #[test]
    fn removing_the_last_account_says_that_nothing_is_left() {
        let mut a = Accounts::default();
        let r = a.add_offline("Solo").unwrap();
        assert_eq!(a.active, r.uuid);
        assert_eq!(
            a.remove(&r.uuid, &NoKeychain).unwrap(),
            Removed::NoAccountLeft
        );
        assert_eq!(a.active, "");
        assert_eq!(Removed::NoAccountLeft.launches_now(), None);
        assert!(Removed::NoAccountLeft.left_nothing());
        assert!(!Removed::Other.left_nothing());
        assert_eq!(
            Removed::NowActive("guest".to_string())
                .launches_now()
                .as_deref(),
            Some("guest is the account that launches now")
        );
        assert_eq!(Removed::Other.launches_now(), None);
    }

    struct NoKeychain;
    impl SecretStore for NoKeychain {
        fn get(&self, _: &str) -> Result<Option<String>, CoreError> {
            panic!("keychain touched")
        }
        fn set(&self, _: &str, _: &str) -> Result<(), CoreError> {
            panic!("keychain touched")
        }
        fn delete(&self, _: &str) -> Result<(), CoreError> {
            panic!("keychain touched")
        }
    }

    #[test]
    fn offline_profiles_never_touch_the_keychain() {
        let mut a = Accounts::default();
        let r = a.add_offline("Alex").unwrap();
        a.remove(&r.uuid, &NoKeychain).unwrap();
        assert!(a.accounts.is_empty());
    }
}

/// What became of the account that launches, when one is removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Removed {
    /// The account that launches is unchanged: some other account was removed.
    Other,
    /// The account in use was removed and this one launches now.
    NowActive(String),
    /// The account in use was removed and there is nothing left to launch.
    NoAccountLeft,
}

impl Removed {
    /// The sentence to say about the account that launches now, or None when nothing moved.
    pub fn launches_now(&self) -> Option<String> {
        match self {
            Removed::Other => None,
            Removed::NowActive(name) => Some(format!("{name} is the account that launches now")),
            Removed::NoAccountLeft => None,
        }
    }

    /// True when the removal left nothing to launch, so each surface can point at its own way back.
    pub fn left_nothing(&self) -> bool {
        matches!(self, Removed::NoAccountLeft)
    }
}
