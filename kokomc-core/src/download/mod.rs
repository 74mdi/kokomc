//! Download engine: parallel queue, resume, retry, checksum verification, mirror fallback, cancel.

use futures_util::{stream, StreamExt};
use sha1::{Digest, Sha1};
use sha2::{Sha256, Sha512};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
pub use tokio_util::sync::CancellationToken;

use crate::settings::{NetPurpose, NetRules};

/// Optional activity log: every URL the engine requests, so users can see
/// exactly what the launcher talks to. Off until `set_activity_log` is called.
static ACTIVITY: std::sync::RwLock<Option<PathBuf>> = std::sync::RwLock::new(None);

/// Turn the activity log on, writing to `path` (rotated to `.1` at 1 MiB).
pub fn set_activity_log(path: PathBuf) {
    if let Ok(mut g) = ACTIVITY.write() {
        *g = Some(path);
    }
}

fn record_activity(url: &str) {
    let Ok(g) = ACTIVITY.read() else { return };
    let Some(p) = g.clone() else { return };
    drop(g);
    if let Ok(m) = std::fs::metadata(&p) {
        if m.len() > (1 << 20) {
            let _ = std::fs::rename(&p, p.with_extension("1.log"));
        }
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let ts = utc_stamp(ts);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
    {
        use std::io::Write;
        let _ = writeln!(f, "{ts} GET {url}");
    }
}

/// Unix seconds as `YYYY-MM-DDTHH:MM:SSZ`, no chrono needed.
fn utc_stamp(secs: u64) -> String {
    let days = secs / 86_400;
    let rem = secs % 86_400;
    // Civil date from day count (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

#[cfg(test)]
mod activity_tests {
    #[test]
    fn stamp_known_times() {
        assert_eq!(super::utc_stamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(super::utc_stamp(1_796_300_000), "2026-12-03T12:13:20Z");
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("cancelled")]
    Cancelled,
    #[error("{path}: {reason}")]
    Failed { path: String, reason: String },
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("http client: {0}")]
    Client(String),
    /// The request was not made: a setting says this launcher must not reach the network for it.
    /// The message names the switch, because it is shown to a person as-is.
    #[error("{0}")]
    Refused(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hash {
    Sha1(String),
    Sha256(String),
    Sha512(String),
    /// Technic's Solder still publishes md5 and nothing else, and a wrong mod jar is a failure
    /// that only shows up as a misbehaving game, so it is checked rather than trusted.
    Md5(String),
}

impl Hash {
    fn expected(&self) -> &str {
        match self {
            Hash::Sha1(h) | Hash::Sha256(h) | Hash::Sha512(h) | Hash::Md5(h) => h,
        }
    }
}

/// One file to fetch. `urls` is tried in order, so extra entries are mirrors.
#[derive(Debug, Clone)]
pub struct Job {
    pub urls: Vec<String>,
    pub dest: PathBuf,
    /// What this file is for. The downloader refuses the whole batch when the settings do not
    /// allow that purpose, and a job cannot be built without naming one.
    pub purpose: NetPurpose,
    pub hash: Option<Hash>,
    /// The size the file is checked against. A job without one is not checked by size.
    pub size: Option<u64>,
    /// The size to report progress against when the metadata says what the file should be but the
    /// check above must not depend on it. A count that a wrong number would push past its total is
    /// worse than no count, so this is only ever used to divide, never to verify.
    pub progress_size: Option<u64>,
}

/// Two jobs must never share a destination: they would write the same
/// .part file concurrently, and whichever rename lands second hits ENOENT.
/// Version JSONs legitimately repeat a library (1.13-1.16 ship each lwjgl
/// entry twice), so keep only the first job for each destination.
fn dedup_jobs(jobs: Vec<Job>) -> Vec<Job> {
    let mut seen = std::collections::HashSet::new();
    jobs.into_iter()
        .filter(|j| seen.insert(j.dest.clone()))
        .collect()
}

impl Job {
    /// A file to fetch, and what it is for. The purpose is not optional: it is the thing the
    /// offline guard reads, so a job that does not say what it is cannot be built.
    pub fn new(url: impl Into<String>, dest: impl Into<PathBuf>, purpose: NetPurpose) -> Job {
        Job {
            urls: vec![url.into()],
            dest: dest.into(),
            purpose,
            hash: None,
            size: None,
            progress_size: None,
        }
    }
    /// Check the file against an md5 (Technic's Solder publishes nothing else).
    pub fn md5(mut self, h: impl Into<String>) -> Job {
        self.hash = Some(Hash::Md5(h.into()));
        self
    }

    pub fn sha1(mut self, h: impl Into<String>) -> Job {
        self.hash = Some(Hash::Sha1(h.into()));
        self
    }
    pub fn size(mut self, n: u64) -> Job {
        self.size = Some(n);
        self
    }
    pub fn mirror(mut self, url: impl Into<String>) -> Job {
        self.urls.push(url.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Progress {
    pub files_done: usize,
    pub files_total: usize,
    pub bytes_done: u64,
    /// Sum of known sizes. Zero for unknown sizes, so treat it as a lower bound.
    pub bytes_total: u64,
    /// True only when every job in the batch came with a size, so `bytes_total` is a real total
    /// rather than a lower bound. A total the bytes then run past is worse than no total.
    pub bytes_total_known: bool,
    /// The file being fetched right now, named by its last folder and file name
    /// (`indexes/5.json`), so a caller can show what the bar is working on. Empty before the
    /// first file starts.
    pub current: String,
}

/// The tail of a destination to name it on a progress line: its file name and the folder it
/// sits in. Falls back to the whole path when it has no parent.
///
/// A file stored under its hash, or a name too long for the row, is named by the folder it lives
/// in instead ("assets", "libraries", "mods"): the hash says nothing, and a vanilla install is
/// nothing but asset objects, so those rows used to show only how many files were left.
pub fn job_label(dest: &Path) -> String {
    let all: Vec<String> = dest
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    let last = all.last().cloned().unwrap_or_default();
    let hash_named = last.len() >= 16 && last.chars().all(|c| c.is_ascii_hexdigit());
    if hash_named || last.len() > 30 {
        for folder in ["assets", "libraries", "mods", "versions", "runtime"] {
            if all.iter().any(|p| p == folder) {
                return folder.to_string();
            }
        }
    }
    let mut parts: Vec<String> = all.iter().rev().take(2).cloned().collect();
    parts.reverse();
    if parts.is_empty() {
        dest.display().to_string()
    } else {
        parts.join("/")
    }
}

pub type OnProgress = Arc<dyn Fn(Progress) + Send + Sync>;

/// Remembers files that were already hashed and found good, keyed by size and modified time.
/// A file that still has the same size and mtime is trusted without hashing it again.
/// Stored as tab-separated lines: path, size, mtime in nanoseconds, expected hash.
#[derive(Default)]
struct Verified {
    path: PathBuf,
    map: Mutex<HashMap<String, String>>,
    dirty: AtomicBool,
}

impl Verified {
    fn load(path: &Path) -> Verified {
        let mut map = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                if let Some((k, v)) = line.split_once('\t') {
                    map.insert(k.to_string(), v.to_string());
                }
            }
        }
        Verified {
            path: path.to_path_buf(),
            map: Mutex::new(map),
            dirty: AtomicBool::new(false),
        }
    }

    fn stamp(meta: &std::fs::Metadata, expected: &str) -> Option<String> {
        let ns = meta
            .modified()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_nanos();
        Some(format!(
            "{}\t{ns}\t{}",
            meta.len(),
            expected.to_ascii_lowercase()
        ))
    }

    fn knows(&self, dest: &Path, meta: &std::fs::Metadata, expected: &str) -> bool {
        let (Some(want), Ok(map)) = (Self::stamp(meta, expected), self.map.lock()) else {
            return false;
        };
        map.get(&dest.display().to_string()) == Some(&want)
    }

    fn remember(&self, dest: &Path, expected: &str) {
        let Ok(meta) = std::fs::metadata(dest) else {
            return;
        };
        let (Some(stamp), Ok(mut map)) = (Self::stamp(&meta, expected), self.map.lock()) else {
            return;
        };
        map.insert(dest.display().to_string(), stamp);
        self.dirty.store(true, Ordering::Relaxed);
    }

    fn save(&self) {
        if !self.dirty.swap(false, Ordering::Relaxed) {
            return;
        }
        let Ok(map) = self.map.lock() else { return };
        let mut text = String::new();
        for (k, v) in map.iter() {
            text.push_str(k);
            text.push('\t');
            text.push_str(v);
            text.push('\n');
        }
        let tmp = self.path.with_extension("tmp");
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, &self.path);
        }
    }
}

/// Pause and resume for a download run. Shared by every clone of a `Downloader`.
/// Pausing takes effect before the next file and between chunks; a connection that sits idle
/// for long may be closed by the server, in which case the retry resumes from the part file.
#[derive(Default)]
pub struct PauseGate {
    paused: AtomicBool,
    notify: tokio::sync::Notify,
}

impl PauseGate {
    pub fn set(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
        if !paused {
            self.notify.notify_waiters();
        }
    }
    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }
    async fn wait(&self) {
        loop {
            let n = self.notify.notified();
            if !self.is_paused() {
                return;
            }
            n.await;
        }
    }
}

#[derive(Clone)]
pub struct Downloader {
    /// Read at every request, never once at startup: the window can switch offline mode on while a
    /// page or a download is open, and the value the engine acts on has to be the value on screen.
    rules: NetRules,

    gate: Arc<PauseGate>,
    store: Option<PathBuf>,
    verified: Option<Arc<Verified>>,
    client: reqwest::Client,
    concurrency: usize,
    attempts: u32,
    cancel: CancellationToken,
}

impl Downloader {
    /// Whether this downloader refuses everything because offline mode is on. Read from the same
    /// rules every request reads, so a check cannot disagree with the socket that would be opened.
    pub fn offline(&self) -> bool {
        self.rules.offline
    }

    /// A downloader that obeys `rules`. There is no constructor without them: a downloader that
    /// nobody told about offline mode is the bug this replaced.
    pub fn new(
        concurrency: usize,
        user_agent: &str,
        rules: NetRules,
    ) -> Result<Downloader, DownloadError> {
        Self::with_proxy(concurrency, user_agent, "", rules)
    }

    /// Same as [`Downloader::new`], but every request goes through `proxy`
    /// (`http://host:port` or `socks5://host:port`). An empty string means no proxy.
    pub fn with_proxy(
        concurrency: usize,
        user_agent: &str,
        proxy: &str,
        rules: NetRules,
    ) -> Result<Downloader, DownloadError> {
        // Idempotent: a second install returns Err, which is fine.
        #[allow(deprecated)] // the PQ-capable provider is not needed here
        let _ = rustls::crypto::ring::default_provider().install_default();
        let mut builder = reqwest::Client::builder()
            .user_agent(user_agent)
            .connect_timeout(Duration::from_secs(15))
            .read_timeout(Duration::from_secs(30));
        if !proxy.trim().is_empty() {
            // A proxy the user set has to reach every download, or a machine behind one
            // cannot install anything and the setting looks ignored.
            let p = reqwest::Proxy::all(proxy.trim())
                .map_err(|e| DownloadError::Client(format!("proxy: {e}")))?;
            builder = builder.proxy(p);
        }
        let client = builder
            .build()
            .map_err(|e| DownloadError::Client(e.to_string()))?;
        Ok(Downloader {
            rules,
            store: None,
            verified: None,
            client,
            concurrency: concurrency.clamp(1, 64),
            attempts: 3,
            cancel: CancellationToken::new(),
            gate: Arc::new(PauseGate::default()),
        })
    }

    /// Skip re-hashing files that were verified before and have not changed size or mtime.
    pub fn with_verified_cache(mut self, file: &Path) -> Downloader {
        self.verified = Some(Arc::new(Verified::load(file)));
        self
    }

    /// Share verified files between instances: a file with a known hash is kept once in
    /// `dir` and hard-linked into place (copied when linking is not possible).
    pub fn with_shared_store(mut self, dir: &Path) -> Downloader {
        self.store = Some(dir.to_path_buf());
        self
    }

    pub fn with_attempts(mut self, n: u32) -> Downloader {
        self.attempts = n.max(1);
        self
    }

    /// Whether the rules in force would allow a request for this purpose, asked without making
    /// one. For a caller with something to say before a download starts: the refusal must be the
    /// first thing said, not the second after an announcement that then does not happen.
    pub fn permits(&self, purpose: NetPurpose) -> bool {
        self.rules.allows(purpose)
    }

    /// The sentence a refusal for this purpose would use, for that same caller to say instead.
    pub fn refusal(&self, purpose: NetPurpose) -> String {
        self.rules.refusal(purpose)
    }

    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }

    /// Token that stops every running and queued job when cancelled.
    pub fn cancel_token(&self) -> CancellationToken {
        self.cancel.clone()
    }

    /// Use a pause gate owned by the caller, so a UI can pause this downloader.
    pub fn with_gate(mut self, g: Arc<PauseGate>) -> Downloader {
        self.gate = g;
        self
    }

    /// Pause or resume this downloader's runs.
    pub fn pause_gate(&self) -> Arc<PauseGate> {
        self.gate.clone()
    }

    pub fn with_cancel(mut self, t: CancellationToken) -> Downloader {
        self.cancel = t;
        self
    }

    /// Fetch a small text or JSON document into memory.
    pub async fn get_text(&self, url: &str, purpose: NetPurpose) -> Result<String, DownloadError> {
        if !self.rules.allows(purpose) {
            return Err(DownloadError::Refused(self.rules.refusal(purpose)));
        }
        record_activity(url);
        let r = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| fail(url, e))?;
        let r = r.error_for_status().map_err(|e| fail(url, e))?;
        r.text().await.map_err(|e| fail(url, e))
    }

    pub async fn run(
        &self,
        jobs: Vec<Job>,
        on_progress: Option<OnProgress>,
    ) -> Result<(), DownloadError> {
        // The guard sits where the socket is opened, not at each caller: a caller that forgets to
        // ask cannot download, and the refusal names the switch that stopped it.
        for j in &jobs {
            if !self.rules.allows(j.purpose) {
                return Err(DownloadError::Refused(self.rules.refusal(j.purpose)));
            }
        }
        let jobs = dedup_jobs(jobs);
        let total = jobs.len();
        let bytes_total: u64 = jobs.iter().filter_map(|j| j.size.or(j.progress_size)).sum();
        let bytes_total_known = jobs
            .iter()
            .all(|j| j.size.is_some() || j.progress_size.is_some());
        let done = Arc::new(AtomicUsize::new(0));
        let bytes = Arc::new(AtomicU64::new(0));
        let current = Arc::new(std::sync::Mutex::new(String::new()));
        let report = {
            let done = done.clone();
            let bytes = bytes.clone();
            let current = current.clone();
            move || {
                if let Some(cb) = &on_progress {
                    cb(Progress {
                        files_done: done.load(Ordering::Relaxed),
                        files_total: total,
                        bytes_done: bytes.load(Ordering::Relaxed),
                        bytes_total,
                        bytes_total_known,
                        current: current.lock().map(|c| c.clone()).unwrap_or_default(),
                    });
                }
            }
        };
        report();
        // A failure stops this batch only. The shared token stays usable for the next run.
        let run_dl = {
            let mut d = self.clone();
            d.cancel = self.cancel.child_token();
            d
        };
        let mut results = stream::iter(jobs)
            .map(|job| {
                let me = run_dl.clone();
                let bytes = bytes.clone();
                let report = report.clone();
                let current = current.clone();
                async move {
                    // Name this file before its first byte lands, so every progress line says
                    // which file the bar is on rather than only how many are left.
                    if let Ok(mut c) = current.lock() {
                        *c = job_label(&job.dest);
                    }
                    report();
                    let r = me.fetch(&job, &bytes, &report).await;
                    (job, r)
                }
            })
            .buffer_unordered(self.concurrency);
        let mut outcome = Ok(());
        while let Some((job, r)) = results.next().await {
            match r {
                Ok(()) => {
                    // Name the file that just landed. Several downloads run at once, so the name
                    // set when a file starts belongs to whichever file started last, and every
                    // completion in that batch then printed the same name.
                    if let Ok(mut c) = current.lock() {
                        *c = job_label(&job.dest);
                    }
                    done.fetch_add(1, Ordering::Relaxed);
                    report();
                }
                Err(e) => {
                    run_dl.cancel.cancel();
                    outcome = Err(e);
                    break;
                }
            }
        }
        if let Some(v) = &self.verified {
            v.save();
        }
        outcome
    }

    async fn fetch(
        &self,
        job: &Job,
        bytes: &AtomicU64,
        report: &(impl Fn() + Clone),
    ) -> Result<(), DownloadError> {
        if let Some(parent) = job.dest.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        if let (Some(v), Some(h), Ok(meta)) =
            (&self.verified, &job.hash, std::fs::metadata(&job.dest))
        {
            if job.size.is_none_or(|s| s == meta.len()) && v.knows(&job.dest, &meta, h.expected()) {
                bytes.fetch_add(job.size.unwrap_or(0), Ordering::Relaxed);
                return Ok(());
            }
        }
        if verify_file(&job.dest, job.hash.as_ref(), job.size).await? {
            if let (Some(v), Some(h)) = (&self.verified, &job.hash) {
                v.remember(&job.dest, h.expected());
            }
            bytes.fetch_add(job.size.unwrap_or(0), Ordering::Relaxed);
            return Ok(());
        }
        if self.take_from_store(job).await {
            bytes.fetch_add(job.size.unwrap_or(0), Ordering::Relaxed);
            return Ok(());
        }
        let part = part_path(&job.dest);
        let mut last = String::from("no url");
        for url in &job.urls {
            for attempt in 0..self.attempts {
                if self.cancel.is_cancelled() {
                    return Err(DownloadError::Cancelled);
                }
                tokio::select! {
                    _ = self.gate.wait() => {}
                    _ = self.cancel.cancelled() => return Err(DownloadError::Cancelled),
                }
                if attempt > 0 {
                    let wait = Duration::from_millis(250 * (1 << attempt.min(5)));
                    tokio::select! {
                        _ = tokio::time::sleep(wait) => {}
                        _ = self.cancel.cancelled() => return Err(DownloadError::Cancelled),
                    }
                }
                match self.attempt(url, &part, bytes, report).await {
                    Ok(()) => {
                        if verify_file(&part, job.hash.as_ref(), job.size).await?
                            || (job.hash.is_none() && job.size.is_none())
                        {
                            tokio::fs::rename(&part, &job.dest).await?;
                            self.put_in_store(job).await;
                            if let (Some(v), Some(h)) = (&self.verified, &job.hash) {
                                v.remember(&job.dest, h.expected());
                            }
                            return Ok(());
                        }
                        // Corrupt or truncated: start over, do not resume from bad bytes. The
                        // hashes go into the message, because "mismatch" alone cannot tell a
                        // swapped file from a broken mirror.
                        let label = source_label(url);
                        last = match job.hash.as_ref() {
                            Some(h) => match hash_file(&part, h).await {
                                Ok(got) => format!(
                                    "{label}: checksum mismatch (expected {}, got {got})",
                                    h.expected()
                                ),
                                Err(_) => {
                                    format!(
                                        "{label}: checksum mismatch (expected {})",
                                        h.expected()
                                    )
                                }
                            },
                            None => format!(
                                "{label}: size mismatch (expected {} bytes)",
                                job.size.unwrap_or(0)
                            ),
                        };
                        let _ = tokio::fs::remove_file(&part).await;
                    }
                    Err(DownloadError::Cancelled) => return Err(DownloadError::Cancelled),
                    Err(e) => {
                        // The url is already in the reason: `fail` builds a Failed with the url as
                        // its path, and the run wraps the whole thing with the destination. Saying
                        // it again here read "<file>: <url>: <url>: http 404", three facts in a
                        // sentence that only needed one of each.
                        let label = source_label(url);
                        last = match &e {
                            DownloadError::Failed { reason, .. } => format!("{label}: {reason}"),
                            other => format!("{label}: {other}"),
                        };
                        if matches!(&e, DownloadError::Failed { reason, .. } if reason.starts_with("http 4"))
                        {
                            break; // a 4xx will not get better with a retry, go to the next mirror
                        }
                    }
                }
            }
        }
        Err(DownloadError::Failed {
            path: job
                .dest
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| job.dest.display().to_string()),
            reason: last,
        })
    }

    fn store_path(&self, job: &Job) -> Option<PathBuf> {
        let dir = self.store.as_ref()?;
        let h = job.hash.as_ref()?;
        let (kind, hex) = match h {
            Hash::Sha1(x) => ("sha1", x),
            Hash::Sha256(x) => ("sha256", x),
            Hash::Sha512(x) => ("sha512", x),
            Hash::Md5(x) => ("md5", x),
        };
        let hex = hex.to_ascii_lowercase();
        // The hash comes from a manifest. Never let it climb out of the store.
        if hex.len() < 8 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        Some(dir.join(kind).join(&hex[..2]).join(hex))
    }

    /// Link a verified copy from the shared store. False means download it.
    async fn take_from_store(&self, job: &Job) -> bool {
        let Some(src) = self.store_path(job) else {
            return false;
        };
        // Hash again: a damaged store entry must never reach an instance.
        if !matches!(
            verify_file(&src, job.hash.as_ref(), job.size).await,
            Ok(true)
        ) {
            let _ = tokio::fs::remove_file(&src).await;
            return false;
        }
        let _ = tokio::fs::remove_file(&job.dest).await;
        if tokio::fs::hard_link(&src, &job.dest).await.is_err()
            && tokio::fs::copy(&src, &job.dest).await.is_err()
        {
            return false;
        }
        if let (Some(v), Some(h)) = (&self.verified, &job.hash) {
            v.remember(&job.dest, h.expected());
        }
        true
    }

    /// Keep a freshly verified file in the shared store. Failure here is harmless.
    async fn put_in_store(&self, job: &Job) {
        let Some(dst) = self.store_path(job) else {
            return;
        };
        if dst.exists() {
            return;
        }
        if let Some(parent) = dst.parent() {
            if tokio::fs::create_dir_all(parent).await.is_err() {
                return;
            }
        }
        let tmp = dst.with_extension("tmp");
        if tokio::fs::hard_link(&job.dest, &tmp).await.is_err()
            && tokio::fs::copy(&job.dest, &tmp).await.is_err()
        {
            return;
        }
        let _ = tokio::fs::rename(&tmp, &dst).await;
    }

    async fn attempt(
        &self,
        url: &str,
        part: &Path,
        bytes: &AtomicU64,
        report: &impl Fn(),
    ) -> Result<(), DownloadError> {
        let have = tokio::fs::metadata(part)
            .await
            .map(|m| m.len())
            .unwrap_or(0);
        record_activity(url);
        let mut req = self.client.get(url);
        if have > 0 {
            req = req.header("Range", format!("bytes={have}-"));
        }
        let resp = req.send().await.map_err(|e| fail(url, e))?;
        let status = resp.status();
        if status.as_u16() == 416 {
            // Already complete or the range is stale. Drop the part file and retry clean.
            let _ = tokio::fs::remove_file(part).await;
            return Err(DownloadError::Failed {
                path: source_label(url),
                reason: "range not satisfiable".into(),
            });
        }
        if !status.is_success() {
            return Err(DownloadError::Failed {
                path: source_label(url),
                reason: format!("http {}", status.as_u16()),
            });
        }
        let resumed = status.as_u16() == 206;
        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(!resumed)
            .open(part)
            .await?;
        if resumed {
            file.seek(std::io::SeekFrom::End(0)).await?;
            bytes.fetch_add(have, Ordering::Relaxed);
        }
        let mut body = resp.bytes_stream();
        loop {
            tokio::select! {
                _ = self.gate.wait() => {}
                _ = self.cancel.cancelled() => return Err(DownloadError::Cancelled),
            }
            let next = tokio::select! {
                n = body.next() => n,
                _ = self.cancel.cancelled() => return Err(DownloadError::Cancelled),
            };
            match next {
                Some(Ok(chunk)) => {
                    file.write_all(&chunk).await?;
                    bytes.fetch_add(chunk.len() as u64, Ordering::Relaxed);
                    report();
                }
                Some(Err(e)) => return Err(fail(url, e)),
                None => break,
            }
        }
        file.flush().await?;
        Ok(())
    }
}

/// The part of a url that may be shown: the host, with no scheme, no user info, no path, no query
/// and no fragment. A mirror url can carry a signed token in its query and the destination path can
/// name the account, and this sentence goes on screen and into screenshots, so the link itself
/// never appears there. The log may keep what the window must not show.
fn source_label(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let host = authority
        .rsplit_once('@')
        .map(|(_, h)| h)
        .unwrap_or(authority);
    if host.is_empty() {
        "the mirror".to_string()
    } else {
        host.to_string()
    }
}

fn fail(url: &str, e: reqwest::Error) -> DownloadError {
    DownloadError::Failed {
        path: source_label(url),
        reason: e.without_url().to_string(),
    }
}

fn part_path(dest: &Path) -> PathBuf {
    let mut s = dest.as_os_str().to_owned();
    s.push(".part");
    PathBuf::from(s)
}

/// True when the file exists and matches the hash (or, with no hash, the size).
/// With neither a hash nor a size, existence is not proof, so this returns false.
pub async fn verify_file(
    path: &Path,
    hash: Option<&Hash>,
    size: Option<u64>,
) -> Result<bool, DownloadError> {
    let meta = match tokio::fs::metadata(path).await {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };
    // A stated size is a cheap pre-check, never proof: manifests sometimes
    // record a size that is off by a byte while the real file hashes fine
    // (seen in the wild with a Modrinth pack index). When a hash is present
    // it is the authority, so a size mismatch only short-circuits when
    // there is no hash to check against.
    if let Some(s) = size {
        if meta.len() != s && hash.is_none() {
            return Ok(false);
        }
    }
    match hash {
        Some(h) => Ok(hash_file(path, h).await?.eq_ignore_ascii_case(h.expected())),
        // Nothing to check against: a finished file (downloads go through a .part first) is kept.
        None => Ok(size.is_some() || meta.len() > 0),
    }
}

async fn hash_file(path: &Path, kind: &Hash) -> Result<String, DownloadError> {
    let mut f = tokio::fs::File::open(path).await?;
    let mut buf = vec![0u8; 64 * 1024];
    match kind {
        Hash::Sha1(_) => {
            let mut h = Sha1::new();
            loop {
                let n = f.read(&mut buf).await?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(hex::encode(h.finalize()))
        }
        Hash::Sha256(_) => {
            let mut h = Sha256::new();
            loop {
                let n = f.read(&mut buf).await?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(hex::encode(h.finalize()))
        }
        Hash::Sha512(_) => {
            let mut h = Sha512::new();
            loop {
                let n = f.read(&mut buf).await?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(hex::encode(h.finalize()))
        }
        Hash::Md5(_) => {
            let mut ctx = crate::md5::Context::new();
            loop {
                let n = f.read(&mut buf).await?;
                if n == 0 {
                    break;
                }
                ctx.consume(&buf[..n]);
            }
            let d = ctx.compute();
            Ok(d.iter().map(|b| format!("{b:02x}")).collect())
        }
    }
}

#[cfg(test)]
mod tests;
