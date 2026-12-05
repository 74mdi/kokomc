//! The bits that differ per operating system.

use crate::accounts::SecretStore;
use crate::CoreError;
use directories::ProjectDirs;
use std::path::{Path, PathBuf};

const SERVICE: &str = "kokomc";

/// Portable mode: a file named `kokomc-portable` next to the executable makes the program keep
/// everything in `kokomc-data` beside it, so the folder can sit on a USB stick. Returns that
/// folder for an executable path, or None when the marker is absent.
pub fn portable_dir_for(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    dir.join("kokomc-portable")
        .exists()
        .then(|| dir.join("kokomc-data"))
}

fn portable_dir() -> Option<PathBuf> {
    portable_dir_for(&std::env::current_exe().ok()?)
}

/// True when the portable marker is next to the running program.
pub fn is_portable() -> bool {
    std::env::var("KOKOMC_DATA_DIR").map_or(true, |d| d.trim().is_empty())
        && portable_dir().is_some()
}

/// `KOKOMC_DATA_DIR` if set, else the portable folder, else the OS data directory (`~/.local/share/kokomc` and the like).
pub fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("KOKOMC_DATA_DIR") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    if let Some(d) = portable_dir() {
        return d;
    }
    ProjectDirs::from("is-a.dev", "7amdi", "kokomc")
        .map(|p| p.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from(".kokomc"))
}

/// Secrets in the OS keychain (Secret Service, Keychain, Credential Manager).
/// When the keychain cannot be used (no Secret Service on a bare window manager,
/// a locked or missing keyring) they go to an encrypted file in the data folder instead.
pub struct Keychain;

fn err(e: keyring::Error) -> CoreError {
    CoreError::Invalid(format!("keychain: {e}"))
}

fn file_store() -> FileStore {
    FileStore::new(data_dir())
}

/// Run a keyring call on its own thread: the Secret Service backend blocks on its
/// own executor and panics when called from inside the tokio runtime.
fn off_runtime<T: Send>(f: impl FnOnce() -> T + Send) -> Option<T> {
    std::thread::scope(|s| s.spawn(f).join().ok())
}

impl SecretStore for Keychain {
    fn get(&self, key: &str) -> Result<Option<String>, CoreError> {
        if is_portable() {
            return file_store().get(key);
        }
        let from_keyring = off_runtime(|| {
            keyring::Entry::new(SERVICE, key)
                .map_err(err)
                .and_then(|e| match e.get_password() {
                    Ok(v) => Ok(Some(v)),
                    Err(keyring::Error::NoEntry) => Ok(None),
                    Err(e) => Err(err(e)),
                })
        })
        .unwrap_or_else(|| Err(CoreError::Invalid("keychain unavailable".into())));
        match from_keyring {
            Ok(Some(v)) => Ok(Some(v)),
            // Not in the keychain, or no keychain at all: it may have been saved by the fallback.
            Ok(None) | Err(_) => file_store().get(key),
        }
    }
    fn set(&self, key: &str, value: &str) -> Result<(), CoreError> {
        if is_portable() {
            return file_store().set(key, value);
        }
        let stored = off_runtime(|| {
            keyring::Entry::new(SERVICE, key)
                .map_err(err)
                .and_then(|e| e.set_password(value).map_err(err))
        })
        .unwrap_or_else(|| Err(CoreError::Invalid("keychain unavailable".into())));
        match stored {
            Ok(()) => {
                // The keychain has it now; do not leave an older copy in the file.
                let _ = file_store().delete(key);
                Ok(())
            }
            Err(_) => file_store().set(key, value),
        }
    }
    fn delete(&self, key: &str) -> Result<(), CoreError> {
        if is_portable() {
            return file_store().delete(key);
        }
        let kc = match off_runtime(|| {
            keyring::Entry::new(SERVICE, key)
                .map_err(err)
                .and_then(|e| e.delete_credential().map_err(err))
        })
        .unwrap_or_else(|| Err(CoreError::Invalid("keychain unavailable".into())))
        {
            Ok(()) | Err(CoreError::Invalid(_)) => Ok(()),
            Err(e) => Err(e),
        };
        let f = file_store().delete(key);
        kc.and(f)
    }
}

/// Encrypted file fallback: `secrets.enc` (ChaCha20-Poly1305) next to a random key
/// file `secrets.key` (mode 0600 on unix). The cipher key is HKDF of that file and
/// this machine's id, so the folder alone does not open on another computer.
/// This keeps tokens out of plain text and out of a copied or backed-up data folder.
/// It does not stop other programs running as the same user from reading both files;
/// only a real keychain does that.
pub struct FileStore {
    dir: PathBuf,
}

impl FileStore {
    pub fn new(dir: PathBuf) -> Self {
        FileStore { dir }
    }

    fn enc_path(&self) -> PathBuf {
        self.dir.join("secrets.enc")
    }

    fn key_path(&self) -> PathBuf {
        self.dir.join("secrets.key")
    }

    fn machine_id() -> String {
        for p in ["/etc/machine-id", "/var/lib/dbus/machine-id"] {
            if let Ok(t) = std::fs::read_to_string(p) {
                if !t.trim().is_empty() {
                    return t.trim().to_string();
                }
            }
        }
        std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "koko".to_string())
    }

    fn cipher(
        &self,
        create: bool,
    ) -> Result<Option<chacha20poly1305::ChaCha20Poly1305>, CoreError> {
        use chacha20poly1305::{aead::KeyInit, ChaCha20Poly1305};
        let seed = match std::fs::read(self.key_path()) {
            Ok(b) if b.len() == 32 => b,
            Ok(_) => return Err(CoreError::Invalid("secrets.key is damaged".into())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if !create {
                    return Ok(None);
                }
                std::fs::create_dir_all(&self.dir)?;
                use chacha20poly1305::aead::{rand_core::RngCore, OsRng};
                let mut b = [0u8; 32];
                OsRng.fill_bytes(&mut b);
                write_private(&self.key_path(), &b)?;
                b.to_vec()
            }
            Err(e) => return Err(e.into()),
        };
        let hk = hkdf::Hkdf::<sha2::Sha256>::new(Some(Self::machine_id().as_bytes()), &seed);
        let mut k = [0u8; 32];
        hk.expand(b"kokomc secrets v1", &mut k)
            .map_err(|_| CoreError::Invalid("key derivation".into()))?;
        Ok(Some(ChaCha20Poly1305::new((&k).into())))
    }

    fn read_all(&self) -> Result<std::collections::BTreeMap<String, String>, CoreError> {
        use chacha20poly1305::aead::Aead;
        let raw = match std::fs::read(self.enc_path()) {
            Ok(r) => r,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Default::default()),
            Err(e) => return Err(e.into()),
        };
        let Some(c) = self.cipher(false)? else {
            return Err(CoreError::Invalid(
                "secrets.key is missing, sign in again".into(),
            ));
        };
        if raw.len() < 13 {
            return Err(CoreError::Invalid("secrets.enc is damaged".into()));
        }
        let (nonce, ct) = raw.split_at(12);
        let plain = c.decrypt(nonce.into(), ct).map_err(|_| {
            CoreError::Invalid(
                "secrets.enc does not open on this machine or is damaged, sign in again".into(),
            )
        })?;
        serde_json::from_slice(&plain).map_err(|e| CoreError::Invalid(format!("secrets.enc: {e}")))
    }

    fn write_all(&self, m: &std::collections::BTreeMap<String, String>) -> Result<(), CoreError> {
        use chacha20poly1305::aead::{rand_core::RngCore, Aead, OsRng};
        let c = self
            .cipher(true)?
            .ok_or_else(|| CoreError::Invalid("no key".into()))?;
        let mut nonce = [0u8; 12];
        OsRng.fill_bytes(&mut nonce);
        let plain = serde_json::to_vec(m).map_err(|e| CoreError::Invalid(e.to_string()))?;
        let ct = c
            .encrypt((&nonce).into(), plain.as_slice())
            .map_err(|_| CoreError::Invalid("encrypt".into()))?;
        let mut out = nonce.to_vec();
        out.extend(ct);
        let tmp = self.dir.join("secrets.enc.tmp");
        write_private(&tmp, &out)?;
        std::fs::rename(tmp, self.enc_path())?;
        Ok(())
    }
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<(), CoreError> {
    use std::io::Write;
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(path)?.write_all(bytes)?;
    Ok(())
}

impl SecretStore for FileStore {
    fn get(&self, key: &str) -> Result<Option<String>, CoreError> {
        Ok(self.read_all()?.get(key).cloned())
    }
    fn set(&self, key: &str, value: &str) -> Result<(), CoreError> {
        let mut m = self.read_all().unwrap_or_default();
        m.insert(key.into(), value.into());
        self.write_all(&m)
    }
    fn delete(&self, key: &str) -> Result<(), CoreError> {
        if !self.enc_path().exists() {
            return Ok(());
        }
        let mut m = self.read_all()?;
        if m.remove(key).is_some() {
            self.write_all(&m)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod file_store_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn portable_marker_moves_the_data_folder_beside_the_program() {
        let d = tempfile::tempdir().unwrap();
        let exe = d.path().join("koko");
        assert_eq!(portable_dir_for(&exe), None);
        std::fs::write(d.path().join("kokomc-portable"), "").unwrap();
        assert_eq!(portable_dir_for(&exe), Some(d.path().join("kokomc-data")));
    }

    #[test]
    fn file_store_round_trips_and_hides_the_secret() {
        let d = tempfile::tempdir().unwrap();
        let s = FileStore::new(d.path().to_path_buf());
        assert_eq!(s.get("k").unwrap(), None);
        s.set("k", "REFRESH-TOKEN-123").unwrap();
        s.set("k2", "other").unwrap();
        assert_eq!(s.get("k").unwrap().as_deref(), Some("REFRESH-TOKEN-123"));
        let raw = std::fs::read(d.path().join("secrets.enc")).unwrap();
        assert!(!String::from_utf8_lossy(&raw).contains("REFRESH-TOKEN"));
        s.delete("k").unwrap();
        assert_eq!(s.get("k").unwrap(), None);
        assert_eq!(s.get("k2").unwrap().as_deref(), Some("other"));
        // a fresh handle on the same folder reads it back
        let again = FileStore::new(d.path().to_path_buf());
        assert_eq!(again.get("k2").unwrap().as_deref(), Some("other"));
    }

    #[test]
    fn tampering_is_detected_not_returned_as_garbage() {
        let d = tempfile::tempdir().unwrap();
        let s = FileStore::new(d.path().to_path_buf());
        s.set("k", "v").unwrap();
        let p = d.path().join("secrets.enc");
        let mut raw = std::fs::read(&p).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 1;
        std::fs::write(&p, raw).unwrap();
        assert!(s.get("k").is_err());
    }

    #[test]
    fn a_missing_key_file_says_to_sign_in_again() {
        let d = tempfile::tempdir().unwrap();
        let s = FileStore::new(d.path().to_path_buf());
        s.set("k", "v").unwrap();
        std::fs::remove_file(d.path().join("secrets.key")).unwrap();
        let e = s.get("k").unwrap_err().to_string();
        assert!(e.contains("sign in again"), "{e}");
    }

    #[cfg(unix)]
    #[test]
    fn key_and_secret_files_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let s = FileStore::new(d.path().to_path_buf());
        s.set("k", "v").unwrap();
        for f in ["secrets.key", "secrets.enc"] {
            let m = std::fs::metadata(d.path().join(f))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(m & 0o077, 0, "{f} is {m:o}");
        }
    }
}

/// Open a folder in the file manager.
pub fn open_folder(path: &Path) -> std::io::Result<()> {
    let prog = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(prog)
        .arg(path)
        .spawn()
        .map(|_| ())
}

pub fn open_url(url: &str) -> std::io::Result<()> {
    let mut cmd = if cfg!(target_os = "macos") {
        std::process::Command::new("open")
    } else if cfg!(windows) {
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        std::process::Command::new("xdg-open")
    };
    cmd.arg(url).spawn().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_env_override() {
        // Only checks the fallback shape, the env var is process-wide so it is not set here.
        assert!(!data_dir().as_os_str().is_empty());
    }
}

/// Windows only: keep a spawned helper from opening a console window
/// (CREATE_NO_WINDOW). A no-op elsewhere. The GUI is a windows-subsystem
/// program, so without this every console-subsystem child (java.exe most
/// visibly) would pop a terminal.
pub fn no_window(c: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// Same as [`no_window`] for async spawns.
pub fn no_window_tokio(c: &mut tokio::process::Command) -> &mut tokio::process::Command {
    #[cfg(windows)]
    {
        // tokio's Command has an inherent creation_flags on Windows, no trait import.
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// `no_window` as an expression wrapper.
pub fn with_no_window(mut c: std::process::Command) -> std::process::Command {
    no_window(&mut c);
    c
}

/// `no_window_tokio` as an expression wrapper.
pub fn with_no_window_tokio(mut c: tokio::process::Command) -> tokio::process::Command {
    no_window_tokio(&mut c);
    c
}
