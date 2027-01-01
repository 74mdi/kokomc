//! The window. All layout and motion live in `ui/*.slint`; this file only feeds models
//! and turns callbacks into core calls.

use kokomc_core::accounts::{AccountKind, Accounts};
use kokomc_core::instance::{Instance, InstanceConfig, Loader, LoaderKind};
use kokomc_core::settings::{NetPurpose, Settings};
use kokomc_core::Layout;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::rc::Rc;

// The Slint compiler output unwraps internally; that code cannot change, so it gets its own module.
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod slint_out {
    slint::include_modules!();
}
#[allow(unused_imports)]
use slint_out::*;

/// Play time as a sentence. Zero reads "never played": "played 0 min" looks like
/// a placeholder, and a new instance has not been played at all.
fn played(secs: u64) -> String {
    if secs == 0 {
        return "never played".to_string();
    }
    // The same formatter the activity header uses: a row that said "played 0 min" under a
    // header saying "total played 51 s" was two answers to one question.
    format!("played {}", fmt_duration(secs))
}

/// The same number for a label/value row whose label already says "played".
fn played_value(secs: u64) -> String {
    if secs == 0 {
        "never".to_string()
    } else {
        played(secs).trim_start_matches("played ").to_string()
    }
}

/// The reason a command failed, as the command line wrote it: the last line it marked
/// "error:", without that prefix; otherwise the last line it printed; otherwise a plain
/// sentence. Five call sites each guessed a line for themselves, so the window could show a
/// progress line instead of the reason, or a warning that came before it.
fn cli_reason(stderr: &str) -> String {
    let mut last_error = None;
    let mut last_line = None;
    for line in stderr.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("error: ") {
            last_error = Some(rest.to_string());
        }
        last_line = Some(line.to_string());
    }
    match (last_error, last_line) {
        (Some(e), _) => e,
        (None, Some(l)) => l,
        (None, None) => "it did not say why".to_string(),
    }
}

/// Download counts as text: "20.1M downloads", not 20086185 next to the title.
fn fmt_downloads(n: u64) -> String {
    match n {
        0 => "no downloads".to_string(),
        1 => "1 download".to_string(),
        n => format!("{} downloads", short_count(n)),
    }
}

fn short_count(n: u64) -> String {
    if n < 1_000 {
        return n.to_string();
    }
    let (v, suffix) = if n < 1_000_000 {
        (n as f64 / 1_000.0, "k")
    } else {
        (n as f64 / 1_000_000.0, "M")
    };
    format!("{}{suffix}", one_dp(v))
}

/// The one instance that appeared after a pack install, if exactly one did.
fn only_new(before: &std::collections::BTreeSet<String>, after: &[String]) -> Option<String> {
    let fresh: Vec<&String> = after.iter().filter(|id| !before.contains(*id)).collect();
    match fresh.as_slice() {
        [one] => Some((*one).clone()),
        _ => None,
    }
}

/// Whether a Bedrock instance has the game files it needs: any imported build when it uses the
/// newest, or its own build when one is picked.
/// What a line from the launch process says the launch is doing, in the words the card shows.
/// The CLI names its stages on stderr; anything else is not a stage and leaves the last one up.
fn stage_for_line(line: &str) -> Option<&'static str> {
    if line.starts_with("downloaded ") {
        Some("downloading files")
    } else if line == "starting the game" {
        Some("starting the game")
    } else {
        None
    }
}

fn bedrock_can_play(builds: &[kokomc_core::bedrock::GameBuild], want: &str) -> bool {
    if builds.is_empty() {
        return false;
    }
    want.is_empty() || builds.iter().any(|b| b.id == want)
}

/// What the Bedrock overview says about the imported game build: the one this instance uses, or a
/// plain "none yet" so a fresh instance does not look ready to play.
fn game_files_label(builds: &[kokomc_core::bedrock::GameBuild], want: &str) -> String {
    if builds.is_empty() {
        return "none yet".to_string();
    }
    let found = if want.is_empty() {
        builds.first()
    } else {
        builds.iter().find(|b| b.id == want)
    };
    match found {
        Some(b) => b.label.clone(),
        None => format!("none yet, this instance wants \"{want}\""),
    }
}

/// Whether a path names an APK that `bedrock-import` will accept.
fn is_apk(path: &std::path::Path) -> bool {
    path.extension()
        .map(|e| e.eq_ignore_ascii_case("apk"))
        .unwrap_or(false)
}

/// Folders and .apk files in `dir`: folders first, then files, each sorted by name.
fn apk_rows(dir: &std::path::Path) -> Vec<PickRow> {
    let mut dirs: Vec<(String, String)> = Vec::new();
    let mut files: Vec<(String, String)> = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            dirs.push((name, path.display().to_string()));
        } else if is_apk(&path) {
            files.push((name, path.display().to_string()));
        }
    }
    dirs.sort();
    files.sort();
    let rows = dirs
        .into_iter()
        .map(|(name, path)| PickRow {
            name: name.into(),
            path: path.into(),
            dir: true,
        })
        .chain(files.into_iter().map(|(name, path)| PickRow {
            name: name.into(),
            path: path.into(),
            dir: false,
        }));
    rows.collect()
}

/// Where the picker opens: the folder of a path already typed, else Downloads, else home.
fn pick_start(hint: &str) -> std::path::PathBuf {
    let typed = std::path::Path::new(hint.trim());
    if typed.is_dir() {
        return typed.to_path_buf();
    }
    if typed.is_file() {
        if let Some(parent) = typed.parent() {
            if parent.is_dir() {
                return parent.to_path_buf();
            }
        }
    }
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    for sub in ["Downloads", "Desktop", ""] {
        let candidate = if sub.is_empty() {
            home.clone()
        } else {
            home.join(sub)
        };
        if candidate.is_dir() {
            return candidate;
        }
    }
    std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("/"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod pick_tests {
    use super::{apk_rows, is_apk, pick_start};

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("kokomc-pick-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    #[test]
    fn apk_extension_is_case_insensitive() {
        assert!(is_apk(std::path::Path::new("/tmp/game.APK")));
        assert!(is_apk(std::path::Path::new("/tmp/game.apk")));
        assert!(!is_apk(std::path::Path::new("/tmp/game.apks")));
        assert!(!is_apk(std::path::Path::new("/tmp/game.zip")));
        assert!(!is_apk(std::path::Path::new("/tmp/game")));
    }

    #[test]
    fn rows_are_folders_first_then_apks_only() {
        let dir = scratch("rows");
        std::fs::create_dir_all(dir.join("zeta")).expect("sub dir");
        std::fs::create_dir_all(dir.join("alpha")).expect("sub dir");
        for f in ["b.apk", "a.APK", "notes.txt", ".hidden.apk", "bundle.apks"] {
            std::fs::write(dir.join(f), b"x").expect("file");
        }
        let rows = apk_rows(&dir);
        let names: Vec<String> = rows.iter().map(|r| r.name.to_string()).collect();
        assert_eq!(names, vec!["alpha", "zeta", "a.APK", "b.apk"]);
        assert!(rows[0].dir && rows[1].dir && !rows[2].dir && !rows[3].dir);
        assert!(rows[3].path.ends_with("b.apk"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_folder_lists_nothing_instead_of_failing() {
        assert!(apk_rows(std::path::Path::new("/tmp/kokomc-no-such-folder-xyz")).is_empty());
    }

    #[test]
    fn the_picker_opens_at_the_folder_of_a_typed_path() {
        let dir = scratch("start");
        let apk = dir.join("game.apk");
        std::fs::write(&apk, b"x").expect("file");
        assert_eq!(pick_start(&apk.display().to_string()), dir);
        assert_eq!(pick_start(&dir.display().to_string()), dir);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod bedrock_play_tests {
    use super::bedrock_can_play;
    use kokomc_core::bedrock::GameBuild;
    use std::path::PathBuf;

    fn build(id: &str) -> GameBuild {
        GameBuild {
            id: id.into(),
            label: id.into(),
            dir: PathBuf::from("/tmp/x"),
        }
    }

    #[test]
    fn nothing_imported_cannot_play() {
        assert!(!bedrock_can_play(&[], ""));
        assert!(!bedrock_can_play(&[], "1-21-0"));
    }

    #[test]
    fn newest_plays_when_any_build_is_imported() {
        assert!(bedrock_can_play(&[build("1-21-0")], ""));
    }

    #[test]
    fn a_picked_build_must_be_imported() {
        let b = vec![build("1-21-0"), build("1-20-0")];
        assert!(bedrock_can_play(&b, "1-20-0"));
        assert!(!bedrock_can_play(&b, "1-19-0"));
    }
}

#[cfg(test)]
mod game_files_tests {
    use super::game_files_label;
    use kokomc_core::bedrock::GameBuild;
    use std::path::PathBuf;

    fn build(id: &str, label: &str) -> GameBuild {
        GameBuild {
            id: id.into(),
            label: label.into(),
            dir: PathBuf::from("/tmp/x"),
        }
    }

    #[test]
    fn nothing_imported_says_none_yet() {
        assert_eq!(game_files_label(&[], ""), "none yet");
        assert_eq!(game_files_label(&[], "1.21.0"), "none yet");
    }

    #[test]
    fn newest_build_is_shown_when_no_build_is_picked() {
        let b = vec![build("1-21-0", "1.21.0"), build("1-20-0", "1.20.0")];
        assert_eq!(game_files_label(&b, ""), "1.21.0");
    }

    #[test]
    fn a_picked_build_is_shown_by_its_label() {
        let b = vec![build("1-21-0", "1.21.0"), build("1-20-0", "1.20.0")];
        assert_eq!(game_files_label(&b, "1-20-0"), "1.20.0");
    }

    #[test]
    fn a_picked_build_that_is_gone_is_named() {
        let b = vec![build("1-21-0", "1.21.0")];
        assert_eq!(
            game_files_label(&b, "1-19-0"),
            "none yet, this instance wants \"1-19-0\""
        );
    }
}

/// The pack name an instance was imported from, for the one line an instance card has. None when
/// the instance was not imported from a pack, so plain instances say nothing about packs.
fn pack_name(state: Option<kokomc_core::modpack::PackState>) -> Option<String> {
    let name = state?.name.trim().to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// The pack an instance was imported from, as "name version". The version is left out when the
/// record has none, so a pack without one does not read as "name ".
/// What the overview's "pack" row says: the recorded pack state when there is one, else the
/// platform an import came from, else that this instance was not made by a pack. A Technic or
/// ATLauncher import used to read "not from a pack" even though a pack made it.
fn pack_row(state: Option<kokomc_core::modpack::PackState>, source: &str) -> String {
    if let Some(label) = pack_label(state) {
        return label;
    }
    let source = source.trim();
    if source.is_empty() {
        "not from a pack".to_string()
    } else {
        source.to_string()
    }
}

fn pack_label(state: Option<kokomc_core::modpack::PackState>) -> Option<String> {
    let st = state?;
    let name = st.name.trim().to_string();
    let version = st.version.trim().to_string();
    if name.is_empty() {
        return None;
    }
    if version.is_empty() {
        Some(name)
    } else {
        Some(format!("{name} {version}"))
    }
}

/// One row for a single instance card or list line.
fn instance_row(i: &Instance) -> InstanceRow {
    // What kind of game this is. This, not the pack, is what the list's narrow version cell has
    // room for.
    let kind: &str = if i.is_bedrock() {
        "Bedrock"
    } else {
        i.config.loader.kind.label()
    };
    // A pack brings its own loader, so the card says the pack where a plain instance says the
    // loader. The overview row on the instance page adds the version. The pack name stays on the
    // card: in the list's cell it was cut to a fragment (a pack called "queuedemo8-a" read
    // "1.21.4 \u{00b7} queued..."), which looks like a state and hid the loader the cell is for.
    let loader: slint::SharedString = if i.is_bedrock() {
        kind.into()
    } else {
        match pack_name(kokomc_core::modpack::load_state(i)) {
            Some(p) => p.into(),
            None => kind.into(),
        }
    };
    let mc = i.config.mc_version.clone();
    // The list's version cell carries the loader when it is not vanilla: a modded instance must
    // never read as a vanilla one, and a vanilla row stays as short as it was.
    let version_cell = if kind == "Vanilla" {
        mc.clone()
    } else if mc.is_empty() {
        kind.to_string()
    } else {
        format!("{mc} \u{00b7} {kind}")
    };
    InstanceRow {
        id: i.id.clone().into(),
        name: i.config.name.clone().into(),
        mc: mc.into(),
        loader,
        version_cell: version_cell.into(),
        played: played(i.config.play_time_secs).into(),
    }
}

thread_local! {
    /// The instance this window is running right now. The last-launch record is not enough: it
    /// still says "running" after the launcher is closed or killed while a game ran, and a row
    /// then claimed a game was playing when nothing was.
    static RUNNING_NOW: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// A row must not say "never played" about the game in front of you. Play time is written when a
/// game exits, so a running instance reads as never played for the whole session.
fn mark_running(rows: &mut [InstanceRow], _root: &std::path::Path) {
    let running = RUNNING_NOW.with(|c| c.borrow().clone());
    if running.is_empty() {
        return;
    }
    for r in rows.iter_mut() {
        if r.id.as_str() == running {
            r.played = "playing now".into();
        }
    }
}

fn instance_rows(layout: &Layout) -> Vec<InstanceRow> {
    let mut rows: Vec<InstanceRow> = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .map(|i| instance_row(&i))
        .collect();
    mark_running(&mut rows, layout.root());
    rows
}

/// Instances that have been launched, most recent first, capped so the activity page
/// stays a short list.
fn recent_rows(layout: &Layout) -> Vec<InstanceRow> {
    let mut rows: Vec<(u64, InstanceRow)> = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .filter(|i| i.config.last_played > 0)
        .map(|i| (i.config.last_played, instance_row(&i)))
        .collect();
    rows.sort_by_key(|(t, _)| std::cmp::Reverse(*t));
    let mut out: Vec<InstanceRow> = rows.into_iter().take(8).map(|(_, r)| r).collect();
    mark_running(&mut out, layout.root());
    out
}

thread_local! {
    /// World folder the packs tab is toggling for. Kept across detail() reloads.
    static PACK_WORLD: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

thread_local! {
    /// The screenshots the shots tab is showing, by file name. Slint holds decoded images, not
    /// paths, so the page keeps the names to tell whether the folder has moved on.
    static SHOWN_SHOTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// The log file the logs tab is showing, by path, empty when it shows none. A session writes
    /// the log, so the tab has to notice the file appearing after the page was drawn.
    static SHOWN_LOG: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

thread_local! {
    /// The counts the delete sentence was last built from: worlds, mods and backups. All three can
    /// change while the page is open - a backup written from this page, a backup deleted on the
    /// backups page, a world the game saves - and the sentence has to follow them.
    static SHOWN_DEL_COUNTS: std::cell::RefCell<Option<(usize, usize, usize)>> =
        const { std::cell::RefCell::new(None) };
}

/// The selected world folder, falling back to the first world. Empty when there are none.
fn pack_world(ws: &[kokomc_core::bedrock_worlds::BWorld]) -> String {
    PACK_WORLD.with(|c| {
        let cur = c.borrow().clone();
        if ws.iter().any(|w| w.folder == cur) {
            return cur;
        }
        let first = ws.first().map(|w| w.folder.clone()).unwrap_or_default();
        *c.borrow_mut() = first.clone();
        first
    })
}

/// Bedrock world rows: folder in `a` (the actions key), display name in `b`.
fn b_world_rows(ws: &[kokomc_core::bedrock_worlds::BWorld]) -> Vec<Row> {
    ws.iter()
        .map(|x| Row {
            a: x.folder.clone().into(),
            b: x.name.clone().into(),
            c: size_text(x.size_bytes).into(),
            icon: slint::Image::default(),
            file: x.folder.clone().into(),
        })
        .collect()
}

/// Refresh the instance list and its "n total, account: x" subtitle together;
/// setting one without the other leaves the home page lying.
fn set_instance_list(w: &AppWindow, layout: &Layout) {
    let rows = instance_rows(layout);
    let n = rows.len();
    if let Some(m) = w
        .get_instances()
        .as_any()
        .downcast_ref::<VecModel<InstanceRow>>()
    {
        m.set_vec(rows);
    }
    w.set_home_sub(instances_label(n).into());
    set_footer_account(w, layout);
}

/// The account line in the footer: the name, and for a local profile the word "local" beside it, so
/// the footer cannot be read as an online account and "offline" keeps its one job, the network mode.
/// Set the footer's account line. Both the startup path and every later redraw come through here:
/// they used to compute it separately, so a fresh window said "account: hamdi" and the same window
/// said "account: hamdi (local)" after the first action that redrew the list.
fn set_footer_account(w: &AppWindow, layout: &Layout) {
    let rows = account_rows(layout);
    let acct = rows
        .iter()
        .find(|a| a.active)
        .or_else(|| rows.first())
        .map(footer_account_name)
        .unwrap_or_else(|| "no account".into());
    w.set_home_account(acct.into());
}

fn footer_account_name(a: &AccountRow) -> String {
    if a.kind == "local" {
        format!("{} (local)", a.name)
    } else {
        a.name.to_string()
    }
}

fn build_rows(root: &std::path::Path) -> Vec<Row> {
    kokomc_core::bedrock::list_games(root)
        .into_iter()
        .map(|b| Row {
            a: b.label.into(),
            b: b.id.into(),
            c: SharedString::new(),
            icon: slint::Image::default(),
            file: "".into(),
        })
        .collect()
}

/// The server page's list of set-up servers, and whether the name in the form is one of them.
/// Cheap enough to re-run on every keystroke in the name field.
/// How many version suggestions a version box shows. The new instance sheet grows by this many
/// rows, so a short list keeps the sheet a sane height.
const HIT_LIMIT: usize = 4;

/// Version ids to suggest for what has been typed so far, best match first, from the cached
/// manifest. An id that is exactly what was typed comes first: typing "1.21.1" used to suggest
/// 1.21.11 and 1.21.10 above it, so the one row that could be what the person meant was third and
/// Enter took a version they did not type. After that, ids that start with the query come before
/// ones that only contain it, and inside each group a plain release comes before a snapshot or an
/// old build. Nothing is filtered out by kind, so a number like `25` still reaches `25w01a`, and
/// `1.20` lists the releases first.
fn version_hits(
    manifest: &kokomc_core::meta::mojang::Manifest,
    query: &str,
    limit: usize,
) -> Vec<(String, &'static str)> {
    use kokomc_core::meta::mojang::VersionKind;
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        // An empty box shows nothing; the list appears once there is something to match.
        return Vec::new();
    }
    let kind_label = |k: &VersionKind| match k {
        VersionKind::Release => "release",
        VersionKind::Snapshot => "snapshot",
        _ => "old version",
    };
    // rank: 0 release, 1 snapshot, 2 old build; a prefix match sorts before a contains match.
    let rank = |k: &VersionKind| match k {
        VersionKind::Release => 0,
        VersionKind::Snapshot => 1,
        _ => 2,
    };
    let mut scored: Vec<(u8, usize, &kokomc_core::meta::mojang::ManifestEntry)> = Vec::new();
    for (i, v) in manifest.versions.iter().enumerate() {
        let id = v.id.to_lowercase();
        let group = if id == q {
            0
        } else if id.starts_with(&q) {
            1
        } else if id.contains(&q) {
            2
        } else {
            continue;
        };
        scored.push((group, i, v));
    }
    scored.sort_by_key(|(group, i, v)| (*group, rank(&v.kind), *i));
    scored
        .into_iter()
        .take(limit)
        .map(|(_, _, v)| (v.id.clone(), kind_label(&v.kind)))
        .collect()
}

fn hit_rows(hits: Vec<(String, &'static str)>) -> Vec<Row> {
    hits.into_iter()
        .map(|(id, kind)| Row {
            a: id.into(),
            b: kind.into(),
            c: SharedString::new(),
            icon: slint::Image::default(),
            file: "".into(),
        })
        .collect()
}

/// The page's note when the download stopped because the instance's version is not in the
/// version list at all: nothing can install on it, and the way out is the version field above.
fn version_missing_page_note(opening: &str, mc: &str, then: &str) -> String {
    format!(
        "{opening}: {mc} is not in the version list, so nothing can install on it. change the version above to one the list carries, then {then}."
    )
}

/// Fetch the version list once and keep it in the cache, so the version boxes have something to
/// suggest even when the launcher has never downloaded a game.
fn fetch_manifest(
    root: &std::path::Path,
    concurrency: usize,
    rules: kokomc_core::settings::NetRules,
) -> Option<kokomc_core::meta::mojang::Manifest> {
    let _ = std::fs::create_dir_all(root.join("cache"));
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    let dl = kokomc_core::download::Downloader::new(
        concurrency,
        concat!(
            "kokomc/",
            env!("KOKOMC_VERSION"),
            " (https://github.com/74mdi/kokomc)"
        ),
        rules,
    )
    .ok()?;
    let inst = kokomc_core::install::Installer::new(kokomc_core::layout::Layout::new(root), dl);
    rt.block_on(inst.manifest()).ok()
}

/// Download the version list once, then fill the box that was waiting for it with whatever it
/// holds by then. Safe to call on every keystroke: only one download runs at a time.
fn kick_version_fetch(
    weak: slint::Weak<AppWindow>,
    root: std::path::PathBuf,
    conc: usize,
    fetching: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pending: std::sync::Arc<std::sync::atomic::AtomicI32>,
) {
    if fetching.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let rules = Settings::load(&root.join("settings.toml"))
            .unwrap_or_default()
            .net_rules();
        let manifest = fetch_manifest(&root, conc, rules);
        fetching.store(false, std::sync::atomic::Ordering::SeqCst);
        let which = pending.swap(0, std::sync::atomic::Ordering::SeqCst);
        let Some(m) = manifest else { return };
        if which == 0 {
            return;
        }
        let _ = weak.upgrade_in_event_loop(move |w| {
            let now = match which {
                1 => w.get_new_mc().to_string(),
                2 => w.get_d_edit_mc().to_string(),
                _ => w.get_srv_mc().to_string(),
            };
            show_hits(&w, &m, &now, which);
        });
    });
}

/// Fill a version box's suggestion list. The first row starts highlighted so Enter picks it.
fn show_hits(
    w: &AppWindow,
    manifest: &kokomc_core::meta::mojang::Manifest,
    query: &str,
    which: i32,
) {
    let rows = hit_rows(version_hits(manifest, query, HIT_LIMIT));
    let sel = if rows.is_empty() { -1 } else { 0 };
    w.set_ver_for(which);
    w.set_ver_hits(ModelRc::from(Rc::new(VecModel::from(rows))));
    w.set_ver_sel(sel);
}

/// The newest release in the cached Mojang manifest, if the launcher ever fetched it.
/// What "newest" says when the fetch it makes comes back empty-handed: the version it was about to
/// use is still the one from the old list, and the sentence says which list and when it was written.
/// Apply one of the settings page's number rows, and say what was kept when the box asked for
/// something the row will not hold. Each of these rows has a floor and some have a ceiling, and the
/// handler used to save the clamped number while the box kept showing the typed one, so the page
/// said 0 while the app held 1. Returns whether the key is one of these rows, and the sentence for
/// the toast when the saved number is not the typed one.
/// Bring a stored number that its own row will not hold back into range, and say what moved. The
/// rows clamp what is typed; nothing clamped what is stored, so a file edited by hand or written by
/// an older build could leave downloads at 0 while the box showed 0 and the downloader got 0.
fn settings_range_fix(s: &mut Settings) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if !(1..=32).contains(&s.download_concurrency) {
        let was = s.download_concurrency;
        s.download_concurrency = s.download_concurrency.clamp(1, 32);
        parts.push(format!(
            "downloads at once was stored as {was}, and the row keeps 1 to 32, so it is {} now",
            s.download_concurrency
        ));
    }
    if s.default_max_mem_mb < 512 {
        let was = s.default_max_mem_mb;
        s.default_max_mem_mb = 512;
        parts.push(format!(
            "the largest memory was stored as {was} MB, and the row keeps 512 MB and up, so it is 512 now"
        ));
    }
    if s.default_min_mem_mb < 128 || s.default_min_mem_mb > s.default_max_mem_mb {
        let was = s.default_min_mem_mb;
        s.default_min_mem_mb = s.default_min_mem_mb.clamp(128, s.default_max_mem_mb);
        parts.push(format!(
            "the smallest memory was stored as {was} MB, and the row keeps 128 MB to {}, so it is {} now",
            s.default_max_mem_mb, s.default_min_mem_mb
        ));
    }
    if parts.is_empty() {
        None
    } else {
        Some(format!("{}.", parts.join("; ")))
    }
}

/// Add an offline profile to this data dir, with the model's own checks: a name of 3 to 16 letters,
/// digits or underscores, and no second profile with the same name. The answer is what the page
/// keeps or steps forward on.
/// Make the named account the active one, and refuse when the name does not resolve. This used to
/// look the name up and fall back to an empty uuid, so a name the list did not carry cleared the
/// active account instead of saying so. It was only ever called with a name the page had just drawn,
/// which is a fact about today's callers and not a property of the function.
fn switch_account(layout: &Layout, name: &str) -> Result<(), String> {
    let path = layout.accounts_file();
    Accounts::load(&path)
        .and_then(|mut a| {
            let uuid = a.find(name)?.uuid.clone();
            a.set_active(&uuid);
            a.save(&path)
        })
        .map_err(|e| e.to_string())
}

fn add_offline_profile(layout: &Layout, name: &str) -> Result<(), String> {
    let path = layout.accounts_file();
    Accounts::load(&path)
        .and_then(|mut a| {
            a.add_offline(name)?;
            a.save(&path)
        })
        .map_err(|e| e.to_string())
}

fn num_setting_apply(key: &str, typed: f32, s: &mut Settings) -> (bool, Option<String>) {
    let n = typed.max(0.0) as u32;
    match key {
        "default_min_mem_mb" => {
            s.default_min_mem_mb = n.clamp(128, s.default_max_mem_mb.max(128));
            let kept = s.default_min_mem_mb;
            (
                true,
                (kept != n).then(|| {
                    format!(
                        "the smallest memory is 128 to {} MB, saved {kept}",
                        s.default_max_mem_mb
                    )
                }),
            )
        }
        "default_max_mem_mb" => {
            s.default_max_mem_mb = n.max(s.default_min_mem_mb).max(512);
            let kept = s.default_max_mem_mb;
            (
                true,
                (kept != n).then(|| {
                    format!(
                        "the largest memory is {} MB and up, saved {kept}",
                        s.default_min_mem_mb.max(512)
                    )
                }),
            )
        }
        "download_concurrency" => {
            s.download_concurrency = (n as usize).clamp(1, 32);
            let kept = s.download_concurrency;
            (
                true,
                (kept as u32 != n).then(|| format!("downloads at once is 1 to 32, saved {kept}")),
            )
        }
        _ => (false, None),
    }
}

fn newest_failed_note(cached: &str, date: Option<String>) -> String {
    let cached = cached.trim();
    match (cached.is_empty(), date) {
        (false, Some(d)) => format!(
            "the list could not be refreshed, so the newest here is still {cached} from the list cached on {d}. type a version instead if you know the one you want."
        ),
        (false, None) => format!(
            "the list could not be refreshed, so the newest here is still {cached}, from a list whose date this machine cannot read. type a version instead if you know the one you want."
        ),
        (true, _) => "the list could not be refreshed and this machine has no cached list, so there is no newest to offer. type a version such as 1.21.8.".to_string(),
    }
}

fn cached_newest_release(cache: &std::path::Path) -> Option<String> {
    let text = std::fs::read_to_string(cache.join("version_manifest.json")).ok()?;
    let m = kokomc_core::meta::mojang::Manifest::parse(&text).ok()?;
    let id = m.latest.release.trim().to_string();
    if id.is_empty() {
        None
    } else {
        Some(id)
    }
}

/// Whether the cached Mojang manifest lists this version.
///
/// `None` means there is no cached list, which is a first run with no network: creating an instance
/// has to work there too, so that case is never a refusal. `Some(false)` means the list is here and
/// does not carry the version, and an instance on a version that is not in the list cannot install.
fn cached_has_version(cache: &std::path::Path, mc: &str) -> Option<bool> {
    let text = std::fs::read_to_string(cache.join("version_manifest.json")).ok()?;
    let m = kokomc_core::meta::mojang::Manifest::parse(&text).ok()?;
    Some(m.versions.iter().any(|v| v.id == mc))
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The date on the cached version list, read from the cache file itself.
///
/// `None` when the file is not there or cannot say, and the note then says the list carries no date.
/// A note that invents a date would be worse than one that admits it has none.
fn cached_list_date(cache: &std::path::Path) -> Option<String> {
    let meta = std::fs::metadata(cache.join("version_manifest.json")).ok()?;
    let secs = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;
    Some(list_date_in(secs, &chrono::Local))
}

/// The cached list's date in a named zone: "3 December 2026". Same reason as stamp_text_in - the
/// person reads their own calendar, and a test can pin the answer with a fixed offset.
fn list_date_in<Tz: chrono::TimeZone>(secs: i64, tz: &Tz) -> String {
    use chrono::{Datelike, TimeZone};
    match tz.timestamp_opt(secs, 0).single() {
        Some(t) => format!(
            "{} {} {}",
            t.day(),
            MONTHS[(t.month() as usize - 1).min(11)],
            t.year()
        ),
        // No local clock: name the one the number came from.
        None => match chrono::Utc.timestamp_opt(secs, 0).single() {
            Some(t) => format!(
                "{} {} {} UTC",
                t.day(),
                MONTHS[(t.month() as usize - 1).min(11)],
                t.year()
            ),
            None => "an unknown date".to_string(),
        },
    }
}

/// What the sheet says when a typed version is not in the cached list: the problem, how old the list
/// is, and both ways out.
fn version_unknown_note(mc: &str, date: Option<String>) -> String {
    let when = match date {
        Some(d) => format!("this machine cached on {d}"),
        None => "this machine cached, and that file carries no date".to_string(),
    };
    format!(
        "{mc} is not in the version list {when}, so an instance on it could not install. refresh the list, or use {mc} anyway."
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod offline_add_tests {
    use super::*;

    fn layout(tag: &str) -> Layout {
        let dir = std::env::temp_dir().join(format!("kokomc-offline-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        Layout::new(dir)
    }

    #[test]
    fn a_name_the_model_refuses_is_an_error_the_page_can_keep_the_text_for() {
        let l = layout("refuse");
        let err = add_offline_profile(&l, "ab").expect_err("two letters is not a player name");
        assert!(err.contains("3-16"), "{err}");
        let err = add_offline_profile(&l, "ste ve").expect_err("a space is not allowed");
        assert!(err.contains("3-16"), "{err}");
    }

    #[test]
    fn switching_to_a_name_the_list_does_not_carry_is_refused_and_changes_nothing() {
        let l = layout("switch");
        add_offline_profile(&l, "steve").expect("the profile is added");
        switch_account(&l, "steve").expect("the name resolves");
        let err = switch_account(&l, "nobody").expect_err("an unknown name is not a switch");
        assert!(
            err.contains("nobody") || err.contains("no account"),
            "{err}"
        );
        let active = Accounts::load(&l.accounts_file())
            .expect("load")
            .active
            .clone();
        let steve = Accounts::load(&l.accounts_file())
            .expect("load")
            .accounts
            .iter()
            .find(|r| r.name == "steve")
            .expect("steve is there")
            .uuid
            .clone();
        assert_eq!(active, steve, "the active account did not move");
        let _ = std::fs::remove_dir_all(l.root());
    }

    #[test]
    fn a_second_profile_with_the_same_name_is_refused() {
        let l = layout("dupe");
        add_offline_profile(&l, "steve").expect("the first one is added");
        let err = add_offline_profile(&l, "Steve").expect_err("names are matched without case");
        assert!(err.contains("already exists"), "{err}");
        let _ = std::fs::remove_dir_all(l.root());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod settings_number_tests {
    use super::*;

    fn tmp_dir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("kokomc-numtest-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("temp dir");
        d
    }

    #[test]
    fn every_row_saves_what_it_puts_in_the_box() {
        let dir = tmp_dir("rows");
        let path = dir.join("settings.toml");
        for (key, typed, want) in [
            ("download_concurrency", 0.0, 1usize),
            ("default_max_mem_mb", 16.0, 512),
            ("default_min_mem_mb", 99999.0, 4096),
        ] {
            let mut s = Settings {
                default_max_mem_mb: 4096,
                ..Settings::default()
            };
            let (handled, note) = num_setting_apply(key, typed, &mut s);
            assert!(handled, "{key}");
            assert!(note.is_some(), "{key} was corrected and must say so");
            let box_text = match key {
                "download_concurrency" => s.download_concurrency.to_string(),
                "default_min_mem_mb" => s.default_min_mem_mb.to_string(),
                _ => s.default_max_mem_mb.to_string(),
            };
            s.save(&path).expect("save");
            let back = Settings::load(&path).expect("load");
            let on_disk = match key {
                "download_concurrency" => back.download_concurrency,
                "default_min_mem_mb" => back.default_min_mem_mb as usize,
                _ => back.default_max_mem_mb as usize,
            };
            assert_eq!(box_text, on_disk.to_string(), "{key}: box and file agree");
            assert_eq!(on_disk, want, "{key}: the row keeps the stored number");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_stored_number_out_of_range_is_fixed_on_load_and_said_out_loud() {
        let mut s = Settings {
            download_concurrency: 0,
            default_max_mem_mb: 64,
            default_min_mem_mb: 4096,
            ..Settings::default()
        };
        let note = settings_range_fix(&mut s).expect("out of range values are reported");
        assert_eq!(s.download_concurrency, 1);
        assert_eq!(s.default_max_mem_mb, 512);
        assert_eq!(s.default_min_mem_mb, 512);
        assert!(note.contains("downloads at once was stored as 0"), "{note}");
        assert!(
            note.contains("the largest memory was stored as 64 MB"),
            "{note}"
        );
        let mut ok = Settings::default();
        assert!(
            settings_range_fix(&mut ok).is_none(),
            "a sane file says nothing"
        );
    }

    #[test]
    fn a_number_the_row_will_not_hold_is_saved_and_named_in_the_box() {
        let mut s = Settings::default();
        let (handled, note) = num_setting_apply("download_concurrency", 0.0, &mut s);
        assert!(handled);
        assert_eq!(s.download_concurrency, 1);
        let note = note.expect("a corrected number says so");
        assert!(note.contains("saved 1"), "{note}");
        assert!(note.contains("1 to 32"), "{note}");
    }

    #[test]
    fn a_number_the_row_holds_is_saved_without_a_sentence() {
        let mut s = Settings::default();
        let (handled, note) = num_setting_apply("download_concurrency", 8.0, &mut s);
        assert!(handled);
        assert_eq!(s.download_concurrency, 8);
        assert!(note.is_none());
    }

    #[test]
    fn a_memory_row_pushes_the_other_end_of_the_range() {
        let mut s = Settings {
            default_max_mem_mb: 4096,
            ..Settings::default()
        };
        let (_, note) = num_setting_apply("default_min_mem_mb", 999.0, &mut s);
        assert_eq!(s.default_min_mem_mb, 999);
        assert!(note.is_none(), "999 is inside 128 to 4096");
        let (_, note) = num_setting_apply("default_min_mem_mb", 99999.0, &mut s);
        assert_eq!(s.default_min_mem_mb, 4096);
        assert!(note.expect("corrected").contains("saved 4096"));
    }

    #[test]
    fn an_unknown_key_is_not_handled_and_changes_nothing() {
        let mut s = Settings::default();
        let before = s.clone();
        let (handled, note) = num_setting_apply("not_a_setting", 5.0, &mut s);
        assert!(!handled);
        assert!(note.is_none());
        assert!(s == before);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod newest_release_tests {
    use super::cached_newest_release;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("kokomc-manifest-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    #[test]
    fn a_version_the_list_does_not_carry_is_not_allowed() {
        let dir = scratch("hasver");
        std::fs::write(
            dir.join("version_manifest.json"),
            r#"{"latest":{"release":"1.21.4","snapshot":"24w44a"},
                "versions":[
                  {"id":"1.21.4","type":"release","url":"u","sha1":"s","releaseTime":"2024-12-03T10:12:57+00:00"},
                  {"id":"1.20.1","type":"release","url":"u","sha1":"s","releaseTime":"2023-06-12T13:25:51+00:00"}
                ]}"#,
        )
        .expect("manifest");
        assert_eq!(super::cached_has_version(&dir, "1.21.4"), Some(true));
        assert_eq!(
            super::cached_has_version(&dir, "9.99.99"),
            Some(false),
            "a version the list does not carry can never install"
        );
        let empty = scratch("hasver-none");
        assert_eq!(
            super::cached_has_version(&empty, "1.21.4"),
            None,
            "no cached list means no refusal, so a first run offline still works"
        );
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&empty);
    }

    #[test]
    fn the_note_names_the_version_the_list_and_the_way_out() {
        let with_date = super::version_unknown_note("9.99.99", Some("12 December 2025".into()));
        assert!(with_date.contains("9.99.99"), "{with_date}");
        assert!(with_date.contains("12 December 2025"), "{with_date}");
        assert!(with_date.contains("refresh the list"), "{with_date}");
        assert!(with_date.contains("use 9.99.99 anyway"), "{with_date}");
        let no_date = super::version_unknown_note("9.99.99", None);
        assert!(
            no_date.contains("no date"),
            "a list with no date says so instead of inventing one: {no_date}"
        );
    }

    #[test]
    fn the_download_line_and_the_play_line_name_the_same_fact() {
        let dl = super::version_missing_page_note(
            "the download for held did not finish",
            "9.99.99",
            "press download files again",
        );
        let play =
            super::version_missing_page_note("held did not start", "9.99.99", "press play again");
        for line in [&dl, &play] {
            assert!(line.contains("9.99.99 is not in the version list"));
            assert!(line.contains("nothing can install on it"));
            assert!(line.contains("change the version above to one the list carries"));
        }
        assert!(dl.ends_with("press download files again."));
        assert!(play.ends_with("press play again."));
    }

    #[test]
    fn the_newest_note_says_what_it_still_has_and_when_that_list_was_written() {
        let with_date = super::newest_failed_note("1.21.8", Some("12 December 2025".into()));
        assert!(with_date.contains("still 1.21.8"));
        assert!(with_date.contains("cached on 12 December 2025"));
        let no_date = super::newest_failed_note("1.21.8", None);
        assert!(no_date.contains("cannot read"));
        let empty = super::newest_failed_note("", Some("12 December 2025".into()));
        assert!(empty.contains("no cached list"));
        assert!(empty.contains("type a version such as 1.21.8"));
    }

    #[test]
    fn the_cached_list_date_is_the_files_own() {
        let dir = scratch("listdate");
        assert_eq!(
            super::cached_list_date(&dir),
            None,
            "no file, no date, and the note says so"
        );
        let f = dir.join("version_manifest.json");
        std::fs::write(&f, "{}").expect("cache file");
        let got = super::cached_list_date(&dir).expect("a date from a file that exists");
        assert!(
            got.split(' ').count() == 3 && got.ends_with(char::is_numeric),
            "day month year: {got}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_the_release_from_a_cached_manifest() {
        let dir = scratch("ok");
        let json = r#"{"latest":{"release":"1.21.8","snapshot":"25w01a"},"versions":[]}"#;
        std::fs::write(dir.join("version_manifest.json"), json).expect("manifest");
        assert_eq!(cached_newest_release(&dir), Some("1.21.8".to_string()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_cache_means_no_default() {
        let dir = scratch("none");
        assert_eq!(cached_newest_release(&dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_cache_does_not_take_the_page_down() {
        let dir = scratch("broken");
        std::fs::write(dir.join("version_manifest.json"), "not json").expect("manifest");
        assert_eq!(cached_newest_release(&dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Say on the page when a server for this name is already answering.
///
/// A server started outside this window holds the port and the world lock, so start would fail with
/// nothing on the page to explain it. The port is the part of that state a second process can check
/// without the first one's pid. This runs on every refresh and on every selection: the page draws
/// before a name is chosen, so a probe that only ran on refresh never saw the server the person
/// picked, and 0.1.118 shipped that way.
fn srv_elsewhere_text(root: &std::path::Path, name: &str) -> String {
    let dir = root.join("servers").join(name);
    if let Some(p) = kokomc_core::localserver::already_up(&dir) {
        return format!(
            "port {p}, which {name} is set to use, is already answering. this window did not start that server, so it cannot stop it: stop it where it was started. start here would fail on the port."
        );
    }
    // Up but not listening yet. The process holds the world from the moment it starts and opens its
    // port later, so the port probe says no while a start from here would still die on the world
    // lock. The lock is the earlier of the two signals and the one worth showing.
    if kokomc_core::localserver::world_lock(&dir) == kokomc_core::localserver::WorldLock::Held {
        return srv_world_busy_text(name, kokomc_core::localserver::server_port(&dir));
    }
    String::new()
}

/// What the page says when a server is using the world but has not answered on its port yet.
fn srv_world_busy_text(name: &str, port: u16) -> String {
    format!(
        "a server for {name} is using this world right now but is not answering on port {port} yet: it is still starting, or it is running somewhere this window cannot see. start here would fail on the world lock, so wait for it to open the port, or stop it where it runs."
    )
}

fn srv_probe_elsewhere(w: &AppWindow, root: &std::path::Path, name: &str) {
    w.set_srv_elsewhere(srv_elsewhere_text(root, name).into());
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod srv_busy_tests {
    use super::srv_elsewhere_text;

    /// A server that is up but has not opened its port yet holds the world, and the page has to say
    /// so before the port probe can: this is the press that used to die on the world lock.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_server_holding_the_world_is_named_before_its_port_opens() {
        let root = std::env::temp_dir().join(format!("kokomc-busy-{}", std::process::id()));
        let dir = root.join("servers").join("alpha");
        std::fs::create_dir_all(dir.join("world")).expect("fixture world folder");
        std::fs::write(dir.join("server.properties"), "server-port=25599\n")
            .expect("fixture server.properties");
        assert_eq!(
            srv_elsewhere_text(&root, "alpha"),
            "",
            "nothing running, so nothing to say"
        );
        let held = std::fs::File::create(dir.join("world").join("session.lock"))
            .expect("fixture session.lock");
        let line = srv_elsewhere_text(&root, "alpha");
        assert!(
            line.contains("is using this world right now"),
            "the page has to name the world, not the port: {line}"
        );
        assert!(line.contains("25599"), "and the port it will open: {line}");
        drop(held);
        assert_eq!(
            srv_elsewhere_text(&root, "alpha"),
            "",
            "the lock is free again, so the page goes quiet"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// Whether the page should move to the port line it is about to draw.
///
/// Only a line a person's own pick or press brought up moves the page: a refresh draws the page
/// someone is already reading and has to leave it where they put it, so srv_refresh never calls
/// srv_reveal and this only has to answer whether there is a line to show.
fn reveal_wanted(now: &str) -> bool {
    !now.is_empty()
}

/// Ask the page to bring the port line into view. Called from the pick, the press and an edit of
/// the name, never from a refresh.
///
/// The ask is one frame late on purpose: the page's height has to include the line before the
/// offset is worked out, and a property set in the same turn as the line still measures the page
/// without it, which scrolled nowhere.
fn srv_reveal(w: &AppWindow) {
    if !reveal_wanted(&w.get_srv_elsewhere()) {
        return;
    }
    let weak = w.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(60), move || {
        if let Some(w) = weak.upgrade() {
            w.set_srv_reveal_now(true);
        }
    });
}

#[cfg(test)]
mod reveal_tests {
    use super::reveal_wanted;

    #[test]
    fn the_page_moves_only_when_there_is_a_line_to_show() {
        // a pick or a press that brings the line up: the page has to show it
        assert!(reveal_wanted(
            "port 25571, which alpha is set to use, is already answering."
        ));
        // a pick of a server whose port is free: nothing to show, so nothing moves
        assert!(!reveal_wanted(""));
    }
}

fn srv_refresh(w: &AppWindow, root: &std::path::Path) {
    use kokomc_core::localserver as ls;
    let servers = ls::list(&root.join("servers"));
    let name = w.get_srv_name().trim().to_string();
    let row = |e: &ls::Entry| Row {
        a: e.name.clone().into(),
        b: if e.mc.is_empty() {
            "-".to_string()
        } else {
            e.mc.clone()
        }
        .into(),
        c: ls::kind_label(e.kind).into(),
        icon: slint::Image::default(),
        file: "".into(),
    };
    let rows: Vec<Row> = servers.iter().map(row).collect();
    w.set_srv_ready(servers.iter().any(|e| e.name == name));
    srv_probe_elsewhere(w, root, &name);
    // The version the server with this name is already on, empty when the name is free. set up writes
    // into that folder, so this is what tells a replacement from a new server.
    w.set_srv_same_name_mc(
        servers
            .iter()
            .find(|e| e.name == name)
            .map(|e| e.mc.clone())
            .unwrap_or_default()
            .into(),
    );
    // The toggle mirrors the disk: an accepted EULA is a fact, and a name with no server
    // behind it must never look accepted, or set up would write eula.txt for the user.
    w.set_srv_eula(servers.iter().any(|e| e.name == name && e.eula));
    if let Some(m) = w.get_srv_list().as_any().downcast_ref::<VecModel<Row>>() {
        m.set_vec(rows);
    } else {
        w.set_srv_list(ModelRc::from(Rc::new(VecModel::from(rows))));
    }
}

/// The instances page filter: name, version or loader, case-insensitive.
fn filter_instances(rows: Vec<InstanceRow>, q: &str) -> Vec<InstanceRow> {
    let q = q.to_lowercase();
    rows.into_iter()
        .filter(|r| {
            q.is_empty()
                || r.name.to_lowercase().contains(&q)
                || r.mc.to_lowercase().contains(&q)
                || r.loader.to_lowercase().contains(&q)
        })
        .collect()
}

fn instances_label(n: usize) -> String {
    kokomc_core::util::count(n, "instance", "instances")
}

/// The list header while a filter is on. A filtered list that still says "4 instances" over one
/// row reads like a miscount, so it says how many of how many it is showing.
fn instances_label_filtered(shown: usize, total: usize) -> String {
    if shown == total {
        instances_label(total)
    } else {
        format!("{shown} of {}", instances_label(total))
    }
}

/// What to say after a sign-in child exits.
///
/// The exit code alone is not evidence that an account landed. The page used to say "signed in. That
/// account is ready to use." whenever the child returned zero, even when the account list had gained
/// nothing - a result reported that was never observed.
fn login_message(ok: bool, last: &str, why: &str, before: usize, after: usize) -> String {
    if ok {
        if after <= before {
            return format!(
                "the sign-in finished but no account was added: the list still has {}. press sign in again, and check that the launcher is looking at the same data folder.",
                kokomc_core::util::count(after, "account", "accounts")
            );
        }
        return if last.trim().is_empty() {
            "signed in. That account is ready to use.".to_string()
        } else {
            format!("{last}. That account is ready to use.")
        };
    }
    if why.contains("client id") {
        "sign-in needs a Microsoft client id. Paste one in settings, then press sign in again."
            .to_string()
    } else {
        format!("sign-in did not finish: {why}")
    }
}

fn account_rows(layout: &Layout) -> Vec<AccountRow> {
    let Ok(a) = Accounts::load(&layout.accounts_file()) else {
        return Vec::new();
    };
    a.accounts
        .iter()
        .map(|r| AccountRow {
            uuid: r.uuid.clone().into(),
            name: r.name.clone().into(),
            kind: match r.kind {
                // "local" for the profile, so "offline" keeps its one job: the network mode. A
                // person who adds a local profile and then reads "offline mode is on" was reading
                // one word doing two jobs and going looking for a setting they never set.
                AccountKind::Offline => "local",
                AccountKind::Microsoft => "microsoft",
            }
            .into(),
            active: a.active == r.uuid,
        })
        .collect()
}

/// The Java major and path from the child's "starting with Java 25 (/path)" line.
fn java_from_start_line(line: &str) -> Option<(i32, String)> {
    let rest = line.trim().strip_prefix("starting with Java ")?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    let major: i32 = digits.parse().ok()?;
    let path = rest
        .split_once('(')
        .map(|(_, p)| p.trim_end().trim_end_matches(')').to_string())
        .unwrap_or_default();
    Some((major, path))
}

/// Read the Java this machine has, off the UI thread, and land it on the page as a major number
/// (-1 while unknown). Run again after a server start: starting one can install a managed Java,
/// which changes the answer the page gives.
fn kick_java_probe(weak: slint::Weak<AppWindow>, root: std::path::PathBuf) {
    std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(_) => return,
        };
        let layout = kokomc_core::layout::Layout::new(root);
        let found = rt.block_on(kokomc_core::java::detect(&layout));
        let best = found.iter().map(|j| j.major).max().unwrap_or(0);
        let _ = weak.upgrade_in_event_loop(move |w| {
            w.set_java_installed(i32::try_from(best).unwrap_or(-1));
        });
    });
}

/// Run `kokomc local-server ...` as a child and stream its last line into the
/// server page. `stdin_slot` keeps the child's stdin so "stop" can type `stop`.
/// A job the server page starts as a child process.
///
/// Whether a job downloads is a property of the job, not a string compared at the door. It used to
/// be a list of verbs, and that list named "start" while the start job passes "run", so starting a
/// server was never refused: the guard was there, and the thing it guarded went past it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SrvJob {
    /// Fetches the server jar for the version and kind.
    Setup,
    /// Fetches Geyser so Bedrock players can join.
    Geyser,
    /// Starts the server, and fetches a Java runtime first when this machine has none for it.
    Start,
}

impl SrvJob {
    fn arg(&self) -> &'static str {
        match self {
            SrvJob::Setup => "setup",
            SrvJob::Geyser => "geyser",
            SrvJob::Start => "run",
        }
    }

    /// The purpose the offline guard reads. Every variant here downloads, so every variant answers;
    /// a new one cannot be added without answering, because this match has no catch-all.
    fn purpose(&self) -> NetPurpose {
        match self {
            SrvJob::Setup | SrvJob::Geyser | SrvJob::Start => NetPurpose::ServerFiles,
        }
    }
}

fn srv_spawn(
    w: &AppWindow,
    root: std::path::PathBuf,
    job: SrvJob,
    rest: Vec<String>,
    running: bool,
    stdin_slot: std::sync::Arc<std::sync::Mutex<Option<std::process::ChildStdin>>>,
) {
    // The refusal is asked here, at the press, and asked again inside the child's downloader, which
    // is the copy that cannot be bypassed.
    if let Some(why) = net_refusal(&Layout::new(root.clone()), job.purpose()) {
        w.set_srv_status(why.into());
        return;
    }
    let mut args = vec![job.arg().to_string()];
    args.extend(rest);
    // One server job at a time. The page has one status line and one stdin slot, and that slot is how
    // "stop" reaches the server, so a second child would take the first one's stop away; for a set up
    // it also means two processes writing the same server.jar.part at once. Two presses on set up
    // started exactly that.
    if stdin_slot.lock().map(|g| g.is_some()).unwrap_or(false) {
        w.set_srv_status(srv_busy(job.arg()).into());
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let weak = w.as_weak();
    w.set_srv_status("working...".into());
    if running {
        w.set_srv_running(true);
        // A start can install a Java this machine did not have, so the page's answer to "will this
        // version run here" is worth asking again.
        kick_java_probe(w.as_weak(), root.clone());
    }
    // The failure text names the server it was about, and the thread below owns everything else.
    let name_for_fail = args.get(1).cloned().unwrap_or_default();
    std::thread::spawn(move || {
        let mut cmd = kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
        cmd.arg("--data-dir")
            .arg(&root)
            .arg("local-server")
            .args(&args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let _ = weak.upgrade_in_event_loop(move |w| {
                    w.set_srv_status(e.to_string().into());
                    w.set_srv_running(false);
                });
                return;
            }
        };
        if let Ok(mut g) = stdin_slot.lock() {
            *g = child.stdin.take();
        }
        let err = child.stderr.take();
        let err_t = std::thread::spawn(move || {
            use std::io::Read;
            let mut s = String::new();
            if let Some(mut e) = err {
                let _ = e.read_to_string(&mut s);
            }
            s
        });
        use std::io::BufRead;
        let mut last = String::new();
        if let Some(out) = child.stdout.take() {
            for line in std::io::BufReader::new(out).lines() {
                let Ok(line) = line else { break };
                last = line.clone();
                // "starting with Java 25 (/path)" is the Java this server is actually running on,
                // which can be a managed build fetched a moment ago. The page has to answer from
                // that, not from whatever the startup probe saw, or it keeps saying it is about to
                // fetch a Java that is already running the server.
                if let Some((major, path)) = java_from_start_line(&line) {
                    let weak2 = weak.clone();
                    let _ = weak2.upgrade_in_event_loop(move |w| {
                        if major > w.get_java_installed() {
                            w.set_java_installed(major);
                        }
                        w.set_srv_java_used(format!("running on Java {major} from {path}").into());
                    });
                }
                let _ = weak.upgrade_in_event_loop(move |w| w.set_srv_status(line.into()));
            }
        }
        let ok = child.wait().map(|s| s.success()).unwrap_or(false);
        // Only the child that was the server changes whether the server is running. geyser and set up
        // are one-off jobs: when they exit, a server they were not running is still up, and flipping
        // the page back to "start" would hide stop and let the next press collide on the port.
        let was_run = running;
        if let Ok(mut g) = stdin_slot.lock() {
            *g = None;
        }
        let errtxt = err_t.join().unwrap_or_default();
        // The world lock is the failure this page could not explain on a platform it cannot probe:
        // the server's own words say it, so the page repeats them instead of a bare failure line.
        let held_world = !ok
            && kokomc_core::localserver::world_lock_failure(&format!("{last}\n{errtxt}"))
            && kokomc_core::localserver::already_up(&root.join("servers").join(&name_for_fail))
                .is_none();
        let msg = if ok {
            format!("done: {last}")
        } else if held_world {
            format!(
                "a server for {name_for_fail} is already using this world: it holds the world lock, so this start could not take it. stop it where it runs, then start here."
            )
        } else {
            let e = errtxt.lines().last().unwrap_or("").trim();
            let e = e.strip_prefix("error: ").unwrap_or(e).to_string();
            format!("failed: {}", if e.is_empty() { last } else { e })
        };
        let _ = weak.upgrade_in_event_loop(move |w| {
            if was_run {
                w.set_srv_java_used(slint::SharedString::new());
                w.set_srv_running(false);
            }
            w.set_srv_status(msg.into());
            srv_refresh(&w, &root);
        });
    });
}

/// What this app opens at when nothing has been saved: the size its layout is designed for.
const FIRST_W: f32 = 980.0;
const FIRST_H: f32 = 640.0;

/// The first size of the window: what the app prefers, cut down to the display when the display is
/// smaller, so no control opens off the screen.
fn first_size(want: (f32, f32), avail: Option<(f32, f32)>) -> (f32, f32) {
    match avail {
        Some((aw, ah)) => (want.0.min(aw), want.1.min(ah)),
        None => want,
    }
}

/// The display the window is on, in logical pixels, when the backend can say.
fn screen_size(w: &AppWindow) -> Option<(f32, f32)> {
    use slint::winit_030::WinitWindowAccessor;
    let mut out = None;
    let _ = w.window().with_winit_window(|ww| {
        let m = ww
            .current_monitor()
            .or_else(|| ww.available_monitors().next());
        if let Some(m) = m {
            let size = m.size();
            let scale = m.scale_factor() as f32;
            out = Some((size.width as f32 / scale, size.height as f32 / scale));
        }
    });
    out
}

#[cfg(test)]
mod first_size_tests {
    use super::first_size;

    #[test]
    fn a_window_never_opens_wider_than_the_display() {
        // a small display cuts the window down: this is the 820 px screen the button fell off
        assert_eq!(
            first_size((980.0, 640.0), Some((820.0, 700.0))),
            (820.0, 640.0)
        );
        // a display with room leaves the preferred size alone
        assert_eq!(
            first_size((980.0, 640.0), Some((1920.0, 1080.0))),
            (980.0, 640.0)
        );
        // a short display cuts the height, not the width
        assert_eq!(
            first_size((980.0, 640.0), Some((1920.0, 600.0))),
            (980.0, 600.0)
        );
        // when the backend cannot name the display the window keeps what the app asked for
        assert_eq!(first_size((980.0, 640.0), None), (980.0, 640.0));
    }
}

/// The line a press gets when a server job is already in flight, naming the job that is running.
fn srv_busy(arg: &str) -> String {
    let job = match arg {
        "setup" => "a set up",
        "geyser" => "a geyser install",
        "start" => "the server",
        _ => "a server job",
    };
    format!("{job} is already running here; wait for it to finish before pressing again.")
}

/// Run `kokomc logs-share` for one instance. `upload` false only previews
/// (nothing leaves the machine); true uploads the redacted log.
fn log_share(w: &AppWindow, root: std::path::PathBuf, id: String, upload: bool) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let mut cmd = kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
        cmd.arg("--data-dir").arg(&root).arg("logs-share").arg(&id);
        if upload {
            cmd.arg("--yes");
        }
        let out = cmd.output();
        let (text, ok) = match out {
            Ok(o) => {
                let so = String::from_utf8_lossy(&o.stdout).to_string();
                let se = String::from_utf8_lossy(&o.stderr).to_string();
                if !o.status.success() {
                    (se.lines().last().unwrap_or("failed").to_string(), false)
                } else if upload {
                    (
                        so.lines()
                            .find(|l| l.starts_with("shared: "))
                            .unwrap_or("shared")
                            .to_string(),
                        false,
                    )
                } else {
                    (
                        so.lines()
                            .next()
                            .unwrap_or("")
                            .split(" (")
                            .next()
                            .unwrap_or("")
                            .to_string(),
                        true,
                    )
                }
            }
            Err(e) => (e.to_string(), false),
        };
        let _ = weak.upgrade_in_event_loop(move |w| {
            w.set_d_share(text.into());
            w.set_d_share_ready(ok);
        });
    });
}

/// "812 KB" under a megabyte, "12 MB" above, so small items never read "0 MB".
/// "2026-12-31 09:31" for a backup's own file time, on the same clock as clock_now() and the
/// date the cached version list carries. A person reading
/// "instance-held-1798709469.zip" learns nothing about when the backup was made.
fn stamp_text(secs: u64) -> String {
    stamp_text_in(secs, &chrono::Local)
}

/// The same moment written in a named zone. Production passes the launcher's own clock; tests pass
/// a fixed offset, so the expected string is pinned on any host instead of only on a machine whose
/// clock happens to differ from UTC.
fn stamp_text_in<Tz: chrono::TimeZone>(secs: u64, tz: &Tz) -> String {
    use chrono::TimeZone;
    if let Some(t) = tz.timestamp_opt(secs as i64, 0).single() {
        return stamp_parts(&t);
    }
    // The clock could not be read. Say which clock the number came from rather than quietly
    // printing a different one in a column that means the local time.
    match chrono::Utc.timestamp_opt(secs as i64, 0).single() {
        Some(t) => format!("{} UTC", stamp_parts(&t)),
        None => "time unknown".to_string(),
    }
}

/// "2026-12-31 09:31" for a moment in any zone.
fn stamp_parts<Tz: chrono::TimeZone>(t: &chrono::DateTime<Tz>) -> String {
    use chrono::{Datelike, Timelike};
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        t.year(),
        t.month(),
        t.day(),
        t.hour(),
        t.minute()
    )
}

/// The name without the kind prefix and the sort stamp: "held" from
/// "instance-held-1798709469.zip", "settings" from "settings-1798709469.zip". The row already says
/// the kind in its own column and the time in this one.
fn backup_label(name: &str) -> String {
    let stem = name.strip_suffix(".zip").unwrap_or(name);
    let without_stamp = stem.rsplit_once('-').map(|(a, _)| a).unwrap_or(stem);
    let label = without_stamp
        .strip_prefix("instance-")
        .unwrap_or(without_stamp);
    if label.is_empty() {
        without_stamp.to_string()
    } else {
        label.to_string()
    }
}

/// What a backup row shows: "held \u{00b7} 2026-12-31 09:31". Reading only - the row carries the
/// file name in its own field and that is what restore looks up.
/// What a row is, before what it is called: the list holds instance, settings and world backups
/// together, and a person scanning for the thing they want back should not have to work out which
/// kind each line is.
// One worlds row. A copy a restore kept says so on a second line and offers no play button: it is
// a snapshot, not the live world beside it, and the two must never read the same.
fn java_world_row(x: kokomc_core::worlds::World) -> Row {
    Row {
        a: x.name.into(),
        b: match x.kept_at {
            Some(t) => format!("safety copy, kept {}", stamp_text(t)).into(),
            None => SharedString::new(),
        },
        c: size_text(x.size_bytes).into(),
        icon: {
            let p = x.path.join("icon.png");
            if p.is_file() {
                cached_image(&p)
            } else {
                slint::Image::default()
            }
        },
        file: x.folder.into(),
    }
}

fn backup_row_label(b: &kokomc_core::backup::BackupFile) -> String {
    let what = match b.kind {
        "world" => format!(
            "{} ({})",
            b.world.clone().unwrap_or_default(),
            b.instance.clone().unwrap_or_default()
        ),
        "instance" => backup_label(&b.name),
        _ => String::new(),
    };
    if what.is_empty() {
        format!("{} \u{00b7} {}", b.kind, stamp_text(b.modified))
    } else {
        format!("{} - {} \u{00b7} {}", b.kind, what, stamp_text(b.modified))
    }
}

// The backups the page is showing, in row order. Restore takes a row number and looks the backup up
// here: a key built from an instance name, a world folder and a file name would be three
// user-controlled strings around a separator, and the day it split in the wrong place a restore
// would write the wrong world. The row carries a number; nothing is ever parsed.
thread_local! {
    static BACKUP_ROWS: std::cell::RefCell<Vec<kokomc_core::backup::BackupFile>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn backup_rows(layout: &Layout) -> Vec<Row> {
    let backups: Vec<kokomc_core::backup::BackupFile> = kokomc_core::backup::list_backups(layout)
        .into_iter()
        .take(8)
        .collect();
    let rows: Vec<Row> = backups
        .iter()
        .map(|b| Row {
            a: backup_row_label(b).into(),
            b: size_text(b.size).into(),
            // The kind leads the label now, so the tag column stays empty.
            c: SharedString::new(),
            icon: Default::default(),
            file: SharedString::new(),
        })
        .collect();
    BACKUP_ROWS.with(|v| *v.borrow_mut() = backups);
    rows
}

/// The backup a row number names, or nothing when the list has been rebuilt since the row was drawn.
fn backup_at(index: i32) -> Option<kokomc_core::backup::BackupFile> {
    BACKUP_ROWS.with(|v| v.borrow().get(index.max(0) as usize).cloned())
}

/// What an armed delete says it will take with it: the instance and everything in it, the worlds and
/// mods it holds, and that there is no undo. Empty counts stay out, so a fresh instance does not read
/// "0 worlds, 0 mods".
/// A name cut to 28 characters, so the delete sentence stays inside the two lines its slot
/// reserves. A name long enough to wrap to a third line changed the height of the block it sits in
/// and lifted the row above it. The full name is in the header and in the rename field on the same
/// page, so the sentence names it by a recognisable start and the app's usual three dots.
fn capped_name(name: &str) -> String {
    if name.chars().count() > 28 {
        format!(
            "{}...",
            name.chars().take(28).collect::<String>().trim_end()
        )
    } else {
        name.to_string()
    }
}

/// What deleting leaves behind to restore from. `cannot_undo` adds the reason, which belongs in the
/// sentence shown once the question is armed rather than in the plain one.
fn backups_kept(backups: usize, cannot_undo: bool) -> String {
    match (backups, cannot_undo) {
        (0, true) => " There is no backup of it, so this cannot be undone.".to_string(),
        (0, false) => " There is no backup of it.".to_string(),
        (1, _) => " One backup of it stays on the backups page.".to_string(),
        (n, _) => format!(" {n} backups of it stay on the backups page."),
    }
}

/// What an armed delete says it will take with it: the instance and everything in it, the worlds and
/// mods it holds, and that there is no undo. Empty counts stay out, so a fresh instance does not read
/// "0 worlds, 0 mods".
fn del_note(name: &str, worlds: usize, mods: usize, backups: usize) -> String {
    let name = capped_name(name);
    let mut parts: Vec<String> = Vec::new();
    if worlds > 0 {
        parts.push(format!(
            "{worlds} world{}",
            if worlds == 1 { "" } else { "s" }
        ));
    }
    if mods > 0 {
        parts.push(format!("{mods} mod{}", if mods == 1 { "" } else { "s" }));
    }
    let gone = if parts.is_empty() {
        format!("delete {name} and everything in it.")
    } else {
        format!("delete {name} and everything in it: {}.", parts.join(", "))
    };
    format!("{gone}{}", backups_kept(backups, true))
}

/// The same slot before the question is asked: what the button does, in the plain present, with the
/// same facts and without the reason that belongs to the armed sentence.
fn del_note_plain(name: &str, worlds: usize, mods: usize, backups: usize) -> String {
    let name = capped_name(name);
    let mut parts: Vec<String> = Vec::new();
    if worlds > 0 {
        parts.push(format!(
            "{worlds} world{}",
            if worlds == 1 { "" } else { "s" }
        ));
    }
    if mods > 0 {
        parts.push(format!("{mods} mod{}", if mods == 1 { "" } else { "s" }));
    }
    let gone = if parts.is_empty() {
        format!("the button deletes {name} and everything in it.")
    } else {
        format!(
            "the button deletes {name} and everything in it: {}.",
            parts.join(", ")
        )
    };
    format!("{gone}{}", backups_kept(backups, false))
}

/// How many zips on the backups page belong to this instance. Delete leaves them alone.
fn backups_of(layout: &Layout, id: &str) -> usize {
    let prefix = format!("instance-{id}-");
    kokomc_core::backup::list_backups(layout)
        .iter()
        .filter(|b| b.kind == "instance" && b.name.starts_with(&prefix))
        .count()
}

/// Sizes as people read them: "940 B", "40 KB", "12.5 MB", "1.5 GB". Integer division used
/// to turn a 12.5 MB backup into "12 MB" and a 999 999 byte file into "999 KB".
fn size_text(bytes: u64) -> String {
    kokomc_core::util::size(bytes)
}

use kokomc_core::util::one_dp;

/// "45 s", "3 min 12 s", "2 h 05 min" for the activity history.
/// The launcher's own clock as `HH:MM`, for the last-launch record on the activity page. It said
/// "local clock" and was UTC: the record's day word is read in local time, so a record written at
/// 23:30 local was stored as 22:30 and then labelled with the local day it did not happen on.
fn clock_now() -> String {
    clock_in(kokomc_core::instance::now(), &chrono::Local)
}

/// The same moment's clock time in a named zone. A clock that cannot be read is named, never
/// silently swapped for a different one.
fn clock_in<Tz: chrono::TimeZone>(secs: u64, tz: &Tz) -> String {
    use chrono::{TimeZone, Timelike};
    if let Some(t) = tz.timestamp_opt(secs as i64, 0).single() {
        return format!("{:02}:{:02}", t.hour(), t.minute());
    }
    match chrono::Utc.timestamp_opt(secs as i64, 0).single() {
        Some(t) => format!("{:02}:{:02} UTC", t.hour(), t.minute()),
        None => "an unknown time".to_string(),
    }
}

fn fmt_duration(secs: u64) -> String {
    // A zero remainder is left off: "played 1 min" reads better than "played 1 min 00 s", and
    // the numbers that matter keep their seconds.
    if secs < 60 {
        format!("{secs} s")
    } else if secs < 3600 {
        if secs.is_multiple_of(60) {
            format!("{} min", secs / 60)
        } else {
            format!("{} min {:02} s", secs / 60, secs % 60)
        }
    } else if secs % 3600 < 60 {
        format!("{} h", secs / 3600)
    } else {
        format!("{} h {:02} min", secs / 3600, (secs % 3600) / 60)
    }
}

/// "total played 3 h 20 min across 2 instances", or "no play time recorded yet across 2 instances"
/// when none has been; empty when there are no instances.
fn total_played_text(secs: u64, n: usize) -> String {
    match (n, secs) {
        (0, _) => String::new(),
        // "total played 0 s across 4 instances" is arithmetically right and reads as a broken
        // counter, so it is said in words. The words are about the counter, not about the person:
        // on 0.1.166 the activity page read "nothing played yet across 5 instances" directly above
        // "held, crashed yesterday at 14:54", and a crash is a launch - the summary was denying the
        // row underneath it. A launch that records no play time still leaves this line true.
        (1, 0) => "no play time recorded yet in 1 instance".to_string(),
        (_, 0) => format!("no play time recorded yet across {n} instances"),
        (1, _) => format!("total played {} in 1 instance", fmt_duration(secs)),
        (_, _) => format!("total played {} across {n} instances", fmt_duration(secs)),
    }
}

/// Two-step destructive clicks: the first press arms, a press at least 0.7s later acts.
/// A habit double-click only arms, so nothing is wiped before the label is read.
#[derive(Default)]
struct Arm(std::cell::RefCell<Option<(std::time::Instant, String)>>);

impl Arm {
    fn ready(&self, key: &str) -> bool {
        matches!(self.0.borrow().as_ref(), Some((at, k)) if k == key
            && at.elapsed() >= std::time::Duration::from_millis(700))
    }
    fn arm(&self, key: &str) {
        *self.0.borrow_mut() = Some((std::time::Instant::now(), key.to_string()));
    }
    fn clear(&self) {
        *self.0.borrow_mut() = None;
    }
}

/// One line of `kokomc login` output, split into the parts the accounts page can
/// show on their own: the page to open, and the code to type on that page.
#[derive(Debug, PartialEq)]
enum LoginLine {
    Url(String),
    Code(String),
    Other(String),
}

fn login_line(line: &str) -> LoginLine {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix("open ") {
        let rest = rest.trim();
        if !rest.is_empty() {
            return LoginLine::Url(rest.to_string());
        }
    }
    if let Some(rest) = line.strip_prefix("code ") {
        let rest = rest.trim();
        if !rest.is_empty() {
            return LoginLine::Code(rest.to_string());
        }
    }
    LoginLine::Other(line.to_string())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod login_line_tests {
    use super::{login_line, LoginLine};

    #[test]
    fn the_page_comes_out_of_the_open_line() {
        assert_eq!(
            login_line("open https://www.microsoft.com/link"),
            LoginLine::Url("https://www.microsoft.com/link".to_string())
        );
    }

    #[test]
    fn the_code_comes_out_on_its_own() {
        assert_eq!(
            login_line("code K7QP2LM4"),
            LoginLine::Code("K7QP2LM4".to_string())
        );
    }

    #[test]
    fn anything_else_stays_a_status_line() {
        assert_eq!(
            login_line("signed in as hamdi"),
            LoginLine::Other("signed in as hamdi".to_string())
        );
        assert_eq!(login_line("open "), LoginLine::Other("open".to_string()));
    }
}

/// Shortens a path to fit a width, keeping the root and the end and dropping the middle.
///
/// The interface font is monospace at t-sm: "/data/tmp/w183s/instances" (24 characters) inks
/// 174px in a frame, about 7.4px of advance per character. 6px of slack keeps the last glyph
/// off the panel edge and absorbs the difference between ink and advance width.
fn elide_mid(s: &str, avail_px: f32) -> String {
    let budget = (((avail_px - 6.0) / 7.4).floor() as usize).max(10);
    let n = s.chars().count();
    if n <= budget {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    // The first segment stays: a shortened path that begins mid-segment ("...tmp/w183s/settings.toml")
    // reads as if it were relative. "/data" for a Unix path, nothing for a bare relative one.
    let root = if chars[0] == '/' {
        chars
            .iter()
            .skip(1)
            .position(|c| *c == '/')
            .map(|i| i + 1)
            .unwrap_or(0)
    } else {
        0
    };
    // The longest tail that still fits behind the root and a "...", cut after a separator so a
    // component is never half shown.
    let mut cut: Option<(usize, bool)> = None;
    if root > 0 {
        for i in (root + 1..n).rev() {
            if chars[i - 1] == '/' && root + 3 + (n - i) <= budget {
                cut = Some((i, true));
            }
        }
    }
    if cut.is_none() {
        // Too long even with the root: keep the longest tail on its own.
        for i in (1..n).rev() {
            if chars[i - 1] == '/' && 2 + (n - i) <= budget {
                cut = Some((i, false));
            }
        }
    }
    if let Some((i, keep_root)) = cut {
        let tail: String = chars[i..].iter().collect();
        return if keep_root {
            let head: String = chars[..root].iter().collect();
            format!("{head}/\u{2026}/{tail}")
        } else {
            format!("\u{2026}/{tail}")
        };
    }
    // No separator fits at all: keep the raw end rather than nothing.
    let start = n - (budget - 1);
    let tail: String = chars[start..].iter().collect();
    format!("\u{2026}{tail}")
}

/// Puts text on the system clipboard. arboard is already in the tree through
/// slint's winit backend, so this adds no new crate.
fn copy_to_clipboard(text: &str) -> Result<(), String> {
    let mut clip = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    clip.set_text(text.to_string()).map_err(|e| e.to_string())
}

/// What a typed pack code means: an FTB pack id, a Modrinth project slug, or a pack from another
/// platform, named the way that platform's own tool names it.
#[derive(Debug, PartialEq)]
enum PackTarget {
    Ftb(String),
    Slug(String),
    /// The pack, and the version or build when one was typed: `technic:hexxit:1.0.11`.
    Technic(String, Option<String>),
    Atl(String, Option<String>),
}

/// Reads a typed pack code. A bare number or `ftb:123` is an FTB pack id; a
/// lowercase slug is a Modrinth project. Anything else is not a pack code.
fn pack_target(text: &str) -> Option<PackTarget> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    // Technic and ATLauncher packs are named by their platforms' own refs, so the same code
    // typed here and on the command line means the same pack.
    if let Some((slug, build)) = kokomc_core::technic::parse_ref(t) {
        return Some(PackTarget::Technic(slug, build));
    }
    if let Some((pack, version)) = kokomc_core::atlauncher::parse_ref(t) {
        return Some(PackTarget::Atl(pack, version));
    }
    if let Some(rest) = t.strip_prefix("ftb:") {
        let rest = rest.trim();
        if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        return Some(PackTarget::Ftb(rest.to_string()));
    }
    if t.chars().all(|c| c.is_ascii_digit()) {
        return Some(PackTarget::Ftb(t.to_string()));
    }
    if t.chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Some(PackTarget::Slug(t.to_string()));
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod pack_target_tests {
    use super::{pack_target, PackTarget};

    #[test]
    fn a_number_is_an_ftb_pack() {
        assert_eq!(pack_target("96"), Some(PackTarget::Ftb("96".into())));
        assert_eq!(pack_target(" ftb:96 "), Some(PackTarget::Ftb("96".into())));
        assert_eq!(pack_target("ftb: 96"), Some(PackTarget::Ftb("96".into())));
    }

    #[test]
    fn a_pack_instance_names_its_pack() {
        use crate::gui::pack_label;
        let st = |name: &str, version: &str| {
            Some(kokomc_core::modpack::PackState {
                format: "ftb".into(),
                name: name.into(),
                version: version.into(),
                files: Default::default(),
            })
        };
        assert_eq!(
            pack_label(st("Better MC 22", "22.0")).as_deref(),
            Some("Better MC 22 22.0")
        );
        assert_eq!(
            pack_label(st("Better MC 22", " ")).as_deref(),
            Some("Better MC 22")
        );
        assert_eq!(pack_label(st("  ", "22.0")), None);
        assert_eq!(pack_label(None), None);
    }

    #[test]
    fn a_platform_ref_is_that_platform_pack() {
        assert_eq!(
            pack_target("technic:hexxit"),
            Some(PackTarget::Technic("hexxit".into(), None))
        );
        assert_eq!(
            pack_target("atl:SkyFactory4"),
            Some(PackTarget::Atl("SkyFactory4".into(), None))
        );
        assert_eq!(
            pack_target(" atlauncher:SkyFactory4 "),
            Some(PackTarget::Atl("SkyFactory4".into(), None))
        );
        // A typed version is kept: the sheet installs that build, not the newest one.
        assert_eq!(
            pack_target("technic:hexxit:1.0.11"),
            Some(PackTarget::Technic("hexxit".into(), Some("1.0.11".into())))
        );
        assert_eq!(
            pack_target("atl:SkyFactory4:4.0.1"),
            Some(PackTarget::Atl("SkyFactory4".into(), Some("4.0.1".into())))
        );
    }

    #[test]
    fn a_lowercase_slug_is_a_modrinth_pack() {
        assert_eq!(
            pack_target("better-mc"),
            Some(PackTarget::Slug("better-mc".into()))
        );
    }

    #[test]
    fn anything_else_is_not_a_pack_code() {
        assert_eq!(pack_target(""), None);
        assert_eq!(pack_target("ftb:"), None);
        assert_eq!(pack_target("ftb:abc"), None);
        assert_eq!(pack_target("Better MC"), None);
    }
}

/// Runs one pack install and streams its output into the sheet's status line.
/// Returns the last thing the install said, or the failure.
fn stream_pack(
    weak: slint::Weak<AppWindow>,
    head: String,
    mut cmd: std::process::Command,
    slot: Installs,
    iid: u64,
    layout: Layout,
) -> String {
    // One importer at a time, held for as long as this runs. A queued import waits here and its
    // row says what it is waiting for; one cancelled while it waited never starts.
    let Some(_turn) = importer_turn(&weak, &slot, iid) else {
        return String::from("cancelled");
    };
    use std::io::BufRead;
    let mut msg = String::from("failed");
    let child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();
    match child {
        Err(e) => {
            msg = e.to_string();
            let note = {
                let g = lock_installs(&slot);
                match g.iter().find(|i| i.id == iid) {
                    Some(i) => failed_import_note(i, &layout, &msg),
                    None => msg.clone(),
                }
            };
            msg = format!("failed: {note}");
            let w0 = weak.clone();
            let l0 = layout.clone();
            let s0 = slot.clone();
            let _ = w0.upgrade_in_event_loop(move |w| imp_fail(&w, &s0, &l0, iid, &note));
        }
        Ok(mut c) => {
            imp_pid(&slot, iid, c.id());
            let err = c.stderr.take();
            let err_t = std::thread::spawn(move || {
                let mut last = String::new();
                if let Some(e) = err {
                    for l in std::io::BufReader::new(e).lines().map_while(Result::ok) {
                        last = l;
                    }
                }
                last
            });
            if let Some(out) = c.stdout.take() {
                for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                    msg = line.clone();
                    let (counts, file) = progress_parts(&line);
                    let shown = format!("{head}: {counts}");
                    let frac = progress_fraction(&line);
                    let w2 = weak.clone();
                    let s2 = slot.clone();
                    let d2 = line.clone();
                    let o2 = line
                        .strip_prefix("installing as ")
                        .map(|s| s.trim().to_string());
                    let _ = w2.upgrade_in_event_loop(move |w| {
                        w.set_browse_status(shown.into());
                        w.set_browse_file(file.into());
                        imp_detail(&w, &s2, iid, &row_detail(&d2));
                        if let Some(id) = o2.as_deref() {
                            imp_owned(&s2, iid, id);
                        }
                        if let Some(f) = frac {
                            w.set_browse_frac(f);
                            w.set_browse_busy(true);
                        }
                    });
                }
            }
            // The bar goes away when the command is done, whatever the outcome.
            let w3 = weak.clone();
            let _ = w3.upgrade_in_event_loop(move |w| {
                w.set_browse_busy(false);
                w.set_browse_frac(0.0);
                w.set_browse_file("".into());
            });
            let ok = c.wait().map(|s| s.success()).unwrap_or(false);
            let e = err_t.join().unwrap_or_default();
            let cancelled =
                imp_state(&slot, iid).as_deref() == Some("cancelling") || imp_gone(&slot, iid);
            msg = import_end_message(ok, cancelled, e, msg);
            let failed = !ok && !cancelled;
            let note = if failed {
                let g = lock_installs(&slot);
                match g.iter().find(|i| i.id == iid) {
                    Some(i) => failed_import_note(i, &layout, &msg),
                    None => msg.clone(),
                }
            } else {
                String::new()
            };
            if failed {
                // The page status has no state column, so it says the word the row leaves to its column.
                msg = format!("failed: {note}");
            }
            let w3 = weak.clone();
            let l3 = layout.clone();
            let s3 = slot.clone();
            let n3 = note.clone();
            let _ = w3.upgrade_in_event_loop(move |w| {
                if failed {
                    imp_fail(&w, &s3, &l3, iid, &n3);
                } else {
                    imp_end(&w, &s3, &l3, iid);
                }
            });
        }
    }
    msg
}

/// What a finished import says. A cancel takes the install out of the slot before it stops the
/// child, so a failed child with an empty slot behind it is a person stopping it, not a failure.
/// A cancel reported as a failure is exactly the kind of sentence that sends someone looking for
/// a bug that is not there.
fn import_end_message(ok: bool, cancelled: bool, stderr_last: String, last_line: String) -> String {
    if ok {
        return last_line;
    }
    if cancelled {
        return "cancelled".to_string();
    }
    let why = if stderr_last.is_empty() {
        last_line
    } else {
        stderr_last
    };
    format!("failed: {why}")
}

/// Whether a mod row answers what is in the filter box. The name is what a person types, the
/// version and the file name are what they have when the name is not it.
fn mod_row_matches(m: &ModRow, needle: &str) -> bool {
    m.a.to_lowercase().contains(needle)
        || m.b.to_lowercase().contains(needle)
        || m.file.to_lowercase().contains(needle)
}

/// The mods header count, by the same rule as the instances list: while a filter narrows the list
/// it says how much of the whole it leaves, and with no filter it says the total.
fn mods_label_filtered(shown: usize, total: usize) -> String {
    if total == 0 {
        return "no mods".to_string();
    }
    if shown == total {
        return if total == 1 {
            "1 mod".to_string()
        } else {
            format!("{total} mods")
        };
    }
    format!("{shown} of {total} mods")
}

/// What the activity row says about an install in flight. The line the importer prints carries
/// the file count, the bytes when the download knows them, and the file name. A single 2 MB file
/// streaming at 8 KB a second used to sit on "files 0/1" for the whole download, which reads as
/// nothing happening at all, so the bytes lead and the count is what is left when they are not
/// known.
fn row_detail(line: &str) -> String {
    let parts: Vec<&str> = line.split(" · ").collect();
    if parts.len() >= 2 && parts[1].contains(" of ") {
        let mut s = parts[1].to_string();
        if let Some(f) = parts.get(2) {
            s.push_str(" · ");
            s.push_str(f);
        }
        return s;
    }
    let (counts, file) = progress_parts(line);
    // The sheet strips the word before the count; the row does the same so a bare "files 3/9"
    // reads as "3/9" like every other count on the page.
    let counts = counts.strip_prefix("files ").unwrap_or(&counts).to_string();
    if file.is_empty() {
        counts
    } else {
        format!("{counts} · {file}")
    }
}

/// How a progress line reads on the mods tab's bar row: how full the bar is, and the words
/// beside it. "files 12/34 · mods/sodium.jar" becomes (0.35, "12/34 · mods/sodium.jar"); a line
/// with no count in it keeps its own words and leaves the bar where it is.
/// A progress line split into the count and the file it is on, so each can have its own line and
/// a long file name cannot push the bar or the count off the sheet.
/// The first sentence of a failure note, short enough for the mods tab's one line. The whole note
/// belongs on the activity page, where the row has room and a retry; the tab only has to say what
/// happened, so it does not sit on a half-finished count with no state word beside it.
fn short_reason(note: &str) -> String {
    // A download failure arrives as "error: <file>.jar: <host>: <what went wrong>". The line and the
    // activity row both name the file already, and that name is what pushes the useful part off the
    // end of a short line, so it goes before anything is shortened.
    let mut text = note.split('\n').next().unwrap_or("").trim();
    for prefix in ["error: ", "failed: "] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest.trim();
            break;
        }
    }
    if let Some((head, rest)) = text.split_once(": ") {
        let lower = head.to_lowercase();
        if lower.ends_with(".jar") || lower.ends_with(".zip") || lower.ends_with(".mrpack") {
            text = rest.trim();
        }
    }
    let first = text.split(". ").next().unwrap_or("").trim();
    if first.is_empty() {
        return "see the activity page".to_string();
    }
    let mut out: String = first.chars().take(96).collect();
    if first.chars().count() > 96 {
        out.push_str("...");
    }
    out
}

#[cfg(test)]
mod short_reason_tests {
    use super::short_reason;

    #[test]
    fn a_long_note_becomes_its_first_sentence() {
        let note = "cdn.modrinth.com: error decoding response body. a half-downloaded file is kept, so a retry resumes it.";
        assert_eq!(
            short_reason(note),
            "cdn.modrinth.com: error decoding response body"
        );
    }

    #[test]
    fn a_file_name_and_the_error_prefix_are_dropped_before_the_cut() {
        // The note the released 0.1.55 showed, cut off after the file name.
        let note = "error: DistantHorizons-3.4.1-1.21.4-fabric-neoforge.jar: cdn.modrinth.com: error decoding response body";
        assert_eq!(
            short_reason(note),
            "cdn.modrinth.com: error decoding response body"
        );
    }

    #[test]
    fn a_bare_file_name_is_dropped_too() {
        assert_eq!(
            short_reason("sodium.jar: the file is not a mod"),
            "the file is not a mod"
        );
    }

    #[test]
    fn a_note_that_only_looks_like_a_file_name_is_left_alone() {
        assert_eq!(
            short_reason("cdn.modrinth.com: error decoding response body"),
            "cdn.modrinth.com: error decoding response body"
        );
    }

    #[test]
    fn a_multiline_note_keeps_only_its_first_line() {
        assert_eq!(
            short_reason("no space left on device\nfree some space"),
            "no space left on device"
        );
    }

    #[test]
    fn a_note_with_no_sentence_end_is_cut_at_the_cap() {
        let long = "x".repeat(200);
        let out = short_reason(&long);
        assert_eq!(out.chars().count(), 99);
        assert!(out.ends_with("..."));
    }

    #[test]
    fn an_empty_note_points_at_the_page_that_has_the_rest() {
        assert_eq!(short_reason(""), "see the activity page");
    }
}

fn progress_parts(line: &str) -> (String, String) {
    match line.split_once(" · ") {
        Some((counts, file)) => {
            let counts = counts.trim();
            let counts = counts.strip_prefix("files ").unwrap_or(counts);
            (counts.to_string(), file.trim().to_string())
        }
        None => (line.trim().to_string(), String::new()),
    }
}

/// What a path typed into the mods tab's import box is. A jar goes into the open instance's mods
/// folder; a .zip or .mrpack is a pack and installs as its own instance; anything else is refused
/// with the reason, because a box that swallows a wrong path is worse than no box.
fn import_kind(path: &str) -> Result<bool, String> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".jar") {
        return Ok(false);
    }
    if lower.ends_with(".mrpack") || lower.ends_with(".zip") {
        return Ok(true);
    }
    let name = std::path::Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string());
    Err(format!("{name} is not a .jar, .zip or .mrpack"))
}

/// How many mod updates a check found: one line per update, each reading "old  ->  new (version)".
/// The window needs the number because the command line only lists them; applying them is a
/// second command with a snapshot behind it.
fn updates_listed(stdout: &str) -> i32 {
    stdout
        .lines()
        .filter(|l| l.contains("  ->  ") || l.contains(" -> "))
        .count() as i32
}

/// Runs one mods-tab command and streams its output into the tab's bar, so an import shows the
/// count, the file it is on and the fill instead of a line that is gone before it can be read.
/// Returns the last thing the command said, or the failure.
/// How long a command may run before the mods tab puts its bar up. One small mod or a single jar
/// finishes inside this, and a bar that appears and vanishes in half a second only makes the
/// list jump; the words still change at once, so the tab never looks asleep.
const BAR_AFTER: std::time::Duration = std::time::Duration::from_millis(350);

/// Which edge or corner a drag starts on. Kept as a function of its own so the mapping can be
/// tested: a typo here turns a corner drag into the wrong edge, and nothing else would notice.
fn resize_direction(dir: &str) -> Option<slint::winit_030::winit::window::ResizeDirection> {
    use slint::winit_030::winit::window::ResizeDirection;
    Some(match dir {
        "w" => ResizeDirection::West,
        "e" => ResizeDirection::East,
        "n" => ResizeDirection::North,
        "s" => ResizeDirection::South,
        "nw" => ResizeDirection::NorthWest,
        "ne" => ResizeDirection::NorthEast,
        "sw" => ResizeDirection::SouthWest,
        "se" => ResizeDirection::SouthEast,
        _ => return None,
    })
}

fn stream_mods(
    weak: slint::Weak<AppWindow>,
    head: String,
    mut cmd: std::process::Command,
    slot: Installs,
    iid: u64,
    layout: Layout,
) -> String {
    // One importer at a time, held for as long as this runs. A queued import waits here and its
    // row says what it is waiting for; one cancelled while it waited never starts.
    let Some(_turn) = importer_turn(&weak, &slot, iid) else {
        return String::from("cancelled");
    };
    use std::io::BufRead;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    let mut msg = String::from("failed");
    let done = Arc::new(AtomicBool::new(false));
    {
        let done_w = done.clone();
        let weak_w = weak.clone();
        let head_w = head.clone();
        std::thread::spawn(move || {
            std::thread::sleep(BAR_AFTER);
            let done_c = done_w.clone();
            let _ = weak_w.upgrade_in_event_loop(move |w| {
                if done_c.load(Ordering::SeqCst) {
                    return;
                }
                w.set_mods_busy(true);
                w.set_mods_frac(0.0);
                w.set_mods_status(format!("{head_w}...").into());
            });
        });
    }
    let child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();
    match child {
        Err(e) => {
            msg = e.to_string();
            let note = {
                let g = lock_installs(&slot);
                match g.iter().find(|i| i.id == iid) {
                    Some(i) => failed_import_note(i, &layout, &msg),
                    None => msg.clone(),
                }
            };
            msg = format!("failed: {note}");
            let w0 = weak.clone();
            let l0 = layout.clone();
            let s0 = slot.clone();
            let _ = w0.upgrade_in_event_loop(move |w| imp_fail(&w, &s0, &l0, iid, &note));
        }
        Ok(mut c) => {
            imp_pid(&slot, iid, c.id());
            let err = c.stderr.take();
            let err_t = std::thread::spawn(move || {
                let mut last = String::new();
                if let Some(e) = err {
                    for l in std::io::BufReader::new(e).lines().map_while(Result::ok) {
                        last = l;
                    }
                }
                last
            });
            if let Some(out) = c.stdout.take() {
                for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                    msg = line.clone();
                    let (counts, file) = progress_parts(&line);
                    let text = format!("{head}: {counts}");
                    let frac = progress_fraction(&line);
                    // The naming line is what a cancel acts on: without it the import does not
                    // know which instance it created, and it leaves the half-built one behind.
                    let o2 = line
                        .strip_prefix("installing as ")
                        .map(|s| s.trim().to_string());
                    let w2 = weak.clone();
                    let s2 = slot.clone();
                    let d2 = line.clone();
                    let _ = w2.upgrade_in_event_loop(move |w| {
                        w.set_mods_status(text.into());
                        w.set_mods_file(file.into());
                        imp_detail(&w, &s2, iid, &row_detail(&d2));
                        if let Some(id) = o2.as_deref() {
                            imp_owned(&s2, iid, id);
                        }
                        if let Some(f) = frac {
                            w.set_mods_frac(f);
                        }
                    });
                }
            }
            // The bar goes away when the command is done, whatever the outcome. The flag is set
            // first so a bar that was still waiting its 350 ms never comes up at all.
            done.store(true, Ordering::SeqCst);
            let w3 = weak.clone();
            let _ = w3.upgrade_in_event_loop(move |w| {
                w.set_mods_busy(false);
                w.set_mods_frac(0.0);
                w.set_mods_file("".into());
            });
            let ok = c.wait().map(|s| s.success()).unwrap_or(false);
            let e = err_t.join().unwrap_or_default();
            let cancelled =
                imp_state(&slot, iid).as_deref() == Some("cancelling") || imp_gone(&slot, iid);
            msg = import_end_message(ok, cancelled, e, msg);
            let failed = !ok && !cancelled;
            let note = if failed {
                let g = lock_installs(&slot);
                match g.iter().find(|i| i.id == iid) {
                    Some(i) => failed_import_note(i, &layout, &msg),
                    None => msg.clone(),
                }
            } else {
                String::new()
            };
            if failed {
                // The page status has no state column, so it says the word the row leaves to its column.
                msg = format!("failed: {note}");
            }
            let w3 = weak.clone();
            let l3 = layout.clone();
            let s3 = slot.clone();
            let n3 = note.clone();
            let head3 = head.clone();
            let _ = w3.upgrade_in_event_loop(move |w| {
                // The tab's line keeps the outcome in words. Left alone it keeps the last
                // progress line it saw - "distanthorizons: 0/1" - which says nothing about
                // whether the job is still going, failed, or landed.
                if failed {
                    w.set_mods_status(format!("{head3}: failed - {}", short_reason(&n3)).into());
                    imp_fail(&w, &s3, &l3, iid, &n3);
                } else if cancelled {
                    w.set_mods_status(format!("{head3}: cancelled").into());
                    imp_end(&w, &s3, &l3, iid);
                } else {
                    w.set_mods_status(format!("{head3}: installed").into());
                    imp_end(&w, &s3, &l3, iid);
                }
            });
        }
    }
    msg
}

/// Imports a file chosen on the mods tab: a pack installs as its own instance and streams into
/// the tab's bar; a jar is copied into the open instance's mods folder.
fn import_from_mods_tab(
    weak: slint::Weak<AppWindow>,
    root: std::path::PathBuf,
    id: String,
    path: String,
    slot: Installs,
) {
    let lay = Layout::new(&root);
    let head = std::path::Path::new(&path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone());
    if !std::path::Path::new(&path).exists() {
        let _ = weak.upgrade_in_event_loop(move |w| {
            w.set_mods_busy(false);
            toast(&w, &format!("{path} is not there"));
        });
        return;
    }
    let is_pack = match import_kind(&path) {
        Ok(p) => p,
        Err(why) => {
            // The tab's status row is wide and does not elide like a toast, so the whole
            // sentence goes there and the toast keeps only the part that says what to do.
            let full = format!("{why}. A jar goes into the mods folder; a zip or mrpack is a pack");
            let _ = weak.upgrade_in_event_loop(move |w| {
                w.set_mods_busy(false);
                w.set_mods_status(full.into());
                toast(&w, &why);
            });
            return;
        }
    };
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let before: std::collections::BTreeSet<String> =
        Instance::list(&Layout::new(&root).instances())
            .into_iter()
            .flatten()
            .map(|i| i.id)
            .collect();
    let w0 = weak.clone();
    let h0 = head.clone();
    let slot0 = slot.clone();
    // The row goes up before the work starts, so closing the sheet leaves it on the page. A
    // plain jar into an existing instance is not an import of an instance: it gets no entry.
    let iid = if is_pack {
        imp_add(
            &slot,
            Install {
                id: next_import_id(),
                state: "installing".to_string(),
                name: head.clone(),
                pid: 0,
                started: std::time::Instant::now(),
                before: before.clone(),
                creates_instance: true,
                owned: None,
                detail: String::new(),
                spec: Some(JobSpec {
                    argv: vec!["import".to_string(), path.clone()],
                    sheet: Sheet::Mods,
                    name: head.clone(),
                    creates_instance: true,
                }),
            },
        )
    } else {
        0
    };
    let _ = w0.upgrade_in_event_loop(move |w| {
        w.set_mods_frac(0.0);
        w.set_mods_status(format!("importing {h0}...").into());
        if is_pack {
            sync_imp_rows(&w, &slot0);
        }
    });
    std::thread::spawn(move || {
        if is_pack {
            let mut cmd = kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
            cmd.arg("--data-dir").arg(&root).arg("import").arg(&path);
            let msg = stream_mods(
                weak.clone(),
                head.clone(),
                cmd,
                slot.clone(),
                iid,
                lay.clone(),
            );
            let root3 = root.clone();
            let before3 = before.clone();
            let _ = weak.upgrade_in_event_loop(move |w| {
                w.set_mods_status(msg.clone().into());
                open_new_instance(&w, &root3, &before3);
            });
            return;
        }
        // A jar: add it straight to the open instance's mods folder.
        let msg = if id.is_empty() {
            Err("open an instance first, then import the jar".to_string())
        } else {
            let l = Layout::new(&root);
            Instance::load(&l.instances().join(&id))
                .and_then(|i| {
                    let dst = i.mods_dir();
                    std::fs::create_dir_all(&dst)?;
                    let name = std::path::Path::new(&path)
                        .file_name()
                        .unwrap_or_default()
                        .to_os_string();
                    std::fs::copy(&path, dst.join(name))
                        .map(|_| ())
                        .map_err(kokomc_core::CoreError::from)
                })
                .map(|_| "copied into the mods folder".to_string())
                .map_err(|e| e.to_string())
        };
        let cur = id.clone();
        let _ = weak.upgrade_in_event_loop(move |w| {
            w.set_mods_busy(false);
            w.set_mods_frac(0.0);
            match msg {
                Ok(m) => {
                    toast(&w, &m);
                    w.set_mods_status(m.into());
                    detail(&w, &Layout::new(&root), &cur);
                }
                Err(e) => toast_fault(&w, "import failed", &e),
            }
        });
    });
}

/// After a pack install: refresh the instance list and open the instance that
/// was not there before, so the new pack does not leave the user in the sheet.
fn open_new_instance(
    w: &AppWindow,
    root: &std::path::Path,
    before: &std::collections::BTreeSet<String>,
) {
    let layout = Layout::new(root);
    set_instance_list(w, &layout);
    if let Some(id) = only_new(before, &instance_ids(&layout)) {
        open_created(w, &id);
        w.set_browse_open(false);
    }
}

/// Where the window goes once an instance has been made: the instance's own page, the same place
/// a row click lands. The new instance sheet closes on create, so leaving the window on the page
/// it started from made a toast the only sign anything had happened, and the toast is gone before
/// the next look. A pack install already opens what it added; a hand-made instance does too now.
/// The ids the window is currently drawing, so a tick can tell whether the folders on disk still
/// match what is on screen.
fn shown_instance_ids(w: &AppWindow) -> Vec<String> {
    w.get_instances()
        .as_any()
        .downcast_ref::<VecModel<InstanceRow>>()
        .map(|m| {
            (0..m.row_count())
                .filter_map(|i| m.row_data(i))
                .map(|r| r.id.to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// The world folders on disk for one instance, by name. This runs every two seconds while a page is
/// open, so it does not size anything: list_worlds walks every file of every world to add up its
/// bytes, which is a whole tree read for a comparison that only needs the names. Bedrock worlds
/// keep their own listing, which the tab draws from anyway.
fn world_folders(i: &Instance) -> Vec<String> {
    let mut out: Vec<String> = if i.is_bedrock() {
        kokomc_core::bedrock_worlds::list(i)
            .into_iter()
            .map(|x| x.folder)
            .collect()
    } else {
        std::fs::read_dir(i.game_dir().join("saves"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().join("level.dat").is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect()
    };
    out.sort();
    out
}

/// The world folders the worlds tab is showing right now, in the same order the disk read uses.
fn shown_world_folders(w: &AppWindow) -> Vec<String> {
    let mut out: Vec<String> = w.get_d_worlds().iter().map(|r| r.a.to_string()).collect();
    out.sort();
    out
}

/// One overview row's value, found by its label.
fn overview_value(w: &AppWindow, key: &str) -> Option<String> {
    let m = w.get_d_overview();
    (0..m.row_count())
        .filter_map(|i| m.row_data(i))
        .find(|r| r.a.as_str() == key)
        .map(|r| r.b.to_string())
}

/// Redraw only the parts of an open instance page that come from the folder: the worlds tab, the
/// overview's world count and played time, and the line under the name. Nothing else is touched, so
/// a half-typed rename or an armed delete is not thrown away by a world appearing behind it.
/// Set one row of the facts grid, leaving the others alone. The grid is written whole when the page
/// opens, and a count in it that comes from the folder goes stale the moment the folder moves.
fn set_overview_row(w: &AppWindow, key: &str, fresh: String) {
    if let Some(m) = w.get_d_overview().as_any().downcast_ref::<VecModel<Row>>() {
        for idx in 0..m.row_count() {
            let Some(mut r) = m.row_data(idx) else {
                continue;
            };
            if r.a.as_str() != key {
                continue;
            }
            if r.b.as_str() != fresh {
                r.b = fresh.into();
                m.set_row_data(idx, r);
            }
            return;
        }
    }
}

fn mods_on_disk(i: &Instance) -> usize {
    if i.is_bedrock() {
        i.config.bedrock_mods.len()
    } else {
        kokomc_core::mods::list(&i.mods_dir()).len()
    }
}

fn refresh_worlds(w: &AppWindow, i: &Instance) {
    let bedrock = i.is_bedrock();
    let b_worlds = if bedrock {
        kokomc_core::bedrock_worlds::list(i)
    } else {
        Vec::new()
    };
    let java_worlds = if bedrock {
        Vec::new()
    } else {
        kokomc_core::worlds::list_worlds(i)
    };
    let n = if bedrock {
        b_worlds.len()
    } else {
        java_worlds.len()
    };
    let worlds: Vec<Row> = if bedrock {
        b_world_rows(&b_worlds)
    } else {
        java_worlds.into_iter().map(java_world_row).collect()
    };
    w.set_d_worlds(ModelRc::from(Rc::new(VecModel::from(worlds))));
    if let Some(m) = w.get_d_overview().as_any().downcast_ref::<VecModel<Row>>() {
        for idx in 0..m.row_count() {
            let Some(mut r) = m.row_data(idx) else {
                continue;
            };
            let fresh = match r.a.as_str() {
                "worlds" => n.to_string(),
                "played" => played_value(i.config.play_time_secs),
                _ => continue,
            };
            if r.b.as_str() != fresh {
                r.b = fresh.into();
                m.set_row_data(idx, r);
            }
        }
    }
    w.set_d_info(
        if bedrock {
            format!("Bedrock Edition  {}", played(i.config.play_time_secs))
        } else {
            format!(
                "{}  {}  {}",
                i.config.mc_version,
                i.config.loader.kind.label(),
                played(i.config.play_time_secs)
            )
        }
        .into(),
    );
}

/// The newest log the logs tab would show, by path, empty when there is none.
fn newest_log(i: &Instance) -> String {
    kokomc_core::logs::list_logs(i)
        .first()
        .map(|l| l.path.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Draw the logs tab from the newest log and remember which file it came from.
fn draw_log(w: &AppWindow, layout: &Layout, i: &Instance) {
    let newest = kokomc_core::logs::list_logs(i)
        .first()
        .map(|l| l.path.clone());
    SHOWN_LOG.with(|c| {
        *c.borrow_mut() = newest
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    let log = newest
        .and_then(|p| kokomc_core::logs::read_log_tail(&p, 64_000, 200).ok())
        .unwrap_or_default();
    w.set_log_empty(log_empty_note(layout, i.id.as_str()).into());
    w.set_d_log(log.into());
}

/// What the logs tab says when it has no log to show. "It appears after the first launch" is only
/// true while nothing has been launched: a launch that ended before the game wrote anything - no
/// account, a crash on startup - leaves this tab empty with that sentence already spent, and the
/// activity page beside it saying the launch crashed. The last-launch record is what tells the two
/// apart, so the empty tab says which one it is looking at.
fn log_empty_note(layout: &Layout, id: &str) -> String {
    let last = kokomc_core::lastlaunch::LastLaunch::load(layout.root());
    if !last.instance.is_empty() && last.instance == id {
        return "no log from the last launch: it ended before the game wrote one.".to_string();
    }
    "no log yet. It appears after the first launch.".to_string()
}

/// The screenshots the shots tab shows: the newest twelve. Bedrock keeps them elsewhere and the
/// tab draws none.
fn shot_files(i: &Instance) -> Vec<kokomc_core::worlds::Screenshot> {
    if i.is_bedrock() {
        return Vec::new();
    }
    kokomc_core::worlds::list_screenshots(i)
        .into_iter()
        .take(12)
        .collect()
}

fn shot_name(p: &std::path::Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The screenshot file names the shots tab would draw now.
fn shot_names(i: &Instance) -> Vec<String> {
    shot_files(i).iter().map(|s| shot_name(&s.path)).collect()
}

/// Draw the shots tab from the folder and remember which files are on screen.
fn draw_shots(w: &AppWindow, i: &Instance) {
    let files = shot_files(i);
    SHOWN_SHOTS.with(|c| *c.borrow_mut() = files.iter().map(|s| shot_name(&s.path)).collect());
    let shots: Vec<slint::Image> = files
        .into_iter()
        .filter_map(|s| slint::Image::load_from_path(&s.path).ok())
        .collect();
    w.set_d_shots(ModelRc::from(Rc::new(VecModel::from(shots))));
}

/// The mod file names on disk, by name, by the same rule the mods list uses. Names only: this runs
/// every two seconds, and reading a jar's metadata for every mod each time is not worth it.
fn mod_names(i: &Instance) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(i.mods_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let lower = name.to_lowercase();
            let listed = lower.ends_with(".jar")
                || lower.ends_with(".zip")
                || lower.ends_with(".jar.disabled")
                || lower.ends_with(".zip.disabled");
            listed.then_some(name)
        })
        .collect();
    out.sort();
    out
}

/// The mod files the mods tab is showing right now.
fn shown_mod_files(w: &AppWindow) -> Vec<String> {
    let mut out: Vec<String> = w.get_d_mods().iter().map(|m| m.file.to_string()).collect();
    out.sort();
    out
}

/// Draw the mods tab from the folder, filtered by whatever is in the box, and the header count with
/// it. detail() and the two-second pass both come through here.
fn draw_mods(w: &AppWindow, layout: &Layout, i: &Instance) {
    let all_mods: Vec<ModRow> = kokomc_core::mods::list(&i.mods_dir())
        .into_iter()
        .map(|m| ModRow {
            a: if m.meta.name.is_empty() {
                m.file_name.clone().into()
            } else {
                m.meta.name.clone().into()
            },
            b: m.meta.version.clone().into(),
            c: if m.enabled { "on" } else { "off" }.into(),
            file: m.file_name.clone().into(),
            icon: mod_icon(
                &layout.cache().join("icons"),
                &i.mods_dir().join(&m.file_name),
            ),
        })
        .collect();
    let total = all_mods.len();
    let needle = w.get_d_mod_filter().trim().to_lowercase();
    let mods: Vec<ModRow> = if needle.is_empty() {
        all_mods
    } else {
        all_mods
            .into_iter()
            .filter(|m| mod_row_matches(m, &needle))
            .collect()
    };
    w.set_mods_count(mods_label_filtered(mods.len(), total).into());
    w.set_d_mods(ModelRc::from(Rc::new(VecModel::from(mods))));
}

/// The managed runtime ids on disk, by the rule java_manager uses: a directory named
/// `<vendor>-<major>`. Names only, so this does not size every runtime every two seconds.
fn java_ids(layout: &Layout) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(layout.java())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            if id.starts_with('.') {
                return None;
            }
            let (_, major) = id.rsplit_once('-')?;
            major.parse::<u32>().ok()?;
            Some(id)
        })
        .collect();
    out.sort();
    out
}

fn shown_java_ids(w: &AppWindow) -> Vec<String> {
    let mut out: Vec<String> = w.get_javas().iter().map(|r| r.a.to_string()).collect();
    out.sort();
    out
}

/// The recent rows the activity page would draw, as instance id and played text.
fn recent_keys(layout: &Layout) -> Vec<String> {
    let mut out: Vec<String> = recent_rows(layout)
        .into_iter()
        .map(|r| format!("{}|{}", r.id, r.played))
        .collect();
    out.sort();
    out
}

fn shown_recent_keys(w: &AppWindow) -> Vec<String> {
    let mut out: Vec<String> = w
        .get_recent()
        .iter()
        .map(|r| format!("{}|{}", r.id, r.played))
        .collect();
    out.sort();
    out
}

/// The sentence beside an armed delete button: what the press would take with it, counted now. The
/// arm computes it once, and a world or a mod that lands while the button is armed makes that count
/// wrong in the one place where a wrong number sits next to an action that cannot be undone.
/// What the delete sentence counts: the worlds and mods it would take, and the backups that would
/// stay. Read from disk every time, so the sentence can follow a backup made a second ago.
fn del_counts(layout: &Layout, i: &Instance) -> (usize, usize, usize) {
    let worlds = if i.is_bedrock() {
        kokomc_core::bedrock_worlds::list(i).len()
    } else {
        kokomc_core::worlds::list_worlds(i).len()
    };
    let mods = if i.is_bedrock() {
        i.config.bedrock_mods.len()
    } else {
        kokomc_core::mods::list(&i.mods_dir()).len()
    };
    (worlds, mods, backups_of(layout, &i.id))
}

fn refresh_del_note(w: &AppWindow, layout: &Layout, i: &Instance) {
    let (worlds, mods, backups) = del_counts(layout, i);
    w.set_d_del_note(del_note(&i.config.name, worlds, mods, backups).into());
    w.set_d_del_plain(del_note_plain(&i.config.name, worlds, mods, backups).into());
    SHOWN_DEL_COUNTS.with(|c| *c.borrow_mut() = Some((worlds, mods, backups)));
}

/// The accounts on disk, as uuid, name and whether it is the active one. Read every two seconds
/// while the accounts page is open, so it reads the file and nothing else.
fn account_keys(layout: &Layout) -> Vec<String> {
    let mut out: Vec<String> = match Accounts::load(&layout.accounts_file()) {
        Ok(a) => a
            .accounts
            .iter()
            .map(|r| format!("{}|{}|{}", r.uuid, r.name, a.active == r.uuid))
            .collect(),
        Err(_) => Vec::new(),
    };
    out.sort();
    out
}

fn shown_account_keys(w: &AppWindow) -> Vec<String> {
    let mut out: Vec<String> = w
        .get_accounts()
        .iter()
        .map(|r| format!("{}|{}|{}", r.uuid, r.name, r.active))
        .collect();
    out.sort();
    out
}

/// The set-up servers on disk, by name, version and kind.
fn server_keys(root: &std::path::Path) -> Vec<String> {
    let mut out: Vec<String> = kokomc_core::localserver::list(&root.join("servers"))
        .into_iter()
        .map(|e| {
            format!(
                "{}|{}|{}",
                e.name,
                e.mc,
                kokomc_core::localserver::kind_label(e.kind)
            )
        })
        .collect();
    out.sort();
    out
}

fn shown_server_keys(w: &AppWindow) -> Vec<String> {
    let mut out: Vec<String> = w
        .get_srv_list()
        .iter()
        .map(|r| format!("{}|{}|{}", r.a, r.b, r.c))
        .collect();
    out.sort();
    out
}

fn instance_ids(layout: &Layout) -> Vec<String> {
    Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .map(|i| i.id)
        .collect()
}

fn open_created(w: &AppWindow, id: &str) {
    w.invoke_open_instance(id.into());
    w.set_tab(0);
    w.set_page(4);
}

/// Keep the window the size it was left, so the launcher does not jump back to the default
/// every time. Size and maximized state are saved as the window closes.
fn remember_window(w: &AppWindow, layout: &Layout) {
    let win = w.window();
    let path = layout.settings_file();
    let mut s = Settings::load(&path).unwrap_or_default();
    let max = win.is_maximized();
    s.window_max = max;
    // A maximized window reports the screen size, so only a restored window is worth keeping.
    if !max {
        let sf = win.scale_factor();
        let size = win.size();
        if sf > 0.0 {
            let lw = (size.width as f32 / sf).round() as u32;
            let lh = (size.height as f32 / sf).round() as u32;
            if lw >= 640 && lh >= 480 {
                s.window_w = lw;
                s.window_h = lh;
            }
        }
    }
    let _ = s.save(&path);
}

/// What the detail page refuses to save, and the sentence it says instead. These are the messages a
/// person is most likely to meet - a typo in the memory field, an empty name, a java path that is
/// not there - and none of them could be tested while the rules sat inside the callback.
/// The instance a detail-page callback is working on, loaded the one way every one of them loads it,
/// with the one sentence they all say when its folder is gone. Pulled out of the callbacks so the
/// failure can be tested: an instance folder deleted while its page was open is a real case, and that
/// sentence is the only thing a person sees when it happens.
/// The filter the mod and pack search sends for an instance: its loader name when that loader has one,
/// and its Minecraft version. A search filtered by the wrong loader offers builds the instance cannot
/// run, so the mapping lives here where a test can see every kind, instead of inside the callback.
fn search_filter(config: &InstanceConfig) -> (Option<String>, Option<String>) {
    use kokomc_core::instance::LoaderKind;
    let loader = match config.loader.kind {
        LoaderKind::Fabric => Some("fabric"),
        LoaderKind::Quilt => Some("quilt"),
        LoaderKind::Forge => Some("forge"),
        LoaderKind::Neoforge => Some("neoforge"),
        LoaderKind::LiteLoader => Some("liteloader"),
        _ => None,
    };
    (loader.map(str::to_string), Some(config.mc_version.clone()))
}

fn open_instance(layout: &Layout, id: &str) -> Result<Instance, &'static str> {
    Instance::load(&layout.instances().join(id)).map_err(|_| "could not open instance")
}

fn check_detail(name: &str, mem: &str, java: &str) -> Result<Option<u32>, &'static str> {
    let mem = mem.trim();
    let max_mem = if mem.is_empty() {
        None
    } else {
        match mem.parse::<u32>() {
            Ok(m) if m >= 512 => Some(m),
            _ => return Err("memory must be a number of MB, 512 or more"),
        }
    };
    if name.trim().is_empty() {
        return Err("an instance needs a name");
    }
    let java_path = java.trim();
    if !java_path.is_empty() && !std::path::Path::new(java_path).is_file() {
        return Err("java path is not a file; leave it empty to use the default");
    }
    Ok(max_mem)
}

/// The state the server page writes its line and its button states from. One struct rather than a
/// long argument list: a state walk reads as a state this way, and a new fact about the page gets a
/// field instead of a longer call.
#[derive(Clone, Copy)]
pub struct ServerState<'a> {
    pub running: bool,
    pub eula: bool,
    pub ready: bool,
    pub kind: &'a str,
    pub name: &'a str,
    pub version: &'a str,
    pub newest: &'a str,
    /// The version the server with this name is already on, empty when the name is free.
    pub existing: &'a str,
}

impl ServerState<'_> {
    fn version(&self) -> &str {
        self.version.trim()
    }
    fn newest(&self) -> &str {
        self.newest.trim()
    }
    fn existing(&self) -> &str {
        self.existing.trim()
    }
    fn name(&self) -> &str {
        if self.name.trim().is_empty() {
            "local"
        } else {
            self.name.trim()
        }
    }
}

/// Whether set up can do anything from this state. The line under the buttons names the gate it is
/// missing, so the button is muted for exactly the states that line names: a version in the field,
/// the EULA, a server that is not already running, and no server on another version behind the name
/// in the field, because set up writes into that folder and would replace it in place.
pub fn srv_set_up_enabled(st: ServerState<'_>) -> bool {
    !st.running
        && st.eula
        && !st.version().is_empty()
        && (st.existing().is_empty() || st.existing() == st.version())
}

/// geyser writes plugins/ for a server that exists and is Paper, and takes effect on its next
/// start, so it stays live while one runs.
pub fn srv_geyser_enabled(ready: bool, kind: &str) -> bool {
    ready && kind == "paper"
}

/// start runs a server that exists, and stop stops the one that is running: the same button, so it
/// is live in either of those states and muted only when there is nothing to run yet.
pub fn srv_start_enabled(running: bool, ready: bool) -> bool {
    running || ready
}

/// What the server page says about its muted buttons. Each line names the gate holding them right
/// now, in the order set up checks them: a running server comes before everything, then the
/// version, then the EULA, then a replacement the person did not ask for. A line that names a step
/// already done is the same fault in the other direction, so newest is offered only for an empty
/// field that has something to pick from.
pub fn srv_hint(st: ServerState<'_>) -> String {
    let version = st.version();
    let newest = st.newest();
    let existing = st.existing();
    let name = st.name();
    if st.running {
        // geyser only writes plugins/, which the server reads when it starts, so it stays live while
        // the server runs and this line says when it takes effect. set up replaces the jar under a
        // running server, so that one waits for stop.
        let mut line =
            "a server is running here, so set up is muted: press stop in the row above first."
                .to_string();
        if st.ready && st.kind == "paper" {
            line.push_str(" geyser can be added now; it applies on the next start.");
        }
        line
    } else if version.is_empty() {
        // set up checks the version before the EULA, so this is the first gate a person meets, and
        // the field it wants is the one above the buttons.
        if newest.is_empty() {
            "set up needs a Minecraft version first: type one in the minecraft version field."
                .to_string()
        } else {
            format!(
                "set up needs a Minecraft version first: press newest to use {newest}, or type one."
            )
        }
    } else if !st.eula {
        "set up will not run without the Minecraft EULA: tick accept the Minecraft EULA, then press set up."
            .to_string()
    } else if !existing.is_empty() && existing != version {
        // set up writes the jar and the version into the folder of the server that already has this
        // name, so on another version it replaces that server in place. The world stays and the older
        // version cannot open it again, which is the part a person cannot undo.
        format!(
            "set up would replace the {name} server, which is on {existing}, with {version}. the world stays, and {existing} cannot open it again once {version} has. change the name to set up a second server, or put {existing} back."
        )
    } else if !st.ready {
        "geyser and start unlock once a server exists here: press set up.".to_string()
    } else if st.kind != "paper" {
        format!("geyser is for Paper servers; this one is {}.", st.kind)
    } else {
        String::new()
    }
}

/// What the server page says about Java for the version in its field. Quiet when the version will
/// run on the Java installed here; otherwise it names the requirement and where the shortfall is.
/// `installed` is `None` when the java binary could not be read and `required` is `None` when the
/// version's requirement cannot be established, and both say so instead of implying it is fine.
pub fn srv_java_note(version: &str, required: Option<u32>, installed: Option<u32>) -> String {
    let version = version.trim();
    if version.is_empty() {
        return String::new();
    }
    match (required, installed) {
        (Some(need), Some(have)) if need > have => format!(
            "{version} needs Java {need}; this machine has Java {have}, so starting it fetches Adoptium Temurin {need} once."
        ),
        (Some(_), Some(_)) => String::new(),
        (Some(need), None) => format!(
            "{version} needs Java {need}. could not read the installed Java here, so whether it will run is unknown."
        ),
        (None, Some(have)) => format!(
            "cannot tell which Java {version} needs, so it will run on the newest Java here, Java {have}."
        ),
        (None, None) => {
            "cannot tell which Java this version needs, and could not read the installed Java either."
                .to_string()
        }
    }
}

/// A launch whose files are being fetched while a game is open. The game slot stays one at a
/// time; fetching is what a person can do beside a game, so the next request in line starts
/// fetching at once and only the game start itself waits for the slot.
#[derive(Clone, Debug)]
struct Preparing {
    id: String,
    pid: u32,
    ready: bool,
    detail: String,
}

/// What a waiting row says. A request whose files are being fetched beside a game says so and
/// carries the line its fetch last printed; one that has its files says what it is waiting for.
fn queue_row_words(i: usize, prep: Option<&Preparing>) -> (String, String) {
    match prep {
        Some(p) if p.ready => (
            "ready".to_string(),
            "starts when the game stops".to_string(),
        ),
        Some(p) if !p.detail.is_empty() => ("fetching".to_string(), p.detail.clone()),
        Some(_) => (
            "fetching".to_string(),
            "getting its files ready".to_string(),
        ),
        None => (
            "queued".to_string(),
            if i == 0 {
                "next".to_string()
            } else {
                format!("{} in line", i + 1)
            },
        ),
    }
}

/// Who gets the slot when a game ends.
#[derive(Debug, PartialEq, Eq)]
enum Next {
    Start(String),
    WaitForFiles(String),
    Nothing,
}

/// The slot goes to the head of the line. A head whose files are still being fetched waits for
/// its own fetch to finish, because that fetch is what starts it; anything else starts now.
fn after_game_ends(queue: &[String], prep: Option<&Preparing>) -> Next {
    let Some(head) = queue.first() else {
        return Next::Nothing;
    };
    match prep {
        Some(p) if &p.id == head && !p.ready => Next::WaitForFiles(head.clone()),
        _ => Next::Start(head.clone()),
    }
}

/// What a launch row says when it ends. A launch stopped before the game ever started spent its
/// time fetching files, so "ran 3 s" would read as play time beside a game that never ran.
fn end_note(ok: bool, stopped: bool, game_started: bool, cli_note: &str, took: &str) -> String {
    if !ok && !stopped {
        return failure_note(cli_note, took);
    }
    if stopped && !game_started {
        return format!("stopped after {took}");
    }
    format!("ran {took}")
}

/// A megabyte count with the decimal dropped, truncated rather than rounded so the reading never
/// says more than was moved. A value it cannot read is left as it came.
fn whole_mb(v: &str) -> String {
    let t = v.trim().trim_end_matches(" MB").trim();
    match t.parse::<f64>() {
        Ok(n) if n.is_finite() && n >= 0.0 => format!("{}", n as u64),
        _ => t.to_string(),
    }
}

/// The counts in the shortest form that is still true: "3938/3948 · 878.1/917.7 MB". A row also
/// has to hold the state, the name and two buttons, and at 760 the long form left no room for the
/// pause button. Every number survives this; only the words "files" and "of" go.
fn compact_counts(counts: &str) -> String {
    // A launch line carries the word "downloaded" in front of the counts; a row has no room for it.
    let counts = counts.trim_start_matches("downloaded ");
    let mut parts = counts.split(", ");
    let files = parts.next().unwrap_or(counts).trim_end_matches(" files");
    match parts.next() {
        Some(mb) => match mb.split_once(" of ") {
            // Whole megabytes: a row at 760 is about 9px a character, and the decimal on both
            // sides costs a character and a half each. Truncated, so the reading never overstates.
            Some((done, total)) => format!("{files} · {}/{} MB", whole_mb(done), whole_mb(total)),
            None => format!("{files} · {mb}"),
        },
        None => files.to_string(),
    }
}

/// The counts and the file a download line carries, in one line for a row that has no bar.
fn progress_detail(line: &str) -> String {
    let body = line.trim_start_matches("downloaded ");
    let (counts, file) = match body.split_once(" | ") {
        Some((c, f)) => (c.to_string(), f.to_string()),
        None => (body.to_string(), String::new()),
    };
    let counts = compact_counts(&counts);
    match file_label(&file) {
        Some(name) => format!("{counts} · {name}"),
        None => counts,
    }
}

/// How much longer a download has, said only when the readings can support it.
///
/// Two readings are not a rate: a run of tiny files and a stall look the same over five seconds.
/// So the estimate waits for a few seconds of downloading and a couple of megabytes moved before
/// it says anything, and it stops changing its mind while the rate swings - a number that jumps
/// between 3 minutes and 40 is worse than no number, because the person stops believing the row.
/// The minutes are floored, never rounded up, the same rule as the counts: "about 3 min" means at
/// least three minutes are left.
pub(crate) struct Eta {
    start: Option<(std::time::Instant, f64)>,
    prev: Option<(std::time::Instant, f64)>,
    last_rate: Option<f64>,
    text: Option<String>,
}

const ETA_MIN_SECS: f64 = 8.0;
const ETA_MIN_MOVED_MB: f64 = 2.0;
/// The rate may not halve or double between two readings before the estimate is trusted again.
const ETA_RATE_SWING: f64 = 0.5;
/// How much time a reading has to cover before it can carry a rate. The window slides: it starts
/// again at the last reading that produced a number, so a tick arriving half a second after the
/// last one does not become a rate of its own.
const ETA_WINDOW_SECS: f64 = 3.0;

impl Eta {
    fn new() -> Self {
        Eta {
            start: None,
            prev: None,
            last_rate: None,
            text: None,
        }
    }

    /// Feed one progress line. Some(text) is what to show; None is silence.
    fn feed(&mut self, line: &str, now: std::time::Instant) -> Option<String> {
        let (done, total) = mb_pair(line)?;
        let (t0, done0) = match self.start {
            Some(v) => v,
            None => {
                self.start = Some((now, done));
                self.prev = Some((now, done));
                return None;
            }
        };
        // The rate is measured over the last window, not since the start: a burst of small files
        // at the beginning would otherwise keep an optimistic average alive for the whole fetch.
        let (tp, donep) = self.prev.unwrap_or((t0, done0));
        let secs = now.duration_since(t0).as_secs_f64();
        let moved = done - done0;
        let win_secs = now.duration_since(tp).as_secs_f64();
        if total <= done
            || secs < ETA_MIN_SECS
            || moved < ETA_MIN_MOVED_MB
            || win_secs < ETA_WINDOW_SECS
        {
            return self.text.clone();
        }
        self.prev = Some((now, done));
        let rate = (done - donep) / win_secs;
        if let Some(prev) = self.last_rate {
            if rate < prev * (1.0 - ETA_RATE_SWING) || rate > prev * (1.0 + ETA_RATE_SWING) {
                // Too uneven to add a new number; the last honest one stays until the rate settles.
                self.last_rate = Some(rate);
                return self.text.clone();
            }
        }
        self.last_rate = Some(rate);
        let left = (total - done) / rate;
        let text = eta_sentence(left);
        if text.is_empty() {
            return self.text.clone();
        }
        self.text = Some(text.clone());
        Some(text)
    }
}

/// The words for a number of seconds left. Floored, never rounded up.
fn eta_sentence(left_secs: f64) -> String {
    if !left_secs.is_finite() || left_secs <= 0.0 {
        return String::new();
    }
    if left_secs < 60.0 {
        return "under a minute left".to_string();
    }
    let mins = (left_secs / 60.0).floor() as u64;
    if mins >= 60 {
        return format!("over {} h left", mins / 60);
    }
    format!("about {mins} min left")
}

/// The megabytes in a progress line, as (done, total).
///
/// The line reads "882.7 MB of 917.7 MB", not "882.7 of 917.7 MB": the unit sits before the word
/// "of", so the number is the token before it, not the one before that. Reading the wrong side of
/// the unit is what made the first version of the estimate silent in the window while its test,
/// written against the tidier format, passed.
fn mb_pair(line: &str) -> Option<(f64, f64)> {
    let i = line.find(" of ")?;
    let mut words = line[..i].split_whitespace().rev();
    let last = words.next()?;
    let done = if last.eq_ignore_ascii_case("mb") {
        words.next()?.parse::<f64>().ok()?
    } else {
        last.parse::<f64>().ok()?
    };
    let total = line[i + 4..]
        .split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()?;
    if total > 0.0 && done >= 0.0 {
        Some((done, total))
    } else {
        None
    }
}

/// End a process the launcher started, the way the stop button ends a launch: Ctrl+C on unix so
/// it can finish tidily, the whole tree on Windows.
/// A pack install or import running in its own process. The activity page shows it as a row with
/// a cancel, because an install whose only sign is the sheet that started it disappears the moment
/// that sheet closes, and a pack takes minutes.
#[derive(Clone, Debug)]
struct Install {
    /// The row's handle. Cancel names it, so a press acts on that import and no other.
    id: u64,
    /// `installing` while its importer runs, `cancelling` between the press and the child going.
    state: String,
    name: String,
    pid: u32,
    started: std::time::Instant,
    /// The instances that existed when this started. Cancelling may remove only what appeared
    /// after this set, never an instance the person made before the install began.
    before: std::collections::BTreeSet<String>,
    /// True when the install creates a new instance (a pack): cancelling may remove the
    /// half-built folder. An import into an instance that already exists is the person's and is
    /// left alone.
    creates_instance: bool,
    /// The instance id the importer itself printed when it created the folder. Cleanup uses this
    /// and only this: a difference between two directory listings would take an instance somebody
    /// else made while this install ran.
    owned: Option<String>,
    /// The last line the install printed, which the row shows and the cancel note quotes.
    detail: String,
    /// What this row was asked to do. A failed row keeps it so the same job can be started again
    /// with the same arguments; a row that has none cannot be retried.
    spec: Option<JobSpec>,
}

/// Every import this run knows about, in the order they were started. One entry per import is
/// what the page draws, so two live imports are two rows and each has its own cancel.
type Installs = std::sync::Arc<std::sync::Mutex<Vec<Install>>>;

/// Ids are unique for the life of the process: a row's cancel must never reach a later import.
fn next_import_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The import list, locked. A poisoned lock means another thread panicked while holding it,
/// which cannot leave this record in a state worth refusing to read: take what is there.
fn lock_installs(installs: &Installs) -> std::sync::MutexGuard<'_, Vec<Install>> {
    match installs.lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    }
}

/// Add an import and hand back its id. The record carries the id the caller put in it.
fn imp_add(installs: &Installs, i: Install) -> u64 {
    let id = i.id;
    let mut g = lock_installs(installs);
    g.retain(|x| x.id != id);
    g.push(i);
    id
}

/// True once this import is no longer in the list: cancelled, finished or failed.
fn imp_gone(installs: &Installs, id: u64) -> bool {
    !lock_installs(installs).iter().any(|i| i.id == id)
}

fn imp_state(installs: &Installs, id: u64) -> Option<String> {
    lock_installs(installs)
        .iter()
        .find(|i| i.id == id)
        .map(|i| i.state.clone())
}

/// Imports run one at a time. Two importers writing one data directory is not something this app
/// can promise is safe, and the one time it happened the second folder was created and no bytes
/// ever landed in it. This mutex is that one-at-a-time, and the queue is what waits on it.
static IMPORTER: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Wait for the importer's turn, and hold it for as long as the guard lives. A row whose import
/// is still waiting says what it is waiting for, and an import cancelled while it waits never
/// starts. Id 0 means the caller is not a tracked import: it waits its turn and nothing else.
/// What the browse sheet says about a batch it just started. A batch that has to wait behind
/// another says so in the same words its activity row uses, so the two surfaces cannot disagree
/// about one batch: the sheet said "installing 1 pack..." while the page said "queued".
fn batch_words(ahead: Option<&str>, count: &str) -> String {
    match ahead {
        Some(a) => format!("queued: waiting for {a} to finish"),
        None => format!("installing {count}..."),
    }
}

fn importer_turn(
    weak: &slint::Weak<AppWindow>,
    installs: &Installs,
    id: u64,
) -> Option<std::sync::MutexGuard<'static, ()>> {
    if id != 0 {
        let ahead = lock_installs(installs)
            .iter()
            .filter(|i| i.id != id && i.state == "installing")
            .map(|i| i.name.clone())
            .next_back();
        if let Some(a) = ahead {
            if let Some(i) = lock_installs(installs).iter_mut().find(|i| i.id == id) {
                i.state = "queued".to_string();
                i.detail = format!("waiting for {a} to finish");
            }
            let slot = installs.clone();
            let words = batch_words(Some(&a), "");
            let _ = weak.upgrade_in_event_loop(move |w| {
                w.set_browse_status(words.clone().into());
                w.set_browse_note(words.clone().into());
                // The tab that started the batch says the same thing the page does.
                w.set_mods_status(words.into());
                sync_imp_rows(&w, &slot);
            });
        }
    }
    let guard = match IMPORTER.lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    };
    if id == 0 {
        return Some(guard);
    }
    // Cancelled while it waited: nothing starts, and the guard goes back with the return.
    if imp_gone(installs, id) {
        return None;
    }
    let mut started = false;
    if let Some(i) = lock_installs(installs).iter_mut().find(|i| i.id == id) {
        if i.state == "queued" {
            i.state = "installing".to_string();
            i.detail = String::new();
            started = true;
        }
    }
    if started {
        let slot = installs.clone();
        let _ = weak.upgrade_in_event_loop(move |w| w.set_browse_note("".into()));
        let _ = weak.upgrade_in_event_loop(move |w| sync_imp_rows(&w, &slot));
    }
    Some(guard)
}

/// The importer says which instance it is building; that is the only path cancel may remove.
fn imp_owned(installs: &Installs, id: u64, instance: &str) {
    if let Some(i) = lock_installs(installs).iter_mut().find(|i| i.id == id) {
        i.owned = Some(instance.to_string());
    }
}

fn imp_pid(installs: &Installs, id: u64, pid: u32) {
    if let Some(i) = lock_installs(installs).iter_mut().find(|i| i.id == id) {
        i.pid = pid;
    }
}

fn imp_detail(w: &AppWindow, installs: &Installs, id: u64, line: &str) {
    if let Some(i) = lock_installs(installs).iter_mut().find(|i| i.id == id) {
        i.detail = line.to_string();
    }
    sync_imp_rows(w, installs);
}

/// The page draws one row per import, straight off the list. Called after any change to it, so
/// the rows cannot drift from what the app actually remembers.
fn sync_imp_rows(w: &AppWindow, installs: &Installs) {
    let rows: Vec<ImpRow> = lock_installs(installs)
        .iter()
        .map(|i| ImpRow {
            id: i.id as i32,
            name: i.name.clone().into(),
            state: i.state.clone().into(),
            detail: i.detail.clone().into(),
            // Nothing is running to cancel once a row has failed: its button dismisses the row.
            action: if i.state == "failed" {
                "dismiss".into()
            } else {
                "cancel".into()
            },
            can_retry: i.state == "failed" && i.spec.is_some(),
        })
        .collect();
    w.set_imp_rows(ModelRc::from(Rc::new(VecModel::from(rows))));
}

/// What a row was asked to do. The arguments are the ones the child gets after
/// `--data-dir <root>`; the sheet says which streamer drove it and which status line it feeds.
/// Keeping this on the row is what makes a failed row retryable with the same arguments, which is
/// what makes the kept .part a resume rather than a start.
#[derive(Clone, Debug)]
struct JobSpec {
    argv: Vec<String>,
    sheet: Sheet,
    name: String,
    creates_instance: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sheet {
    Browse,
    Mods,
}

/// The arguments a pack target runs with, in one place: the sheet builds them here, and a retry
/// reuses what the row kept rather than building them again from a target it no longer has.
fn pack_argv(target: &PackTarget) -> Vec<String> {
    match target {
        PackTarget::Ftb(id) => vec!["import".to_string(), format!("ftb:{id}")],
        PackTarget::Slug(slug) => {
            vec!["mods".to_string(), "pack-install".to_string(), slug.clone()]
        }
        PackTarget::Technic(slug, b) => {
            let mut r = format!("technic:{slug}");
            if let Some(b) = b {
                r.push(':');
                r.push_str(b);
            }
            vec!["import".to_string(), r]
        }
        PackTarget::Atl(pack, v) => {
            let mut r = format!("atl:{pack}");
            if let Some(v) = v {
                r.push(':');
                r.push_str(v);
            }
            vec!["import".to_string(), r]
        }
    }
}

/// Start one import and hand back its row id. Every path that starts an import comes through here,
/// so a row always carries the spec it would need to run again.
fn start_job(w: &AppWindow, installs: &Installs, layout: &Layout, spec: JobSpec) -> Option<u64> {
    let exe = std::env::current_exe().ok()?;
    let root = layout.root().to_path_buf();
    let before: std::collections::BTreeSet<String> = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .map(|i| i.id)
        .collect();
    let iid = imp_add(
        installs,
        Install {
            id: next_import_id(),
            state: "installing".to_string(),
            name: spec.name.clone(),
            pid: 0,
            started: std::time::Instant::now(),
            before: before.clone(),
            creates_instance: spec.creates_instance,
            owned: None,
            detail: format!("downloading {}", spec.name),
            spec: Some(spec.clone()),
        },
    );
    sync_imp_rows(w, installs);
    let weak = w.as_weak();
    let slot = installs.clone();
    let lay = (*layout).clone();
    std::thread::spawn(move || {
        let mut cmd = kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
        cmd.arg("--data-dir").arg(&root);
        for a in &spec.argv {
            cmd.arg(a);
        }
        let sheet = spec.sheet;
        let creates = spec.creates_instance;
        let head = spec.name.clone();
        let msg = match sheet {
            Sheet::Browse => stream_pack(
                weak.clone(),
                head.clone(),
                cmd,
                slot.clone(),
                iid,
                lay.clone(),
            ),
            Sheet::Mods => stream_mods(
                weak.clone(),
                head.clone(),
                cmd,
                slot.clone(),
                iid,
                lay.clone(),
            ),
        };
        let shown = match sheet {
            Sheet::Browse => format!("{head}: {msg}"),
            Sheet::Mods => {
                if msg.starts_with("failed") {
                    msg.clone()
                } else {
                    format!("done: {msg}")
                }
            }
        };
        let root3 = root.clone();
        let before3 = before.clone();
        let _ = weak.upgrade_in_event_loop(move |w| {
            match sheet {
                Sheet::Browse => w.set_browse_status(shown.into()),
                Sheet::Mods => w.set_mods_status(shown.into()),
            }
            if creates {
                open_new_instance(&w, &root3, &before3);
            }
        });
    });
    Some(iid)
}

/// Ask a failed row to run the job it was given, again. The row goes as the new one goes up, so the
/// page shows one job and not two, and the arguments are the ones it ran before - which is what lets
/// the child pick up the kept .part instead of starting over.
fn retry_import(w: &AppWindow, installs: &Installs, layout: &Layout, id: u64) {
    let spec = {
        let g = lock_installs(installs);
        match g.iter().find(|i| i.id == id) {
            Some(i) if i.state == "failed" => i.spec.clone(),
            _ => None,
        }
    };
    let Some(spec) = spec else { return };
    imp_end(w, installs, layout, id);
    let _ = start_job(w, installs, layout, spec);
}

/// One import's row goes away and the page catches up: the instance list and the header were
/// both read before this install existed, and a pack that has just landed is an instance now.
/// A failed import keeps its row. The sentence was always there - `import_end_message` builds
/// "failed: {why}" from the child's last stderr line - and it used to be thrown away with the row,
/// which is why a failed install left nothing on the page. The row stays until the person dismisses
/// it: a later import, into that instance or any other, does not take it away.
fn imp_fail(w: &AppWindow, installs: &Installs, layout: &Layout, id: u64, note: &str) {
    {
        let mut g = lock_installs(installs);
        let Some(i) = g.iter_mut().find(|i| i.id == id) else {
            return;
        };
        i.state = "failed".to_string();
        i.detail = note.to_string();
        i.pid = 0;
    }
    sync_imp_rows(w, installs);
    set_instance_list(w, layout);
    w.invoke_refresh_total();
}

fn imp_end(w: &AppWindow, installs: &Installs, layout: &Layout, id: u64) {
    let mut g = lock_installs(installs);
    let before = g.len();
    g.retain(|i| i.id != id);
    let gone = g.len() != before;
    drop(g);
    if !gone {
        return;
    }
    sync_imp_rows(w, installs);
    set_instance_list(w, layout);
    w.invoke_refresh_total();
}

/// What a cancelled install says. A pack that was being installed is removed, and only the
/// instances that appeared after it started can be touched; an import into an instance that
/// already existed keeps the instance and whatever landed in it.
fn cancel_import_note(i: &Install, layout: &Layout, took: &str) -> String {
    let at = if i.detail.is_empty() {
        String::new()
    } else {
        format!(", at {}", i.detail)
    };
    if !i.creates_instance {
        return format!(
            "stopped {took}{at}; {} is still there and whatever landed stays",
            i.name
        );
    }
    // Only the instance the importer itself named may be removed. Without that name the folder
    // is left alone: an unfinished instance a person can delete is survivable, deleting one they
    // made while the install ran is not.
    let Some(id) = i.owned.as_deref() else {
        // Nothing is deleted without a name. Whether anything was left is still worth saying:
        // a cancel in the first seconds often leaves no folder at all, and sending someone to
        // delete a folder that is not there is its own kind of wrong. This reads the directory
        // itself, not the instance list, because a half-built folder is not a valid instance yet
        // and is exactly what this sentence is about.
        let mut now: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        if let Ok(rd) = std::fs::read_dir(layout.instances()) {
            for e in rd.flatten() {
                if e.path().is_dir() {
                    if let Some(n) = e.file_name().to_str() {
                        now.insert(n.to_string());
                    }
                }
            }
        }
        if now.difference(&i.before).next().is_none() {
            return format!("stopped {took}{at}; nothing was left behind");
        }
        return format!(
            "stopped {took}{at}; something may be unfinished. Check the instance list before you play"
        );
    };
    let dir = layout.instances().join(id);
    if !dir.exists() {
        return format!("stopped {took}{at}; nothing had been written yet");
    }
    match std::fs::remove_dir_all(&dir) {
        Ok(_) => format!("stopped {took}{at}; the half-built instance was removed"),
        Err(_) => format!(
            "stopped {took}{at}; the half-built instance could not be removed and is still in the list"
        ),
    }
}

/// What a failed import says and leaves. The rule is the cancel rule, applied to the other exit:
/// only the folder the importer itself named may be removed, and never one that existed before it
/// started. Where ownership cannot be proven the folder stays and the sentence says so, because a
/// folder left behind is a small annoyance and a folder deleted that was not ours is not.
fn failed_import_note(i: &Install, layout: &Layout, why: &str) -> String {
    // `import_end_message` already prefixes its sentence with "failed: "; the row prints the state
    // word in its own column, so the sentence does not repeat it. The caller that shows the same
    // sentence as a status line, where no column says the word, puts it back before showing it.
    let why = why.strip_prefix("failed: ").unwrap_or(why);
    if !i.creates_instance {
        // The reason first, then the kept file, then what stays. The row elides this line at a
        // narrow width, and the clause a person needs at that moment is the one about the file a
        // retry resumes, not the name they can already see in the first column.
        return format!(
            "{why}; a half-downloaded file is kept, so a retry resumes it; {} is still there and whatever landed stays",
            i.name
        );
    }
    let Some(id) = i.owned.as_deref() else {
        return format!(
            "{why}; something may be unfinished. Check the instance list before you play"
        );
    };
    let dir = layout.instances().join(id);
    if !dir.exists() {
        return why.to_string();
    }
    match std::fs::remove_dir_all(&dir) {
        Ok(_) => format!("{why}; the half-built instance was removed"),
        Err(_) => {
            format!("{why}; the half-built instance could not be removed and is still in the list")
        }
    }
}

fn stop_process(pid: u32) -> bool {
    #[cfg(unix)]
    {
        // SIGINT is the polite one, and the one a game or an importer understands as "stop now".
        // It is not enough on its own: a child inherits an ignored SIGINT from anything that masked
        // it (a background shell, a supervisor), and then it keeps running. Cancel used to send
        // only that signal, remove the folder and say "stopped" while the process went on writing.
        // So each signal is followed by a wait, and the answer is whether the child is gone.
        for (sig, wait_ms) in [("-INT", 1200), ("-TERM", 900), ("-KILL", 600)] {
            let _ = std::process::Command::new("kill")
                .arg(sig)
                .arg(pid.to_string())
                .status();
            // A stopped child cannot act on the signal it was just given.
            let _ = std::process::Command::new("kill")
                .arg("-CONT")
                .arg(pid.to_string())
                .status();
            let mut left = wait_ms;
            while left > 0 {
                if process_gone(pid) {
                    return true;
                }
                std::thread::sleep(std::time::Duration::from_millis(60));
                left -= 60;
            }
        }
        process_gone(pid)
    }
    #[cfg(not(unix))]
    {
        let _ = kokomc_core::platform::with_no_window(std::process::Command::new("taskkill"))
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .status();
        true
    }
}

/// Whether a pid is gone. A zombie answers `kill -0` and counts as gone here: it has stopped
/// writing, and its parent reaps it.
#[cfg(unix)]
fn process_gone(pid: u32) -> bool {
    if cfg!(target_os = "linux") {
        return match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(s) => match s.rsplit_once(')') {
                Some((_, rest)) => !matches!(
                    rest.trim_start().chars().next(),
                    Some('R' | 'S' | 'D' | 'T' | 't' | 'W' | 'I' | 'P')
                ),
                None => false,
            },
            Err(_) => true,
        };
    }
    // No /proc: ask the signal that signals nothing.
    std::process::Command::new("kill")
        .arg("-0")
        .arg(pid.to_string())
        .status()
        .map(|s| !s.success())
        .unwrap_or(true)
}

/// Start fetching the files the next request in line needs, beside the game that holds the slot.
/// `--print-command` is the prepare phase a real launch runs - it resolves the version, fetches
/// the assets, picks a Java and builds the command line - and stops before starting the game,
/// so this is the launch path and not a second way of launching.
/// A download-only run: the files an instance needs, fetched without starting the game. The child
/// is the same `launch --print-command` the queue's fetch uses, so the progress lines, the kept
/// partial files and the way a stop is handled are the same code.
struct DlJob {
    id: String,
    pid: u32,
}

/// Fetch one instance's files and stop, reporting into the page's own line. The command is built by
/// the caller so a test can run a child that says what it would have downloaded.
/// The child's last line of stderr, waited for briefly when it has not landed yet. A download that
/// exits leaves its reason in the reader thread's hands for a moment, and a page that says
/// "did not finish" with no reason, when the reason exists, reports a result before it is known.
fn failure_reason(last: &std::sync::Arc<std::sync::Mutex<String>>) -> String {
    let mut why = last.lock().map(|t| t.clone()).unwrap_or_default();
    for _ in 0..10 {
        if !why.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
        why = last.lock().map(|t| t.clone()).unwrap_or_default();
    }
    why
}

fn start_download(
    w: &AppWindow,
    layout: &Layout,
    id: &str,
    job: Rc<std::cell::RefCell<Option<DlJob>>>,
    mut cmd: std::process::Command,
) {
    cmd.stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped());
    let Ok(mut c) = cmd.spawn() else {
        w.set_d_dl(format!("could not start the download for {id}").into());
        w.set_d_dl_running(false);
        *job.borrow_mut() = None;
        return;
    };
    let pid = c.id();
    *job.borrow_mut() = Some(DlJob {
        id: id.to_string(),
        pid,
    });
    w.set_d_dl_running(true);
    w.set_d_dl("fetching the files".into());

    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let last_line = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    if let Some(err) = c.stderr.take() {
        let tail = last_line.clone();
        std::thread::spawn(move || {
            use std::io::BufRead;
            for line in std::io::BufReader::new(err).lines() {
                let Ok(line) = line else { break };
                if line.starts_with("downloaded ") {
                    let _ = tx.send(progress_detail(&line));
                } else if !line.trim().is_empty() {
                    if let Ok(mut t) = tail.lock() {
                        *t = line.trim().to_string();
                    }
                }
            }
        });
    }
    let (dtx, drx) = std::sync::mpsc::channel::<bool>();
    std::thread::spawn(move || {
        let ok = c.wait().map(|s| s.success()).unwrap_or(false);
        let _ = dtx.send(ok);
    });

    let weak = w.as_weak();
    let layout2 = layout.clone();
    let job2 = job.clone();
    let id2 = id.to_string();
    let timer = Rc::new(slint::Timer::default());
    let t2 = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(300),
        move || {
            let Some(w) = weak.upgrade() else { return };
            // Stopped, or replaced: this window no longer holds that fetch.
            if job2.borrow().as_ref().map(|j| j.id.clone()) != Some(id2.clone()) {
                t2.stop();
                return;
            }
            while let Ok(line) = rx.try_recv() {
                w.set_d_dl(line.into());
            }
            match drx.try_recv() {
                Ok(true) => {
                    t2.stop();
                    *job2.borrow_mut() = None;
                    w.set_d_dl_running(false);
                    w.set_d_dl(format!("files ready: {id2}").into());
                    // The page's counts and the overview's file rows changed while it ran.
                    detail(&w, &layout2, &id2);
                }
                Ok(false) => {
                    t2.stop();
                    *job2.borrow_mut() = None;
                    w.set_d_dl_running(false);
                    let why = failure_reason(&last_line);
                    // A version that is not in the list at all is not a download that went wrong:
                    // nothing could ever install on it, so the page says the same thing the sheet
                    // says, with the way out, instead of passing on "version 9.99.99 not found".
                    let said = if why.contains("version") && why.contains("not found") {
                        let mc = Instance::load(&layout2.instances().join(&id2))
                            .map(|i| i.config.mc_version)
                            .unwrap_or_default();
                        version_missing_page_note(
                            &format!("the download for {id2} did not finish"),
                            &mc,
                            "press download files again",
                        )
                    } else if why.is_empty() {
                        format!("the download for {id2} did not finish")
                    } else {
                        format!(
                            "the download for {id2} did not finish: {}",
                            short_reason(&why)
                        )
                    };
                    w.set_d_dl(said.into());
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => t2.stop(),
            }
        },
    );
}

fn start_prepare(
    w: &AppWindow,
    layout: &Layout,
    queue: &Rc<std::cell::RefCell<Vec<String>>>,
    preparing: &Rc<std::cell::RefCell<Option<Preparing>>>,
    launch_pid: u32,
) {
    // Only beside a launch this window is running: the slot is a game, and a window with no
    // launch of its own has no game holding one.
    if launch_pid == 0 || preparing.borrow().is_some() || w.get_running_id().is_empty() {
        return;
    }
    let Some(id) = queue.borrow().first().cloned() else {
        return;
    };
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let child = kokomc_core::platform::with_no_window(std::process::Command::new(exe))
        .arg("--data-dir")
        .arg(layout.root())
        .arg("launch")
        .arg(&id)
        .arg("--print-command")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn();
    let Ok(mut c) = child else {
        toast(w, &format!("could not fetch the files for {id}"));
        return;
    };
    let pid = c.id();
    *preparing.borrow_mut() = Some(Preparing {
        id: id.clone(),
        pid,
        ready: false,
        detail: String::new(),
    });
    refresh_queue(w, layout, queue, preparing);
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let last_line = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    if let Some(err) = c.stderr.take() {
        let tail = last_line.clone();
        std::thread::spawn(move || {
            use std::io::BufRead;
            for line in std::io::BufReader::new(err).lines() {
                let Ok(line) = line else { break };
                if line.starts_with("downloaded ") {
                    let _ = tx.send(line);
                } else if !line.trim().is_empty() {
                    if let Ok(mut t) = tail.lock() {
                        *t = line.trim().to_string();
                    }
                }
            }
        });
    }
    let (dtx, drx) = std::sync::mpsc::channel::<bool>();
    std::thread::spawn(move || {
        let ok = c.wait().map(|s| s.success()).unwrap_or(false);
        let _ = dtx.send(ok);
    });
    let weak = w.as_weak();
    let queue2 = queue.clone();
    let prep2 = preparing.clone();
    let layout2 = layout.clone();
    let eta = Rc::new(std::cell::RefCell::new(Eta::new()));
    let timer = Rc::new(slint::Timer::default());
    let t2 = timer.clone();
    let id2 = id.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(400),
        move || {
            let Some(w) = weak.upgrade() else { return };
            // Cancelled, or replaced: nothing to do for a fetch this window no longer holds.
            if prep2.borrow().as_ref().map(|p| p.id.clone()) != Some(id2.clone()) {
                t2.stop();
                return;
            }
            let mut changed = false;
            while let Ok(line) = rx.try_recv() {
                if let Some(p) = prep2.borrow_mut().as_mut() {
                    p.detail = progress_detail(&line);
                }
                // The estimate goes in the page's header line, not in the row: a sentence there
                // cannot take width from a row's name, counts or buttons.
                let said = eta.borrow_mut().feed(&line, std::time::Instant::now());
                if let Some(text) = said {
                    w.set_dl_eta(text.as_str().into());
                }
                changed = true;
            }
            if changed {
                refresh_queue(&w, &layout2, &queue2, &prep2);
            }
            match drx.try_recv() {
                Ok(true) => {
                    t2.stop();
                    // The files are here: nothing is left to estimate.
                    w.set_dl_eta(SharedString::new());
                    if let Some(p) = prep2.borrow_mut().as_mut() {
                        p.ready = true;
                        p.detail.clear();
                    }
                    refresh_queue(&w, &layout2, &queue2, &prep2);
                    // The slot may be free already: the files are fetched, so nothing waits.
                    if w.get_running_id().is_empty() {
                        let done = prep2.borrow_mut().take();
                        if let Some(p) = done {
                            queue2.borrow_mut().retain(|x| x != &p.id);
                            refresh_queue(&w, &layout2, &queue2, &prep2);
                            w.invoke_play(p.id.into());
                        }
                    }
                }
                Ok(false) => {
                    t2.stop();
                    let why = failure_reason(&last_line);
                    let gone = prep2.borrow_mut().take();
                    if let Some(p) = gone {
                        queue2.borrow_mut().retain(|x| x != &p.id);
                    }
                    refresh_queue(&w, &layout2, &queue2, &prep2);
                    toast(
                        &w,
                        &format!(
                            "could not fetch the files for {id2}{}",
                            if why.is_empty() {
                                String::new()
                            } else {
                                format!(": {why}")
                            }
                        ),
                    );
                }
                Err(_) => {}
            }
        },
    );
    std::mem::forget(timer);
}

/// Fill the panel's queued rows from the queue. A row is named by the instance it will start, not
/// by its id, and says where it stands in the line so the panel answers "how many are waiting"
/// without a count in the title.
fn refresh_queue(
    w: &AppWindow,
    layout: &Layout,
    queue: &std::cell::RefCell<Vec<String>>,
    preparing: &std::cell::RefCell<Option<Preparing>>,
) {
    let prep = preparing.borrow().clone();
    let rows: Vec<TaskRow> = queue
        .borrow()
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let name = Instance::load(&layout.instances().join(id))
                .map(|x| x.config.name.clone())
                .unwrap_or_else(|_| id.clone());
            let mine = prep.as_ref().filter(|p| &p.id == id);
            let (state, detail) = queue_row_words(i, mine);
            TaskRow {
                id: id.clone().into(),
                name: name.into(),
                state: state.into(),
                detail: detail.into(),
            }
        })
        .collect();
    w.set_queue_rows(ModelRc::from(Rc::new(VecModel::from(rows))));
}

/// What an activity row calls the task: the instance's own name, the way a queued row names it,
/// not "launch <id>". At 760 the word "launch" cost seven characters of a name that was already
/// down to six, and the row's state already says what the task is doing.
fn row_name(layout: &Layout, id: &str) -> String {
    Instance::load(&layout.instances().join(id))
        .map(|x| x.config.name.clone())
        .unwrap_or_else(|_| id.to_string())
}

/// Report a failure the way the window should: a sentence a person can read, and the line in the
/// data folder's `errors.log` that a bug report needs. Every place a raw error used to reach the
/// page comes through here, so the sentence on screen and the record on disk cannot drift apart.
/// What a failure says to a person: a core error's own sentence, or the standard library's words
/// with the machine's `(os error N)` tail taken off.
trait FaultSentence {
    fn sentence(&self) -> String;
}

impl FaultSentence for kokomc_core::CoreError {
    fn sentence(&self) -> String {
        self.message()
    }
}

impl FaultSentence for std::io::Error {
    fn sentence(&self) -> String {
        kokomc_core::fault::plain(self)
    }
}

impl FaultSentence for String {
    fn sentence(&self) -> String {
        kokomc_core::fault::plain(self)
    }
}

impl FaultSentence for &str {
    fn sentence(&self) -> String {
        kokomc_core::fault::plain(self)
    }
}

/// A line on the instance page that stays until another instance is opened. The button row acts on
/// things a person then wants to check - what the copy is called, what got pinned, where the backup
/// went - and a toast has gone before they look.
fn say_instance(w: &AppWindow, text: &str) {
    w.set_d_status(text.into());
}

fn toast_fault<E: std::fmt::Display + FaultSentence>(w: &AppWindow, operation: &str, e: &E) {
    toast(w, &fault_line(operation, e));
}

/// The sentence for a failure, and the line it writes in `errors.log`. Used by the status lines
/// and the toasts alike, so every failure a person can see leaves a record behind.
fn fault_line<E: std::fmt::Display + FaultSentence>(operation: &str, e: &E) -> String {
    kokomc_core::fault::note_text(
        &kokomc_core::platform::data_dir(),
        operation,
        &e.to_string(),
    );
    format!("{operation}: {}", e.sentence())
}

fn toast(w: &AppWindow, text: &str) {
    w.set_toast_text(text.into());
    w.set_toast_shown(true);
    let weak = w.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(2600), move || {
        if let Some(w) = weak.upgrade() {
            w.set_toast_shown(false);
        }
    });
}

/// Whether the file a progress line names is worth showing: a name a person can read, not the
/// hash a Minecraft install stores most of its files under, and short enough to sit on one row.
fn names_a_file(file: &str) -> bool {
    let last = file.rsplit('/').next().unwrap_or(file);
    if last.is_empty() || last.len() > 30 {
        return false;
    }
    let hex = last.len() >= 16 && last.chars().all(|c| c.is_ascii_hexdigit());
    !hex
}

/// The row's note for a launch that did not finish. The reason the launch gave goes on the row,
/// cut to something a row can hold: the dialog that carried it is gone once it is dismissed, and
/// the row is what stays on the page afterwards.
/// Keep the end of a string, not the start. A reason or a file name is identified by its tail -
/// "is not a working Java", "commons-lang3-3.14.0.jar" - while the front of it is boilerplate. A
/// count or a state is the other way round, so those are left alone and elide from the right.
fn keep_tail(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_string();
    }
    let mut out = String::from("\u{2026}");
    out.extend(text.chars().skip(count - (max - 1)));
    out
}

fn failure_note(note: &str, took: &str) -> String {
    // The last line, not the first: a launch prints its notes as it goes and the reason it gave up
    // is the line it ends on. Taking the first one put "offline profile Player: online-mode servers
    // and Realms need..." on the row for a launch that actually failed because its java was missing.
    let line = note
        .lines()
        .map(str::trim)
        .rev()
        .find(|l| !l.is_empty())
        .unwrap_or("");
    if line.is_empty() {
        return format!("did not start after {took}");
    }
    // The reason now gets a line of its own under a crashed row, wrapped, so what it holds is no
    // longer the 180px column: 26 characters was measured for that column and left the row saying
    // "\u{2026}01; check it or clear it)", a sentence with its subject cut off. 120 is what two wrapped
    // lines hold at 760 wide, which is the narrow window this page is designed against. The whole
    // string is still measured, and when it will not fit the time is dropped instead of the end of
    // the reason: the row says what went wrong, and the time is in the dialog and the log.
    let whole = format!("{line} \u{00b7} {took}");
    if whole.chars().count() <= 120 {
        whole
    } else {
        keep_ends(line, 120)
    }
}

/// Keep both ends of a long reason. The head names the problem ("no account yet. Add one on the
/// accounts page") and the tail is what to do about it ("check it or clear it"), so cutting only the
/// front left a row that began mid-clause with the subject gone. A file name is the other way round
/// and still uses keep_tail.
fn keep_ends(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_string();
    }
    let head = (max - 1) / 2;
    let tail = max - 1 - head;
    let mut out: String = text.chars().take(head).collect();
    out.push('\u{2026}');
    out.extend(text.chars().skip(count - tail));
    out
}

/// What to put beside the counts for the file a progress line names. A name a person can read is
/// shown as it is; a file stored under its hash is named by kind instead. Every file in flight
/// during a vanilla install is an asset object under its hash, so the row showed the counts and
/// nothing else for the whole download; "assets" at least says what it is fetching.
fn file_label(file: &str) -> Option<String> {
    if file.is_empty() {
        return None;
    }
    if names_a_file(file) {
        // The row shows the end of the path, because the file's own name is what identifies it.
        return Some(keep_tail(file, 34));
    }
    let last = file.rsplit('/').next().unwrap_or(file);
    let hash_named = last.len() >= 16 && last.chars().all(|c| c.is_ascii_hexdigit());
    if hash_named {
        // An asset object is stored at objects/<2 hex>/<38 hex>, and nothing else in an install
        // sits under a bare hash.
        return Some("assets".to_string());
    }
    None
}

/// Real per-item icons: the jar's own embedded icon or the downloaded
/// project icon, cached under <root>/cache/icons. An item with no icon gets
/// an empty image; the UI then shows the plain fallback glyph.
/// Decode an icon file. Slint's own loader has no webp, and Modrinth icons
/// are often webp, so all icon decode goes through the image crate (png,
/// jpeg and webp are all already in the dependency tree via slint/resvg).
fn cached_image(path: &std::path::Path) -> slint::Image {
    let Ok(bytes) = std::fs::read(path) else {
        return slint::Image::default();
    };
    image_from_bytes(&bytes)
}

fn image_from_bytes(bytes: &[u8]) -> slint::Image {
    let Ok(img) = image::load_from_memory(bytes) else {
        return slint::Image::default();
    };
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return slint::Image::default();
    }
    slint::Image::from_rgba8(
        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(rgba.as_raw(), w, h),
    )
}

fn mod_icon(cache: &std::path::Path, jar: &std::path::Path) -> slint::Image {
    let Some(bytes) = kokomc_core::mods::read_icon(jar) else {
        return slint::Image::default();
    };
    let stem = jar
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("mod")
        .replace('/', "_");
    let out = cache.join(format!("{stem}.png"));
    if !out.is_file() {
        let _ = std::fs::create_dir_all(cache);
        if std::fs::write(&out, &bytes).is_err() {
            return slint::Image::default();
        }
    }
    image_from_bytes(&bytes)
}

/// Download each hit's project icon into the cache. Small files, one at a
/// time; any failure just leaves that row on the plain fallback.
fn cache_project_icons(
    root: &std::path::Path,
    hits: &[serde_json::Value],
) -> Vec<Option<std::path::PathBuf>> {
    // Offline mode means nothing is fetched, icons included: the rows keep the plain fallback.
    let settings = Settings::load(&root.join("settings.toml")).unwrap_or_default();
    if !settings.allows_network(NetPurpose::ModApis) {
        return hits.iter().map(|_| None).collect();
    }
    let cache = root.join("cache").join("icons");
    let _ = std::fs::create_dir_all(&cache);
    let paths: Vec<Option<std::path::PathBuf>> = hits
        .iter()
        .map(|h| {
            let url = h["icon_url"].as_str()?;
            let pid = h["project_id"].as_str().unwrap_or("x");
            let ext = url
                .rsplit(['.', '/'])
                .next()
                .filter(|e| matches!(*e, "png" | "jpg" | "jpeg" | "webp" | "gif"))
                .unwrap_or("png");
            Some(cache.join(format!("mr-{pid}.{ext}")))
        })
        .collect();
    let missing: Vec<kokomc_core::download::Job> = hits
        .iter()
        .zip(&paths)
        .filter_map(|(h, p)| {
            let (Some(url), Some(dest)) = (h["icon_url"].as_str(), p) else {
                return None;
            };
            if dest.is_file() {
                None
            } else {
                Some(kokomc_core::download::Job::new(
                    url,
                    dest,
                    NetPurpose::ModApis,
                ))
            }
        })
        .collect();
    if !missing.is_empty() {
        if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            if let Ok(dl) =
                kokomc_core::download::Downloader::new(4, "kokomc/0.1", settings.net_rules())
            {
                for job in missing {
                    let _ = rt.block_on(dl.run(vec![job], None));
                }
            }
        }
    }
    paths
}

/// The loader tabs on the instance page, in the order they are drawn.
fn loader_index(k: LoaderKind) -> i32 {
    match k {
        LoaderKind::Vanilla => 0,
        LoaderKind::Fabric => 1,
        LoaderKind::Quilt => 2,
        LoaderKind::Forge => 3,
        LoaderKind::Neoforge => 4,
        LoaderKind::LegacyFabric => 5,
        LoaderKind::Babric => 6,
        LoaderKind::LiteLoader => 7,
    }
}

fn loader_kind(index: i32) -> LoaderKind {
    match index {
        1 => LoaderKind::Fabric,
        2 => LoaderKind::Quilt,
        3 => LoaderKind::Forge,
        4 => LoaderKind::Neoforge,
        5 => LoaderKind::LegacyFabric,
        6 => LoaderKind::Babric,
        7 => LoaderKind::LiteLoader,
        _ => LoaderKind::Vanilla,
    }
}

fn detail(w: &AppWindow, layout: &Layout, id: &str) {
    detail_with(w, layout, id, String::new());
}

/// The same page with the mods filter kept. Every other way into the page clears it, because a
/// box still holding a query over a list that changed under it reads as a missing mod.
fn detail_with(w: &AppWindow, layout: &Layout, id: &str, mods_filter: String) {
    w.set_d_mod_filter(mods_filter.as_str().into());
    let Ok(i) = Instance::load(&layout.instances().join(id)) else {
        return toast(w, "could not open instance");
    };
    w.set_d_del_confirm(false);
    w.set_d_status("".into());
    w.set_list_note("".into());
    w.set_d_id(id.into());
    w.set_d_name(i.config.name.clone().into());
    w.set_d_edit_name(i.config.name.clone().into());
    w.set_d_edit_java(i.config.java_path.clone().into());
    w.set_d_edit_notes(i.config.notes.clone().into());
    w.set_d_edit_mc(i.config.mc_version.clone().into());
    w.set_d_edit_loader(loader_index(i.config.loader.kind));
    w.set_d_mc_confirm(false);
    // The delete slot is drawn from the moment this page opens, so the plain sentence is set here
    // and not only when the question is armed.
    refresh_del_note(w, layout, &i);
    w.set_d_edit_mem(
        i.config
            .max_mem_mb
            .map(|m| m.to_string())
            .unwrap_or_default()
            .into(),
    );
    let bedrock = i.is_bedrock();
    w.set_d_bedrock(bedrock);
    w.set_d_info(
        if bedrock {
            format!("Bedrock Edition  {}", played(i.config.play_time_secs))
        } else {
            format!(
                "{}  {}  {}",
                i.config.mc_version,
                i.config.loader.kind.label(),
                played(i.config.play_time_secs)
            )
        }
        .into(),
    );
    let mod_list = if bedrock {
        Vec::new()
    } else {
        kokomc_core::mods::list(&i.mods_dir())
    };
    let b_worlds = if bedrock {
        kokomc_core::bedrock_worlds::list(&i)
    } else {
        Vec::new()
    };
    let n_worlds = if bedrock {
        b_worlds.len()
    } else {
        kokomc_core::worlds::list_worlds(&i).len()
    };
    let kv = |k: &str, v: String| Row {
        a: k.into(),
        b: v.into(),
        c: SharedString::new(),
        icon: slint::Image::default(),
        file: "".into(),
    };
    let mem = match (i.config.min_mem_mb, i.config.max_mem_mb) {
        (Some(a), Some(b)) => format!("{a} to {b} MB"),
        (None, Some(b)) => format!("up to {b} MB"),
        _ => "automatic".to_string(),
    };
    let overview = if bedrock {
        let packs = kokomc_core::bedrock_packs::scan(&i).len();
        let builds = kokomc_core::bedrock::list_games(layout.root());
        vec![
            kv("edition", "Bedrock".to_string()),
            kv(
                "game files",
                game_files_label(&builds, &i.config.bedrock_game),
            ),
            kv("packs", packs.to_string()),
            kv("worlds", n_worlds.to_string()),
            kv("played", played_value(i.config.play_time_secs)),
        ]
    } else {
        vec![
            kv("minecraft", i.config.mc_version.clone()),
            kv(
                "loader",
                if i.config.loader.version.is_empty() {
                    i.config.loader.kind.label().to_string()
                } else {
                    format!(
                        "{} {}",
                        i.config.loader.kind.label(),
                        i.config.loader.version
                    )
                },
            ),
            kv("memory", mem),
            kv(
                "java",
                if i.config.java_path.is_empty() {
                    "automatic".to_string()
                } else {
                    i.config.java_path.clone()
                },
            ),
            kv("mods", mod_list.len().to_string()),
            kv(
                "pack",
                pack_row(kokomc_core::modpack::load_state(&i), &i.config.pack_source),
            ),
            kv("worlds", n_worlds.to_string()),
            kv("played", played_value(i.config.play_time_secs)),
        ]
    };
    w.set_d_overview(ModelRc::from(Rc::new(VecModel::from(overview))));
    draw_mods(w, layout, &i);
    let worlds: Vec<Row> = if bedrock {
        b_world_rows(&b_worlds)
    } else {
        kokomc_core::worlds::list_worlds(&i)
            .into_iter()
            .map(java_world_row)
            .collect()
    };
    w.set_d_worlds(ModelRc::from(Rc::new(VecModel::from(worlds))));
    // Screenshot gallery: the newest 12, loaded on open. Images stay out of RAM until then.
    let packs: Vec<ModRow> = if bedrock {
        let world = pack_world(&b_worlds);
        w.set_d_pack_world(world.clone().into());
        kokomc_core::bedrock_packs::scan(&i)
            .into_iter()
            .map(|p| {
                let ver = p
                    .version
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(".");
                let state = if world.is_empty() || p.kind == "skin" {
                    String::new()
                } else {
                    match kokomc_core::bedrock_packs::world_packs(&i, &world, &p.kind) {
                        Ok(list) if list.iter().any(|(u, _)| *u == p.uuid) => "on".to_string(),
                        Ok(_) => "off".to_string(),
                        Err(_) => String::new(),
                    }
                };
                ModRow {
                    a: p.name.into(),
                    b: format!("{ver} {}", p.kind).into(),
                    c: state.into(),
                    file: p.uuid.into(),
                    icon: slint::Image::default(),
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    w.set_d_packs(ModelRc::from(Rc::new(VecModel::from(packs))));
    if bedrock {
        let opts: Vec<Row> = i
            .config
            .bedrock_game_options
            .iter()
            .map(|(k, v)| Row {
                a: k.clone().into(),
                b: v.clone().into(),
                c: SharedString::new(),
                icon: slint::Image::default(),
                file: "".into(),
            })
            .collect();
        w.set_d_bd_options(ModelRc::from(Rc::new(VecModel::from(opts))));
        w.set_d_bd_pads(ModelRc::from(Rc::new(VecModel::from(pad_rows()))));
        w.set_d_bd_build(i.config.bedrock_game.clone().into());
        let builds: Vec<Row> = kokomc_core::bedrock::list_games(layout.root())
            .into_iter()
            .map(|g| Row {
                a: g.id.clone().into(),
                b: g.label.clone().into(),
                c: SharedString::new(),
                icon: slint::Image::default(),
                file: "".into(),
            })
            .collect();
        w.set_d_bd_nogame(builds.is_empty());
        w.set_d_bd_builds(ModelRc::from(Rc::new(VecModel::from(builds))));
    }
    draw_shots(w, &i);
    draw_log(w, layout, &i);
}

/// Controllers as rows for the pads tab: name, a plain status, and device nodes plus
/// any fix hints on the second line.
fn pad_rows() -> Vec<Row> {
    kokomc_core::bedrock_pads::detect()
        .into_iter()
        .map(|p| {
            let dev = match (&p.js, &p.event) {
                (Some(j), Some(e)) => format!("{j}, {e}"),
                (Some(j), None) => j.clone(),
                (None, Some(e)) => e.clone(),
                (None, None) => String::new(),
            };
            let status = if p.js.is_none() {
                "the game cannot see this pad"
            } else if p.readable {
                "works in game"
            } else {
                "not readable by you"
            };
            let mut c = dev;
            if !p.notes.is_empty() {
                if !c.is_empty() {
                    c.push_str("  ");
                }
                c.push_str(&p.notes.join(" "));
            }
            Row {
                a: p.name.into(),
                b: status.into(),
                c: c.into(),
                icon: slint::Image::default(),
                file: "".into(),
            }
        })
        .collect()
}

/// Make an instance. Empty `mc` means the newest release; a loader other than vanilla gets
/// its newest stable version. Runs on a worker thread because it may need the network.
/// A panic inside instance creation used to kill the whole app. Turn it into
/// an error toast; the panic hook has already written logs/panics.log.
/// A server name becomes a folder under <data>/servers and is joined into paths, so it has to be a
/// plain folder name: not empty, no separators, no spaces, not hidden. None means the page says
/// "server name must be a plain folder name" and does nothing. It lived in a closure, untested.
fn server_folder_name(name: &str) -> Option<String> {
    let n = name.trim();
    if n.is_empty() || n.contains(['/', '\\', ' ']) || n.starts_with('.') {
        return None;
    }
    Some(n.to_string())
}

/// The loader word for the sheet's loader index, the same mapping the sheet itself uses.
fn loader_word(n: i32) -> String {
    match n {
        1 => "fabric",
        2 => "quilt",
        3 => "forge",
        4 => "neoforge",
        5 => "liteloader",
        6 => "bedrock",
        _ => "vanilla",
    }
    .to_string()
}

/// Create the instance the sheet describes.
///
/// `bypass` is the "use it anyway" path: it skips the version check the person has already been shown.
/// A version the cached list does not carry is not created here: the sheet says so, holds create, and
/// offers the two ways out, so nobody ends up with a folder that can never run. With no cached list
/// nothing is refused, because a first run with no network still has to be able to make an instance.
fn sheet_create(
    w: &AppWindow,
    layout: &Layout,
    name: String,
    mc: String,
    loader: String,
    bypass: bool,
) {
    let mc_typed = mc.trim().to_string();
    if !bypass && loader != "bedrock" && !mc_typed.is_empty() {
        if let Some(false) = cached_has_version(&layout.cache(), &mc_typed) {
            w.set_new_mc_note(
                version_unknown_note(&mc_typed, cached_list_date(&layout.cache())).into(),
            );
            w.set_new_mc_hold(true);
            w.set_new_anyway_label(format!("use {mc_typed} anyway").into());
            return;
        }
    }
    w.set_new_mc_note("".into());
    w.set_new_mc_hold(false);
    let layout = (*layout).clone();
    let before: std::collections::BTreeSet<String> = instance_ids(&layout).into_iter().collect();
    let close = move |w: &AppWindow| {
        w.set_new_open(false);
        w.set_new_name("".into());
        w.set_new_mc("".into());
        w.set_new_loader(0);
        w.set_new_mc_note("".into());
        w.set_new_mc_hold(false);
    };
    if loader == "bedrock" || (loader == "vanilla" && !mc.trim().is_empty()) {
        match create_guarded(&layout, &name, &mc, &loader) {
            Ok(label) => {
                toast(w, &format!("created {label}"));
                open_new_instance(w, layout.root(), &before);
                close(w);
            }
            Err(e) => toast_fault(w, "could not create", &e),
        }
        return;
    }
    toast(w, "creating instance");
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let res = create_guarded(&layout, &name, &mc, &loader);
        let _ = weak.upgrade_in_event_loop(move |w| match res {
            Ok(label) => {
                toast(&w, &format!("created {label}"));
                open_new_instance(&w, layout.root(), &before);
                close(&w);
            }
            Err(e) => toast_fault(&w, "could not create", &e),
        });
    });
}

fn create_guarded(layout: &Layout, name: &str, mc: &str, loader: &str) -> Result<String, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        create_instance(layout, name, mc, loader)
    })) {
        Ok(r) => r,
        Err(_) => Err(
            "kokomc hit an internal bug creating that instance; details are in logs/panics.log in the data folder"
                .to_string(),
        ),
    }
}

/// The loader named by the new-instance sheet. An unknown word means vanilla.
fn loader_kind_for(loader: &str) -> kokomc_core::instance::LoaderKind {
    use kokomc_core::instance::LoaderKind;
    match loader {
        "fabric" => LoaderKind::Fabric,
        "quilt" => LoaderKind::Quilt,
        "forge" => LoaderKind::Forge,
        "neoforge" => LoaderKind::Neoforge,
        "liteloader" => LoaderKind::LiteLoader,
        _ => LoaderKind::Vanilla,
    }
}

/// A Bedrock Edition instance. It needs no network here: the game build is imported on the
/// bedrock page and mcpelauncher is fetched at first launch.
fn create_bedrock(layout: &Layout, name: &str) -> Result<String, String> {
    use kokomc_core::instance::Edition;
    let mut cfg = InstanceConfig::new(name, "", Loader::default());
    cfg.edition = Edition::Bedrock;
    cfg.bedrock_isolated = true;
    Instance::create(&layout.instances(), cfg).map_err(|e| e.message())?;
    Ok(format!("{name} (Bedrock Edition)"))
}

fn create_instance(layout: &Layout, name: &str, mc: &str, loader: &str) -> Result<String, String> {
    use kokomc_core::instance::LoaderKind;
    let settings = Settings::load(&layout.settings_file()).unwrap_or_default();
    if loader == "bedrock" {
        return create_bedrock(layout, name);
    }
    let kind = loader_kind_for(loader);
    // Only network work needs a runtime. Building one unconditionally and
    // dropping it here panics: the GUI thread lives inside the app's
    // #[tokio::main] context, and tokio forbids dropping a runtime inside
    // another runtime's context.
    let needs_net = mc.trim().is_empty() || kind != LoaderKind::Vanilla;
    if needs_net && !settings.allows_network(NetPurpose::VersionManifest) {
        return Err("offline mode is on, so the game files were not downloaded".into());
    }
    let inst = if needs_net {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        let dl = kokomc_core::download::Downloader::new(
            settings.download_concurrency,
            concat!(
                "kokomc/",
                env!("KOKOMC_VERSION"),
                " (https://github.com/74mdi/kokomc)"
            ),
            settings.net_rules(),
        )
        .map_err(|e| e.to_string())?;
        Some((rt, kokomc_core::install::Installer::new(layout.clone(), dl)))
    } else {
        None
    };
    let mc = if mc.trim().is_empty() {
        let Some((rt, inst)) = &inst else {
            return Err("internal: missing installer".into());
        };
        let m = rt.block_on(inst.manifest()).map_err(|e| e.message())?;
        m.latest.release
    } else {
        mc.trim().to_string()
    };
    let version = if kind == LoaderKind::Vanilla {
        String::new()
    } else {
        let Some((rt, inst)) = &inst else {
            return Err("internal: missing installer".into());
        };
        rt.block_on(inst.loader_versions(kind, &mc))
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|(_, stable)| *stable)
            .map(|(v, _)| v)
            .ok_or_else(|| format!("no stable {} for Minecraft {mc}", kind.label()))?
    };
    let mut cfg = InstanceConfig::new(name, &mc, Loader { kind, version });
    cfg.min_mem_mb = Some(settings.default_min_mem_mb);
    cfg.max_mem_mb = Some(settings.default_max_mem_mb);
    cfg.jvm_args = kokomc_core::launcher::preset_args(&settings.jvm_preset);
    Instance::create(&layout.instances(), cfg).map_err(|e| e.message())?;
    Ok(format!("{name} ({mc} {})", kind.label()))
}

fn java_rows(layout: &Layout) -> Vec<Row> {
    kokomc_core::java_manager::list_managed(layout)
        .into_iter()
        .map(|m| Row {
            a: m.id.into(),
            b: if m.used_by.is_empty() {
                "unused".to_string()
            } else {
                m.used_by.join(", ")
            }
            .into(),
            c: size_text(m.size_bytes).into(),
            icon: slint::Image::default(),
            file: "".into(),
        })
        .collect()
}

fn palette_entries(layout: &Layout, q: &str) -> Vec<String> {
    // The pages are listed in the order the left rail lists them, server included: the palette
    // used to skip server entirely and put settings and about before bedrock.
    let pages: Vec<String> = [
        "go to instances",
        "go to accounts",
        "go to java",
        "go to bedrock",
        "go to activity",
        "go to server",
        "go to settings",
        "go to about",
        "new instance",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    // What can be done to an instance, which the palette could not do at all before. Delete keeps
    // the instance page's rule: the first press only arms it, and the palette asks in its own list
    // before the second one goes through.
    let mut acts: Vec<String> = Vec::new();
    for i in Instance::list(&layout.instances()).into_iter().flatten() {
        for verb in ["play", "open", "duplicate", "back up", "delete"] {
            acts.push(format!("{verb} {}", i.config.name));
        }
    }
    let q = q.to_lowercase().trim().to_string();
    if q.is_empty() {
        // Nothing typed: the way around the app, in the rail's order.
        return pages;
    }
    // Typed: what starts with it first, then what merely contains it, so "play fr" reaches
    // "play fresh" before a page that happens to contain those letters.
    let mut starts: Vec<String> = Vec::new();
    let mut has: Vec<String> = Vec::new();
    for s in pages.into_iter().chain(acts) {
        let low = s.to_lowercase();
        if low.starts_with(&q) {
            starts.push(s);
        } else if low.contains(&q) {
            has.push(s);
        }
    }
    starts.extend(has);
    starts.into_iter().take(8).collect()
}

/// The name of the tab at `i`, mirroring the Tab order in ui/main.slint (overview, mods, worlds,
/// logs, shots, packs, options, pads). A tour step asserts the name rather than the number, so a
/// reordered tab shows up as a wrong name in a failing step instead of a silently different screen.
// One page of the content browser. The sheet walks the next page from the count it shows.
const BROWSE_PAGE: u32 = 10;

/// Shut every sheet and the details pane: a page jump lands on the page itself, not under a sheet
/// that was open when the palette ran.
fn close_sheets(w: &AppWindow) {
    w.set_new_open(false);
    w.set_pal_open(false);
    w.set_browse_open(false);
    w.set_update_open(false);
    w.set_crash_open(false);
    w.set_pick_open(false);
    w.set_detail_title("".into());
}

/// Which page of results to ask for: where it starts and how long it is.
#[derive(Clone, Copy)]
struct Paging {
    offset: u32,
    limit: u32,
}

/// Whether a page of hits came back full, which is the only sign there may be another one.
fn page_is_full(got: usize) -> bool {
    got as u32 >= BROWSE_PAGE
}

fn tab_name(i: i32) -> &'static str {
    match i {
        0 => "overview",
        1 => "mods",
        2 => "worlds",
        3 => "logs",
        4 => "shots",
        5 => "packs",
        6 => "options",
        7 => "pads",
        _ => "unknown",
    }
}

/// One line saying where the window is: the page index and whichever sheet is open. The
/// screenshot tour reads it after each step instead of trusting that a click landed, so a
/// screen is only named for a page it is actually showing. Silent unless KOKOMC_SHOT_STATE=1,
/// so a normal launch writes nothing to stderr.
fn shot_state(w: &AppWindow) -> String {
    let sheet = if w.get_pal_open() {
        "palette"
    } else if w.get_new_open() {
        "new"
    } else if w.get_browse_open() {
        "browse"
    } else if w.get_update_open() {
        "update"
    } else if w.get_crash_open() {
        "crash"
    } else if !w.get_detail_title().is_empty() {
        "detail"
    } else {
        "none"
    };
    // The detail page is the only screen whose meaning lives in a name rather than an index, so
    // the line carries the instance it is actually showing: a tour step that means "the Survival
    // overview" can then assert the name instead of trusting that the card it clicked was Survival.
    // d-name is the instance the detail page (4) is showing; detail-title is the heading of the
    // mod/pack sheet, which is a different thing and is already covered by sheet=.
    let inst = if w.get_page() == 4 {
        let n = w.get_d_name();
        let tab = tab_name(w.get_tab());
        if n.is_empty() {
            format!(" tab={tab}")
        } else {
            format!(" instance={n} tab={tab}")
        }
    } else {
        String::new()
    };
    format!("STATE page={} sheet={}{}", w.get_page(), sheet, inst)
}

pub fn run(layout: Layout) -> Result<(), String> {
    let t0 = std::time::Instant::now();
    // Linux: the app id (Wayland app_id / X11 class) must match kokomc.desktop so the
    // taskbar and dock show the K icon. Flatpak runs under its own id.
    let _ = slint::set_xdg_app_id(std::env::var("FLATPAK_ID").unwrap_or_else(|_| "kokomc".into()));
    let settings_path = layout.settings_file();
    let w = build(layout)?;
    if std::env::var_os("KOKOMC_TIMING").is_some() {
        eprintln!("timing: build {} ms", t0.elapsed().as_millis());
    }
    w.show().map_err(|e| e.to_string())?;
    // Slint has no property-change hook, so one timer polls shot_state and prints only when the
    // line changes: one function, one place, and nothing on stderr unless the flag asks for it.
    if std::env::var("KOKOMC_SHOT_STATE").as_deref() == Ok("1") {
        let weak = w.as_weak();
        let mut last = String::new();
        let t = slint::Timer::default();
        t.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(120),
            move || {
                if let Some(w) = weak.upgrade() {
                    let line = shot_state(&w);
                    if line != last {
                        eprintln!("{line}");
                        last = line.clone();
                    }
                }
            },
        );
        // The timer must outlive this scope; one leaked timer in a process started with a
        // debug flag is the simplest correct thing.
        std::mem::forget(t);
    }
    // After show, because the window takes its preferred size when it is first mapped. The
    // maximized flag goes through a short timer: a window manager ignores it until the window
    // it is asking about has been mapped.
    {
        let s = Settings::load(&settings_path).unwrap_or_default();
        let was_max = s.window_max;
        let want = if s.window_w >= 640 && s.window_h >= 480 {
            (s.window_w as f32, s.window_h as f32)
        } else {
            (FIRST_W, FIRST_H)
        };
        // A window that opens wider than the display puts a control off the screen with no way to
        // reach it: on an 820 px display the first screen lost its right edge and the new instance
        // button with it. The first size is the smaller of what the app prefers and what the screen
        // has. Slint's Window does not report the display; the winit backend it already runs on
        // does, through the same accessor the window drag uses.
        let (w_px, h_px) = first_size(want, screen_size(&w));
        w.window().set_size(slint::LogicalSize::new(w_px, h_px));
        // The window is not on a monitor at the instant it is shown, so the size above is the
        // app's own. A moment later the backend can name the display, and a window that would not
        // fit is cut down then. Same short timer the maximize flag needs, and for the same reason.
        let weak = w.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(250), move || {
            let Some(w) = weak.upgrade() else { return };
            let Some(avail) = screen_size(&w) else { return };
            let (cw, ch) = first_size(want, Some(avail));
            if cw < want.0 || ch < want.1 {
                w.window().set_size(slint::LogicalSize::new(cw, ch));
            }
        });
        if was_max {
            let weak = w.as_weak();
            slint::Timer::single_shot(std::time::Duration::from_millis(120), move || {
                if let Some(w) = weak.upgrade() {
                    w.window().set_maximized(true);
                }
            });
        }
    }
    if std::env::var_os("KOKOMC_TIMING").is_some() {
        eprintln!("timing: shown {} ms", t0.elapsed().as_millis());
    }
    // The display is only readable from inside the window's own work. A timer fires in the event
    // loop but is handed no monitor, and the same call from the setup path is handed none either;
    // the layout pass is, the way the title-bar drag is. So the first layout change is where the
    // window is cut down to the display it actually opened on, and the timer stays as a fallback
    // for a backend that never runs it.
    {
        let weak = w.as_weak();
        let done = std::rc::Rc::new(std::cell::Cell::new(false));
        w.on_areaheight(move |_h| {
            if done.replace(true) {
                return;
            }
            let Some(w) = weak.upgrade() else { return };
            let cur = w.window().size();
            let want = (cur.width as f32, cur.height as f32);
            let Some(avail) = screen_size(&w) else { return };
            let (cw, ch) = first_size(want, Some(avail));
            if cw < want.0 || ch < want.1 {
                w.window().set_size(slint::LogicalSize::new(cw, ch));
            }
        });
    }
    w.run().map_err(|e| e.to_string())
}

/// Build the window and wire every callback. Split from `run` so tests can drive it headless.
pub fn build(layout: Layout) -> Result<AppWindow, String> {
    let layout = Rc::new(layout);
    let mut settings = Settings::load(&layout.settings_file()).unwrap_or_default();
    let t_new = std::time::Instant::now();
    let w = AppWindow::new().map_err(|e| e.to_string())?;
    if std::env::var_os("KOKOMC_TIMING").is_some() {
        eprintln!("timing: AppWindow::new {} ms", t_new.elapsed().as_millis());
    }
    w.set_version(env!("KOKOMC_VERSION").into());
    w.set_data_dir(layout.root.display().to_string().into());
    w.set_check_updates(settings.check_launcher_updates);
    w.set_auto_update(settings.auto_update_koko);
    w.set_update_beta(settings.update_channel != "stable");
    w.set_reduce_motion(settings.reduce_motion);
    // With reduce-motion on, the launch overlay is skipped rather than shortened: nothing
    // animates over the UI, and the welcome screen is there from the first frame.
    w.set_no_splash(settings.reduce_motion);
    w.set_offline_mode(settings.offline_mode);
    w.set_jvm_preset(match settings.jvm_preset.as_str() {
        "performance" => 1,
        "modded" => 2,
        _ => 0,
    });
    w.set_launch_behavior(match settings.on_game_launch.as_str() {
        "minimize" => 1,
        "close" => 2,
        _ => 0,
    });
    // What happened the last time a game was launched, kept across restarts so the activity page
    // can say how it ended and offer to try again.
    {
        let last = kokomc_core::lastlaunch::LastLaunch::load(layout.root());
        if !last.instance.is_empty() {
            // "running" here means kokomc closed while the game was still up, so the honest
            // wording is that we do not know how it went.
            let when = last.when(kokomc_core::instance::now());
            let note = match last.outcome.as_str() {
                "running" => format!("was running when kokomc closed, {when}"),
                "finished" => format!("finished cleanly {when}"),
                "stopped" => format!("stopped {when}"),
                "crashed" => format!("crashed {when}"),
                other => format!("{other} {when}"),
            };
            // The header names the launch the way the row does: 0.1.33 gave the row the
            // instance's own name and left this line on the id, so the same launch read "alpha"
            // above a row that said "Alpha Long Instance Name".
            w.set_last_launch(row_name(&layout, last.instance.as_str()).into());
            w.set_last_note(note.as_str().into());
        }
    }
    // Version suggestions under the three Minecraft version boxes. Read from the cached Mojang
    // list; with no cache yet, fetch it once in the background (unless offline) so a first-time
    // user sees versions from the first keystroke.
    {
        let weak = w.as_weak();
        let root = layout.root().to_path_buf();
        let may_fetch = settings.fetch_version_manifest && !settings.offline_mode;
        let conc = settings.download_concurrency;
        let fetching = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        // Which box is waiting on the download; 0 when none is.
        let pending = std::sync::Arc::new(std::sync::atomic::AtomicI32::new(0));
        // Start the download at startup rather than on the first keystroke: a fresh data dir has
        // no version list, and the box should be able to suggest as soon as someone types.
        if may_fetch && !root.join("cache").join("version_manifest.json").exists() {
            kick_version_fetch(
                weak.clone(),
                root.clone(),
                conc,
                fetching.clone(),
                pending.clone(),
            );
        }
        kick_java_probe(w.as_weak(), root.clone());
        w.on_version_query(move |q, which| {
            let q = q.to_string();
            let cache = root.join("cache").join("version_manifest.json");
            let cached = std::fs::read_to_string(&cache)
                .ok()
                .and_then(|t| kokomc_core::meta::mojang::Manifest::parse(&t).ok());
            if let Some(m) = cached {
                if let Some(w) = weak.upgrade() {
                    show_hits(&w, &m, &q, which);
                }
                return;
            }
            if !may_fetch {
                return;
            }
            // Remember this box; the list is filled for whatever it holds when the download lands,
            // so a second keystroke is never needed.
            pending.store(which, std::sync::atomic::Ordering::SeqCst);
            kick_version_fetch(
                weak.clone(),
                root.clone(),
                conc,
                fetching.clone(),
                pending.clone(),
            );
        });
    }
    // A stored number outside what its row keeps is read as-is by everything that uses it, so it is
    // brought into range here and said out loud: a number that changes between sessions without a
    // word is the same fault as a box that shows a number other than the one that was saved.
    if let Some(note) = settings_range_fix(&mut settings) {
        let _ = settings.save(&layout.settings_file());
        toast(&w, note.as_str());
    }
    w.set_def_min_mem(settings.default_min_mem_mb.to_string().into());
    w.set_def_max_mem(settings.default_max_mem_mb.to_string().into());
    w.set_dl_concurrency(settings.download_concurrency.to_string().into());
    // Discord status while a game runs: strictly best effort, off unless the user opted in
    // and gave their own Discord application id. Started lazily so the setting applies
    // without a restart.
    let presence: Rc<std::cell::RefCell<Option<std::sync::mpsc::Sender<crate::presence::Cmd>>>> =
        Rc::new(std::cell::RefCell::new(None));
    w.set_discord_presence(settings.discord_presence);
    w.set_discord_app_id(settings.discord_app_id.clone().into());
    w.set_cf_key(settings.curseforge_api_key.clone().into());
    w.set_ms_id(settings.ms_client_id.clone().into());
    // the theme toggle was never written back, so a light choice was lost on restart
    w.set_dark(settings.theme != "light");
    let inst = Rc::new(VecModel::from(instance_rows(&layout)));
    let accts = Rc::new(VecModel::from(account_rows(&layout)));
    w.set_instances(ModelRc::from(inst.clone()));
    w.set_recent(ModelRc::new(VecModel::from(recent_rows(&layout))));
    w.set_backup_rows(ModelRc::new(VecModel::from(backup_rows(&layout))));
    w.set_accounts(ModelRc::from(accts.clone()));

    {
        let n = inst.row_count();
        w.set_home_sub(instances_label(n).into());
        set_footer_account(&w, &layout);
    }
    // The list is drawn from the folders on disk when the window opens, and redrawn when the app
    // itself changes something. A folder deleted from a file manager, or made by another tool, left
    // its row behind: the window said "5 instances" and offered play for something that was no
    // longer there, until the press failed with "no instance named test". This compares the two
    // and redraws only when they differ, so nothing moves under anyone's cursor.
    {
        let weak = w.as_weak();
        let layout_tick = layout.clone();
        let tick = std::rc::Rc::new(slint::Timer::default());
        let keep = tick.clone();
        tick.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_secs(2),
            move || {
                let _ = &keep;
                let Some(w) = weak.upgrade() else { return };
                // page 0 is the list; anywhere else the rows are not on screen
                if w.get_page() != 0 {
                    return;
                }
                if shown_instance_ids(&w) != instance_ids(&layout_tick) {
                    set_instance_list(&w, &layout_tick);
                }
            },
        );
    }

    // The worlds tab, the shots tab, the logs tab and the overview's world count are drawn when the
    // page opens,
    // and nothing redrew them: a world the game saved during a session left the tab reading "no
    // worlds yet", a screenshot it took left the shots tab saying to take one, and a folder deleted
    // in a file manager left the overview counting it. The page reported a result it had not looked
    // at since. This compares the folders on disk with the rows on screen and redraws only those
    // rows, so nothing typed into the page moves.
    {
        let weak = w.as_weak();
        let layout_tick = layout.clone();
        let tick = std::rc::Rc::new(slint::Timer::default());
        let keep = tick.clone();
        tick.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_secs(2),
            move || {
                let _ = &keep;
                let Some(w) = weak.upgrade() else { return };
                match w.get_page() {
                    // one instance: its tabs and its counts
                    4 => {
                        let id = w.get_d_id().to_string();
                        if id.is_empty() {
                            return;
                        }
                        let Ok(i) = Instance::load(&layout_tick.instances().join(&id)) else {
                            return;
                        };
                        let played_now = played_value(i.config.play_time_secs);
                        let stale_worlds = shown_world_folders(&w) != world_folders(&i);
                        let stale_played =
                            overview_value(&w, "played").as_deref() != Some(played_now.as_str());
                        let stale_shots =
                            SHOWN_SHOTS.with(|c| c.borrow().clone()) != shot_names(&i);
                        let stale_log = SHOWN_LOG.with(|c| c.borrow().clone()) != newest_log(&i);
                        // Only while no filter narrows the list: with one typed, the rows on
                        // screen are a subset of the folder and every pass would look different.
                        let stale_mods =
                            w.get_d_mod_filter().is_empty() && shown_mod_files(&w) != mod_names(&i);
                        if stale_worlds || stale_played {
                            refresh_worlds(&w, &i);
                        }
                        if stale_shots {
                            draw_shots(&w, &i);
                        }
                        if stale_log {
                            draw_log(&w, &layout_tick, &i);
                        }
                        if stale_mods {
                            draw_mods(&w, &layout_tick, &i);
                            // The mods tab follows the folder; the count in the facts grid above it
                            // was written when the page opened and kept the old number after a mod
                            // was deleted. A count is a claim, and this one had to keep up.
                            set_overview_row(&w, "mods", mods_on_disk(&i).to_string());
                        }
                        // The delete sentence counts worlds, mods and backups, and all three can
                        // change while this page is open. It was rebuilt only when the question
                        // armed, so on 0.1.151 an instance with a backup written a second earlier
                        // still read "There is no backup of it" directly under a line saying the
                        // backup had just been written: two surfaces disagreeing, and the wrong one
                        // was the sentence about what survives.
                        if SHOWN_DEL_COUNTS.with(|c| *c.borrow())
                            != Some(del_counts(&layout_tick, &i))
                        {
                            refresh_del_note(&w, &layout_tick, &i);
                        }
                    }
                    // the runtimes kokomc installed, which a command line can add or remove too
                    5 => {
                        let stale = shown_java_ids(&w) != java_ids(&layout_tick);
                        if stale {
                            w.set_javas(ModelRc::from(Rc::new(VecModel::from(java_rows(
                                &layout_tick,
                            )))));
                        }
                    }
                    // the recent list, which another window or the command line can play into
                    7 => {
                        let stale = shown_recent_keys(&w) != recent_keys(&layout_tick);
                        if stale {
                            w.invoke_refresh_total();
                        }
                    }
                    // the accounts, which the command line can add to or switch while the page is
                    // open: nothing else in the window ever re-read accounts.json
                    1 => {
                        let stale = shown_account_keys(&w) != account_keys(&layout_tick);
                        if stale {
                            w.set_accounts(ModelRc::from(Rc::new(VecModel::from(account_rows(
                                &layout_tick,
                            )))));
                            // the footer names the account in use, so it moves with the list
                            set_instance_list(&w, &layout_tick);
                        }
                    }
                    // the servers set up under <data>/servers, which `local-server setup` writes
                    8 => {
                        let stale = shown_server_keys(&w) != server_keys(layout_tick.root());
                        if stale {
                            srv_refresh(&w, layout_tick.root());
                        }
                    }
                    _ => {}
                }
            },
        );
    }
    w.set_javas(ModelRc::from(Rc::new(VecModel::from(java_rows(&layout)))));
    // setup_done sticks across launches: skipping the wizard is forever.
    w.set_first_run(!settings.setup_done && accts.row_count() == 0 && inst.row_count() == 0);
    {
        let data = layout.root().to_path_buf();
        let info = match kokomc_core::bedrock::detect(&data) {
            Some(b) => format!("Bedrock backend: {}", b.label()),
            None => "Bedrock backend: not set up yet. kokomc downloads the official mcpelauncher the first time you launch a Bedrock instance.".to_string(),
        };
        w.set_bedrock_info(info.into());
        w.set_bd_ready(kokomc_core::bedrock::detect(&data).is_some());
        // The backend is a 100+ MB download from upstream, so the page says what it is and how
        // big before anyone presses anything.
        w.set_bd_note(
            match kokomc_core::bedrock::asset() {
                Some(a) => format!("the official build, {}", kokomc_core::util::mb(a.size)),
                None => {
                    "the official build, which upstream does not publish for this CPU".to_string()
                }
            }
            .into(),
        );
        w.set_builds(ModelRc::from(Rc::new(VecModel::from(build_rows(&data)))));
        // A first server setup needs a real version, and a fixed default goes stale; offer the
        // newest release from the version list the launcher already cached, if there is one.
        if let Some(v) = cached_newest_release(&layout.cache()) {
            w.set_srv_newest_ver(v.as_str().into());
            if w.get_srv_mc().trim().is_empty() {
                w.set_srv_mc(v.as_str().into());
            }
        }
        srv_refresh(&w, &data);
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_bedrock_import(move |path, label| {
            let Some(w) = weak.upgrade() else { return };
            let path = path.trim().to_string();
            let label = label.trim().to_string();
            if !std::path::Path::new(&path).is_file() {
                w.set_bd_status("that file does not exist: use browse to find your APK".into());
                return;
            }
            if !is_apk(std::path::Path::new(&path)) {
                w.set_bd_status(
                    "that file is not an .apk: pick the .apk you downloaded from Google Play"
                        .into(),
                );
                return;
            }
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            let root = layout.root().to_path_buf();
            let weak2 = w.as_weak();
            std::thread::spawn(move || {
                let mut cmd =
                    kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
                cmd.arg("--data-dir")
                    .arg(&root)
                    .arg("bedrock-import")
                    .arg(&path);
                if !label.is_empty() {
                    cmd.arg("--label").arg(&label);
                }
                let (ok, msg) = match cmd.output() {
                    Ok(o) if o.status.success() => (
                        true,
                        String::from_utf8_lossy(&o.stdout)
                            .lines()
                            .last()
                            .unwrap_or("imported")
                            .to_string(),
                    ),
                    Ok(o) => (false, cli_reason(&String::from_utf8_lossy(&o.stderr))),
                    Err(e) => (false, e.to_string()),
                };
                let _ = weak2.upgrade_in_event_loop(move |w| {
                    w.set_bd_status(msg.into());
                    if ok {
                        w.set_builds(ModelRc::from(Rc::new(VecModel::from(build_rows(&root)))));
                    }
                });
            });
        });
    }
    {
        // The apk picker: a folder walk so nobody has to type a path by hand.
        let weak = w.as_weak();
        w.on_pick_open_at(move |hint| {
            let Some(w) = weak.upgrade() else { return };
            let dir = pick_start(&hint);
            let rows = apk_rows(&dir);
            w.set_pick_dir(dir.display().to_string().into());
            w.set_pick_note(
                "no .apk in this folder: open the folder your download went to"
                    .to_string()
                    .into(),
            );
            w.set_pick_rows(ModelRc::from(Rc::new(VecModel::from(rows))));
            w.set_pick_open(true);
        });
    }
    {
        let weak = w.as_weak();
        w.on_pick_up(move || {
            let Some(w) = weak.upgrade() else { return };
            let here = std::path::PathBuf::from(w.get_pick_dir().to_string());
            let Some(parent) = here.parent() else { return };
            let rows = apk_rows(parent);
            w.set_pick_dir(parent.display().to_string().into());
            w.set_pick_rows(ModelRc::from(Rc::new(VecModel::from(rows))));
        });
    }
    {
        let weak = w.as_weak();
        w.on_pick_enter(move |i| {
            let Some(w) = weak.upgrade() else { return };
            let model = w.get_pick_rows();
            let Some(m) = model.as_any().downcast_ref::<VecModel<PickRow>>() else {
                return;
            };
            let Some(row) = m.iter().nth(i as usize) else {
                return;
            };
            let path = row.path.to_string();
            let is_dir = row.dir;
            drop(model);
            if is_dir {
                let rows = apk_rows(std::path::Path::new(&path));
                w.set_pick_dir(path.into());
                w.set_pick_rows(ModelRc::from(Rc::new(VecModel::from(rows))));
            } else {
                w.set_bd_path(path.into());
                w.set_bd_status(String::new().into());
                w.set_pick_open(false);
            }
        });
    }
    {
        // Runs the CLI's `java-runtime install` in a child so the window stays responsive.
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_java_install(move |vendor, major| {
            let Some(w) = weak.upgrade() else { return };
            let major = major.trim().to_string();
            if major.parse::<u32>().is_err() {
                w.set_java_status("the version is a number, like 21".into());
                return;
            }
            // Installing a runtime downloads it. Offline mode says no network at all, and on
            // 0.1.148 this button fetched 165 MB of Temurin with offline mode switched on.
            if let Some(why) = net_refusal(&layout, NetPurpose::JavaRuntime) {
                w.set_java_status(why.into());
                return;
            }
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            let root = layout.root().to_path_buf();
            let vendor = vendor.to_string();
            let weak2 = w.as_weak();
            std::thread::spawn(move || {
                let mut cmd =
                    kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
                cmd.arg("--data-dir")
                    .arg(&root)
                    .arg("java-runtime")
                    .arg("install")
                    .arg(&vendor)
                    .arg(&major);
                let (ok, msg) = match cmd.output() {
                    Ok(o) if o.status.success() => (true, format!("installed {vendor} {major}")),
                    Ok(o) => (false, cli_reason(&String::from_utf8_lossy(&o.stderr))),
                    Err(e) => (false, e.to_string()),
                };
                let _ = weak2.upgrade_in_event_loop(move |w| {
                    w.set_java_status(msg.into());
                    if ok {
                        let layout = Layout::new(root);
                        w.set_javas(ModelRc::from(Rc::new(VecModel::from(java_rows(&layout)))));
                    }
                });
            });
        });
    }
    {
        // Removing a build deletes its files, so the first press only asks.
        let weak = w.as_weak();
        let layout = layout.clone();
        let pending: Rc<std::cell::RefCell<String>> =
            Rc::new(std::cell::RefCell::new(String::new()));
        w.on_bedrock_remove(move |id| {
            let Some(w) = weak.upgrade() else { return };
            let id = id.to_string();
            if *pending.borrow() != id {
                *pending.borrow_mut() = id.clone();
                w.set_bd_status(
                    format!("press remove again to delete the build \"{id}\". Instances that use it stop launching.").into(),
                );
                return;
            }
            pending.borrow_mut().clear();
            match kokomc_core::bedrock::remove_build(layout.root(), &id) {
                Ok(()) => {
                    w.set_bd_status(format!("removed {id}").into());
                    w.set_builds(ModelRc::from(Rc::new(VecModel::from(build_rows(layout.root())))));
                }
                Err(e) => w.set_bd_status(fault_line(&format!("could not remove {id}"), &e).into()),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_bedrock_backend(move |action| {
            let Some(w) = weak.upgrade() else { return };
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            let root = layout.root().to_path_buf();
            let apply = action == "update";
            let weak2 = w.as_weak();
            std::thread::spawn(move || {
                let mut cmd =
                    kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
                cmd.arg("--data-dir").arg(&root).arg("bedrock-update");
                if !apply {
                    cmd.arg("--check");
                }
                let (ok, msg) = match cmd.output() {
                    Ok(o) if o.status.success() => {
                        let out = String::from_utf8_lossy(&o.stdout);
                        // Last line says the result: "up to date", "build to install: ..." or "updated: ...".
                        (true, out.lines().last().unwrap_or("done").to_string())
                    }
                    Ok(o) => (false, cli_reason(&String::from_utf8_lossy(&o.stderr))),
                    Err(e) => (false, e.to_string()),
                };
                let _ = weak2.upgrade_in_event_loop(move |w| {
                    // A finished install changes the page: the backend line and the button set.
                    if apply && ok {
                        let ready = kokomc_core::bedrock::detect(&root);
                        let info = match &ready {
                            Some(b) => format!("Bedrock backend: {}", b.label()),
                            None => "Bedrock backend: not set up yet. kokomc downloads the official mcpelauncher the first time you launch a Bedrock instance.".to_string(),
                        };
                        w.set_bedrock_info(info.into());
                        w.set_bd_ready(ready.is_some());
                    }
                    w.set_bd_status(msg.into());
                });
            });
        });
    }
    let cur_for_save = Rc::new(std::cell::RefCell::new(String::new()));
    let all_rows = Rc::new(std::cell::RefCell::new(String::new()));
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let filter = all_rows.clone();
        let refresh = move |w: &AppWindow, layout: &Layout, q: &str| {
            let all = instance_rows(layout);
            let total = all.len();
            let rows = filter_instances(all, q);
            let shown = rows.len();
            if let Some(m) = w
                .get_instances()
                .as_any()
                .downcast_ref::<VecModel<InstanceRow>>()
            {
                m.set_vec(rows);
            }
            w.set_home_sub(instances_label_filtered(shown, total).into());
        };
        let refresh = Rc::new(refresh);
        {
            let weak = weak.clone();
            let layout = layout.clone();
            let refresh = refresh.clone();
            w.on_filter_changed(move |t| {
                *filter.borrow_mut() = t.to_string();
                if let Some(w) = weak.upgrade() {
                    refresh(&w, &layout, t.as_str());
                }
            });
        }
        {
            let weak = weak.clone();
            let layout = layout.clone();
            let refresh = refresh.clone();
            let cur = cur_for_save.clone();
            w.on_save_version(move |mc, loader| {
                let Some(w) = weak.upgrade() else { return };
                let id = cur.borrow().clone();
                let Ok(mut i) = open_instance(&layout, &id) else {
                    return toast(&w, "could not open instance");
                };
                let mc = mc.trim().to_string();
                if mc.is_empty() {
                    return toast(&w, "enter a Minecraft version");
                }
                let kind = loader_kind(loader);
                let same = i.config.mc_version == mc && i.config.loader.kind == kind;
                i.config.mc_version = mc;
                if i.config.loader.kind != kind {
                    // A loader version belongs to one loader, so clear it and let the next
                    // launch resolve the newest build for the kind that was picked.
                    i.config.loader = Loader {
                        kind,
                        version: String::new(),
                    };
                }
                match i.save() {
                    Ok(()) => {
                        refresh(&w, &layout, "");
                        detail(&w, &layout, &id);
                        // The standing line named the version that was just replaced, so it does
                        // not stay behind claiming a fault the change removed.
                        if w.get_d_dl()
                            .to_string()
                            .contains("is not in the version list")
                            && cached_has_version(&layout.cache(), &i.config.mc_version)
                                != Some(false)
                        {
                            w.set_d_dl("".into());
                        }
                        toast(
                            &w,
                            if same {
                                "nothing changed"
                            } else {
                                "version saved"
                            },
                        );
                    }
                    Err(e) => toast_fault(&w, "could not save", &e),
                }
            });
        }
        let cur2 = cur_for_save.clone();
        w.on_save_detail(move |name, mem, java, notes| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur2.borrow().clone();
            let Ok(mut i) = open_instance(&layout, &id) else {
                return toast(&w, "could not open instance");
            };
            let max_mem = match check_detail(&name, &mem, &java) {
                Ok(m) => m,
                Err(says) => return toast(&w, says),
            };
            i.config.name = name.trim().to_string();
            i.config.max_mem_mb = max_mem;
            i.config.java_path = java.trim().to_string();
            i.config.notes = notes.trim().to_string();
            match i.save() {
                Ok(()) => {
                    // Keep the filter that is on screen: a rename can move the instance out of
                    // the filtered list, and the list has to show that rather than quietly
                    // dropping the filter while its box still holds the query.
                    let q = w.get_filter_text().to_string();
                    refresh(&w, &layout, &q);
                    detail(&w, &layout, &id);
                    toast(&w, "saved");
                }
                Err(e) => toast_fault(&w, "could not save", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_backup_instance(move || {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            match kokomc_core::backup::backup_instance(&layout, &i) {
                Ok(p) => {
                    w.set_backup_rows(ModelRc::new(VecModel::from(backup_rows(&layout))));
                    // The file name rather than the whole path: the folder is the same for every
                    // backup and the name is the part that tells two of them apart.
                    let name = p
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| p.display().to_string());
                    say_instance(
                        &w,
                        &format!("backed up to {name} just now; the full list is on settings"),
                    );
                }
                Err(e) => say_instance(&w, &fault_line("could not back up the instance", &e)),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_backup_settings(move || {
            let Some(w) = weak.upgrade() else { return };
            match kokomc_core::backup::backup_settings(&layout) {
                Ok(p) => {
                    w.set_backup_rows(ModelRc::new(VecModel::from(backup_rows(&layout))));
                    toast(&w, &format!("backed up to {}", p.display()))
                }
                Err(e) => toast_fault(&w, "could not back up settings", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_restore_backup(move |index| {
            let Some(w) = weak.upgrade() else { return };
            // The row hands back its number, and the number indexes the list the same refresh built.
            let Some(b) = backup_at(index) else {
                toast(&w, "that backup is no longer there");
                return;
            };
            match b.kind {
                "settings" => match kokomc_core::backup::restore_settings(&layout, &b.path) {
                    Ok(_) => toast(
                        &w,
                        "settings restored. Restart kokomc to apply them. The old file was kept.",
                    ),
                    Err(e) => toast_fault(&w, "could not restore settings", &e),
                },
                "world" => {
                    let id = b.instance.clone().unwrap_or_default();
                    let Ok(i) = open_instance(&layout, &id) else {
                        toast(&w, "that instance is no longer there");
                        return;
                    };
                    match kokomc_core::worlds::restore_backup(&i, &b.name) {
                        Ok(_) => {
                            toast(
                                &w,
                                "world restored. The world it replaced was kept beside it.",
                            );
                        }
                        Err(e) => toast_fault(&w, "could not restore the world", &e),
                    }
                }
                _ => match kokomc_core::backup::restore_instance(&layout, &b.path) {
                    Ok(i) => {
                        set_instance_list(&w, &layout);
                        toast(&w, &format!("restored as {}", i.config.name));
                    }
                    Err(e) => toast_fault(&w, "could not restore", &e),
                },
            }
        });
    }
    // The install in flight, shared by the paths that start one, the activity row that shows it
    // and the header, which must not count a pack that is still being written as an instance.
    let install_slot: Installs = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let inst = install_slot.clone();
        let set = move || {
            if let Some(w) = weak.upgrade() {
                let (secs, mut n) = kokomc_core::backup::total_play_time(&layout.instances());
                // A pack that is still installing has a folder but is not an instance yet:
                // counting it makes the header say nine while the list shows eight.
                let installing: Vec<_> = lock_installs(&inst)
                    .iter()
                    .filter(|i| i.creates_instance)
                    .map(|i| i.before.clone())
                    .collect();
                for i in &installing {
                    let now: std::collections::BTreeSet<String> =
                        Instance::list(&layout.instances())
                            .into_iter()
                            .flatten()
                            .map(|x| x.id)
                            .collect();
                    n = n.saturating_sub(now.difference(i).count());
                }
                w.set_total_played(total_played_text(secs, n).into());
                w.set_recent(ModelRc::new(VecModel::from(recent_rows(&layout))));
            }
        };
        set();
        let again = set.clone();
        w.on_refresh_total(again);
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_duplicate_instance(move || {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            // A running game is writing to the folder this would read: logs, options and saves as
            // they are made. A copy taken then can hold half a world, so it refuses and says why,
            // the same way delete does, rather than making a copy that looks whole.
            if w.get_running_id().as_str() == id {
                toast(&w, "stop the game before duplicating it");
                return;
            }
            let new_name = format!("{} copy", i.config.name);
            match i.duplicate(&layout.instances(), &new_name) {
                Ok(n) => {
                    set_instance_list(&w, &layout);
                    say_instance(
                        &w,
                        &format!("duplicated as {}; it is in the list now", n.config.name),
                    );
                }
                Err(e) => toast_fault(&w, "could not duplicate", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        let armed: Rc<Arm> = Rc::new(Arm::default());
        w.on_delete_instance(move || {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            // the button must still show the armed label, and the arm must be old enough
            if !(w.get_d_del_confirm() && armed.ready(&id)) {
                armed.arm(&id);
                // Say what the press would take with it, counted now: the button already reads
                // "delete, worlds too", and a count is what tells a person whether that is two
                // worlds and nine mods or nothing they would miss.
                if let Ok(i) = open_instance(&layout, &id) {
                    let worlds = if i.is_bedrock() {
                        kokomc_core::bedrock_worlds::list(&i).len()
                    } else {
                        kokomc_core::worlds::list_worlds(&i).len()
                    };
                    let mods = if i.is_bedrock() {
                        i.config.bedrock_mods.len()
                    } else {
                        kokomc_core::mods::list(&i.mods_dir()).len()
                    };
                    w.set_d_del_note(
                        del_note(&i.config.name, worlds, mods, backups_of(&layout, &id)).into(),
                    );
                }
                w.set_d_del_confirm(true);
                return;
            }
            armed.clear();
            w.set_d_del_confirm(false);
            if w.get_running_id().as_str() == id {
                toast(&w, "stop the game before deleting it");
                return;
            }
            let Ok(i) = open_instance(&layout, &id) else {
                return toast(&w, "could not open instance");
            };
            let name = i.config.name.clone();
            match i.delete() {
                Ok(()) => {
                    set_instance_list(&w, &layout);
                    let q = w.get_filter_text().to_string();
                    let all = instance_rows(&layout);
                    let total = all.len();
                    let rows = filter_instances(all, &q);
                    let shown = rows.len();
                    if let Some(m) = w
                        .get_instances()
                        .as_any()
                        .downcast_ref::<VecModel<InstanceRow>>()
                    {
                        m.set_vec(rows);
                    }
                    w.set_home_sub(instances_label_filtered(shown, total).into());
                    w.set_page(0);
                    // The page the person lands on says what happened, and says the part that
                    // survives: the zips on the backups page are still there to restore from.
                    let kept = backups_of(&layout, &id);
                    w.set_list_note(
                        match kept {
                            0 => format!(
                                "deleted {name} and everything in it. It had no backup on the backups page, so nothing of it is left."
                            ),
                            1 => format!(
                                "deleted {name} and everything in it. One backup of it is still on the backups page."
                            ),
                            n => format!(
                                "deleted {name} and everything in it. {n} backups of it are still on the backups page."
                            ),
                        }
                        .into(),
                    );
                }
                Err(e) => toast_fault(&w, "could not delete it", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_lock_pin(move || {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            let res = kokomc_core::lockfile::pin(&i).and_then(|l| {
                let n = l.mods.len();
                kokomc_core::lockfile::write(&i, &l).map(|_| n)
            });
            match res {
                // A pin over an instance with no mods writes an empty lockfile, and "pinned 0 mods"
                // says a thing happened without saying there was nothing to pin.
                Ok(0) => say_instance(
                    &w,
                    "no mods installed in this instance, so nothing was pinned",
                ),
                Ok(n) => say_instance(
                    &w,
                    &format!(
                        "pinned {} in kokomc.lock.json",
                        kokomc_core::util::count(n, "mod", "mods")
                    ),
                ),
                Err(e) => say_instance(&w, &fault_line("could not pin mods", &e)),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_lock_check(move || {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            // An instance nobody has pinned is an ordinary state, not a failure. Saying
            // "lockfile check failed" over it reads as a broken app, so it says what to do
            // instead and the failure wording is kept for a check that really did fail.
            let res = match kokomc_core::lockfile::read(&i) {
                Ok(None) => {
                    say_instance(
                        &w,
                        "nothing is pinned yet; press pin mods to pin this instance's files",
                    );
                    return;
                }
                Ok(Some(l)) => kokomc_core::lockfile::drift(&i, &l).map_err(|e| e.message()),
                Err(e) => Err(e.to_string()),
            };
            match res {
                // Nothing to compare is not a pass. An instance with no mods matches an empty
                // lockfile trivially, and "mods match the lockfile" over it claims a check that
                // had nothing to check.
                Ok(d) if d.is_empty() => {
                    let n = kokomc_core::mods::list(&i.mods_dir()).len();
                    if n == 0 {
                        say_instance(
                            &w,
                            "no mods installed in this instance, so there is nothing to compare",
                        );
                    } else {
                        say_instance(
                            &w,
                            &format!(
                                "{} match the lockfile",
                                kokomc_core::util::count(n, "mod", "mods")
                            ),
                        );
                    }
                }
                Ok(d) => say_instance(
                    &w,
                    &format!(
                        "{}, first: {}",
                        kokomc_core::util::count(d.len(), "change", "changes"),
                        d[0]
                    ),
                ),
                Err(e) => say_instance(&w, &fault_line("lockfile check failed", &e)),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_loadout_save(move |name| {
            let Some(w) = weak.upgrade() else { return };
            if name.trim().is_empty() {
                return toast(&w, "name the loadout first");
            }
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            match kokomc_core::loadouts::save(&i, name.trim()) {
                Ok(n) => toast(
                    &w,
                    &format!(
                        "saved loadout {} ({})",
                        name.trim(),
                        kokomc_core::util::count(n, "mod", "mods")
                    ),
                ),
                Err(e) => toast_fault(&w, "could not save the loadout", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_loadout_apply(move |name| {
            let Some(w) = weak.upgrade() else { return };
            if name.trim().is_empty() {
                return toast(&w, "name the loadout first");
            }
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            match kokomc_core::loadouts::apply(&i, name.trim()) {
                Ok(done) => {
                    if done.failed.is_empty() {
                        toast(
                            &w,
                            &format!(
                                "loadout {}: {} changed",
                                name.trim(),
                                kokomc_core::util::count(done.changed, "mod", "mods")
                            ),
                        );
                    } else {
                        let names: Vec<&str> =
                            done.failed.iter().map(|(n, _)| n.as_str()).collect();
                        toast(
                            &w,
                            &format!(
                                "loadout {}: {} changed, {} could not be switched: {}. the folder is \
part loadout and part not",
                                name.trim(),
                                kokomc_core::util::count(done.changed, "mod", "mods"),
                                kokomc_core::util::count(done.failed.len(), "mod", "mods"),
                                names.join(", ")
                            ),
                        );
                    }
                    detail(&w, &layout, &id);
                }
                Err(e) => toast_fault(&w, "could not apply the loadout", &e),
            }
        });
    }
    {
        let slot: std::sync::Arc<std::sync::Mutex<Option<std::process::ChildStdin>>> =
            Default::default();
        let valid = |w: &AppWindow| -> Option<String> {
            match server_folder_name(&w.get_srv_name()) {
                Some(n) => Some(n),
                None => {
                    toast(w, "server name must be a plain folder name");
                    None
                }
            }
        };
        let weak = w.as_weak();
        let layout2 = layout.clone();
        let slot2 = slot.clone();
        {
            let weak = weak.clone();
            let layout_newest = layout2.clone();
            w.on_srv_use_newest(move || {
                let Some(w) = weak.upgrade() else { return };
                if w.get_srv_newest_busy() {
                    return;
                }
                // "newest" has to mean the newest now, not the newest this machine happened to
                // cache months ago, so the press fetches the list and says what it is doing.
                w.set_srv_newest_busy(true);
                w.set_srv_newest_note("fetching the version list to find the newest release...".into());
                // A suggestion list left open over the page belongs to what was typed, and this
                // press replaces that with a version nobody typed: keeping it up put two
                // different newest releases on screen at once, one in the field and one in the
                // list, and the list is the one a person clicks.
                if w.get_ver_for() == 3 {
                    let none: Vec<Row> = Vec::new();
                    w.set_ver_hits(ModelRc::from(Rc::new(VecModel::from(none))));
                    w.set_ver_sel(-1);
                }
                let cached = w.get_srv_newest_ver().to_string();
                let weak2 = w.as_weak();
                let layout3 = (*layout_newest).clone();
                std::thread::spawn(move || {
                    let s = Settings::load(&layout3.settings_file()).unwrap_or_default();
                    let conc = s.download_concurrency;
                    let res = fetch_manifest(layout3.root(), conc, s.net_rules());
                    let date = cached_list_date(&layout3.cache());
                    let _ = weak2.upgrade_in_event_loop(move |w| {
                        w.set_srv_newest_busy(false);
                        match res {
                            Some(m) => {
                                let v = m.latest.release.trim().to_string();
                                if v.is_empty() {
                                    w.set_srv_newest_note(
                                        "the list came back without a newest release, so the version here is unchanged. type a version such as 1.21.8.".into(),
                                    );
                                    return;
                                }
                                w.set_srv_newest_ver(v.as_str().into());
                                w.set_srv_mc(v.as_str().into());
                                w.set_srv_newest_note(
                                    format!("the list was refreshed: newest release is {v}.").into(),
                                );
                            }
                            None => w.set_srv_newest_note(
                                newest_failed_note(&cached, date).into(),
                            ),
                        }
                    });
                });
            });
        }
        w.on_srv_java_note_for(|version, installed| {
            let have = u32::try_from(installed).ok().filter(|m| *m > 0);
            srv_java_note(
                version.as_str(),
                kokomc_core::java::required_java_for(version.as_str()),
                have,
            )
            .into()
        });
        w.on_set_up_enabled(|running, eula, version, existing| {
            srv_set_up_enabled(ServerState {
                running,
                eula,
                ready: false,
                kind: "",
                name: "",
                version: version.as_str(),
                newest: "",
                existing: existing.as_str(),
            })
        });
        w.on_geyser_enabled(|ready, kind| srv_geyser_enabled(ready, kind.as_str()));
        w.on_start_enabled(srv_start_enabled);
        w.on_srv_hint_for(
            |running, eula, ready, kind, name, version, newest, existing| {
                srv_hint(ServerState {
                    running,
                    eula,
                    ready,
                    kind: kind.as_str(),
                    name: name.as_str(),
                    version: version.as_str(),
                    newest: newest.as_str(),
                    existing: existing.as_str(),
                })
                .into()
            },
        );
        w.on_srv_setup(move || {
            let Some(w) = weak.upgrade() else { return };
            let Some(n) = valid(&w) else { return };
            let mc = w.get_srv_mc().trim().to_string();
            if mc.is_empty() {
                toast(&w, "enter a Minecraft version");
                return;
            }
            let mut args = vec![
                n,
                "--kind".into(),
                w.get_srv_kind().to_string(),
                "--mc".into(),
                mc,
            ];
            if w.get_srv_eula() {
                args.push("--accept-eula".into());
            }
            srv_spawn(
                &w,
                layout2.root().to_path_buf(),
                SrvJob::Setup,
                args,
                false,
                slot2.clone(),
            );
        });
        let weak = w.as_weak();
        let layout2 = layout.clone();
        let slot2 = slot.clone();
        w.on_srv_geyser(move || {
            let Some(w) = weak.upgrade() else { return };
            let Some(n) = valid(&w) else { return };
            let dir = layout2.root().join("servers").join(&n);
            if !dir.join("server.jar").is_file() {
                w.set_srv_status(
                    format!("{n} is not set up yet. press set up to download it.").into(),
                );
                return;
            }
            if let Some(k) = kokomc_core::localserver::read_kind(&dir) {
                if k != kokomc_core::localserver::Kind::Paper {
                    toast(&w, "geyser needs a Paper server");
                    w.set_srv_status(
                        "geyser only works on a Paper server. set up a new one with kind: paper."
                            .into(),
                    );
                    return;
                }
            }
            srv_spawn(
                &w,
                layout2.root().to_path_buf(),
                SrvJob::Geyser,
                vec![n],
                false,
                slot2.clone(),
            );
        });
        // The world lock can be taken or released while this page is on screen: the server someone
        // started finishes starting, or it stops. Without a repeat the sentence a person is reading
        // outlives the fact, and start stays refused for a server that is already gone. Only the
        // probe runs on this tick, so nothing on the page moves under anyone's cursor.
        {
            let weak = w.as_weak();
            let layout3 = layout.clone();
            let tick = std::rc::Rc::new(slint::Timer::default());
            let keep = tick.clone();
            tick.start(
                slint::TimerMode::Repeated,
                std::time::Duration::from_secs(2),
                move || {
                    let _ = &keep;
                    let Some(w) = weak.upgrade() else { return };
                    // page 8 is the server page in main.slint's sidebar.
                    if w.get_page() != 8 {
                        return;
                    }
                    let name = w.get_srv_name().trim().to_string();
                    srv_probe_elsewhere(&w, layout3.root(), &name);
                },
            );
        }
        let weak = w.as_weak();
        let layout2 = layout.clone();
        let slot2 = slot.clone();
        w.on_srv_start(move || {
            let Some(w) = weak.upgrade() else { return };
            let Some(n) = valid(&w) else { return };
            let dir = layout2.root().join("servers").join(&n);
            if !dir.join("server.jar").is_file() {
                w.set_srv_status(format!("{n} is not set up yet. press set up to download it.").into());
                toast(&w, &format!("no server {n} yet"));
                return;
            }
            if !kokomc_core::localserver::eula_accepted(&dir) {
                toast(&w, "accept the Minecraft EULA first");
                w.set_srv_status(
                    format!(
                        "{n} cannot start until the Minecraft EULA is accepted. Read https://aka.ms/MinecraftEULA, tick accept the Minecraft EULA above, then press set up."
                    )
                    .into(),
                );
                return;
            }
            if let Some(port) = kokomc_core::localserver::already_up(&dir) {
                let line = format!(
                    "a server for {n} is already answering on port {port}. this window did not start it, so it cannot stop it: stop it where it was started."
                );
                w.set_srv_elsewhere(line.clone().into());
                w.set_srv_status(line.into());
                srv_reveal(&w);
                return;
            }
            if kokomc_core::localserver::world_lock(&dir)
                == kokomc_core::localserver::WorldLock::Held
            {
                // The page already carries the state; this line answers the press itself, so the two
                // are not the same sentence printed twice.
                w.set_srv_elsewhere(
                    srv_world_busy_text(&n, kokomc_core::localserver::server_port(&dir)).into(),
                );
                w.set_srv_status(
                    format!(
                        "start refused: a server for {n} is already using this world, so it holds the world lock. stop it where it runs, then start here."
                    )
                    .into(),
                );
                srv_reveal(&w);
                return;
            }
            srv_spawn(
                &w,
                layout2.root().to_path_buf(),
                SrvJob::Start,
                vec![n],
                true,
                slot2.clone(),
            );
        });
        let weak = w.as_weak();
        w.on_srv_stop(move || {
            let Some(w) = weak.upgrade() else { return };
            use std::io::Write;
            if let Ok(mut g) = slot.lock() {
                if let Some(si) = g.as_mut() {
                    let _ = si.write_all(b"stop\n");
                    let _ = si.flush();
                    w.set_srv_status("stopping...".into());
                }
            }
        });
        let weak = w.as_weak();
        let layout2 = layout.clone();
        w.on_srv_refresh(move |reveal| {
            let Some(w) = weak.upgrade() else { return };
            srv_refresh(&w, layout2.root());
            // Only an edit of the name field asks for this. Arriving on the page passes false, so a
            // person who has just scrolled the page keeps the place they scrolled to.
            if reveal {
                srv_reveal(&w);
            }
        });
        let weak = w.as_weak();
        let layout2 = layout.clone();
        w.on_srv_open(move |name| {
            let Some(w) = weak.upgrade() else { return };
            let name = name.to_string();
            let root = layout2.root();
            let dir = root.join("servers").join(&name);
            let Some(e) = kokomc_core::localserver::entry(&dir, &name) else {
                toast(&w, &format!("{name} is gone"));
                srv_refresh(&w, root);
                return;
            };
            w.set_srv_name(e.name.as_str().into());
            if !e.mc.is_empty() {
                w.set_srv_mc(e.mc.as_str().into());
            }
            if let Some(k) = e.kind {
                w.set_srv_kind(kokomc_core::localserver::kind_label(Some(k)).into());
            }
            w.set_srv_eula(e.eula);
            w.set_srv_ready(true);
            srv_probe_elsewhere(&w, root, &e.name);
            srv_reveal(&w);
            w.set_srv_status(
                if e.eula {
                    format!("{} is set up. press start to run it.", e.name)
                } else {
                    format!(
                        "{} is set up, but the Minecraft EULA is not accepted yet. Read https://aka.ms/MinecraftEULA, tick accept the Minecraft EULA above, then press set up.",
                        e.name
                    )
                }
                .into(),
            );
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_log_share_prepare(move || {
            let Some(w) = weak.upgrade() else { return };
            log_share(&w, layout.root().to_path_buf(), cur.borrow().clone(), false);
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_log_share_upload(move || {
            let Some(w) = weak.upgrade() else { return };
            log_share(&w, layout.root().to_path_buf(), cur.borrow().clone(), true);
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_options_sync(move |from| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let from = from.trim().to_string();
            let all: Vec<Instance> = Instance::list(&layout.instances())
                .into_iter()
                .flatten()
                .collect();
            let Some(src) = all
                .iter()
                .find(|i| i.id == from || i.config.name.eq_ignore_ascii_case(&from))
            else {
                toast(&w, &format!("no instance named {from}"));
                return;
            };
            let Some(dst) = all.iter().find(|i| i.id == id) else {
                return;
            };
            if src.id == dst.id {
                toast(&w, "pick a different instance to copy from");
                return;
            }
            // A source that has never been launched has no options.txt, and the raw read error
            // would put a filesystem path in front of the person instead of saying what to do.
            if !kokomc_core::optsync::path_of(src).is_file() {
                toast(
                    &w,
                    &format!(
                        "{} has no options.txt yet: launch it once, then copy",
                        src.config.name
                    ),
                );
                return;
            }
            let mut keys: Vec<String> = kokomc_core::optsync::DEFAULT_KEYS
                .iter()
                .map(|k| k.to_string())
                .collect();
            keys.push("key_*".into());
            match kokomc_core::optsync::sync(src, dst, &keys) {
                Ok(a) if a.is_empty() => toast(&w, "no matching options to copy"),
                Ok(a) => toast(&w, &format!("copied {} options (backup kept)", a.len())),
                Err(e) => toast_fault(&w, "could not sync options", &e),
            }
        });
    }
    w.on_open_url(|u| {
        let _ = kokomc_core::platform::with_no_window(std::process::Command::new(
            if cfg!(target_os = "macos") {
                "open"
            } else if cfg!(windows) {
                "explorer"
            } else {
                "xdg-open"
            },
        ))
        .arg(u.as_str())
        .spawn();
    });
    {
        let weak = w.as_weak();
        w.on_elide_mid(|s, px| elide_mid(s.as_str(), px).into());
        w.on_copy_text(move |text| {
            let Some(w) = weak.upgrade() else { return };
            match copy_to_clipboard(text.as_str()) {
                Ok(()) => toast(&w, "copied"),
                Err(e) => toast_fault(&w, "could not copy", &e),
            }
        });
    }
    let activity: Rc<VecModel<Row>> = Rc::new(VecModel::default());
    w.set_activity(ModelRc::from(activity.clone()));
    // A launch asked for while a game runs is not refused: it joins this queue and starts when
    // the slot frees. The activity page draws these as its queued rows.
    let queue: Rc<std::cell::RefCell<Vec<String>>> = Rc::new(std::cell::RefCell::new(Vec::new()));
    // The head of that line may fetch its files while a game holds the slot; this is that fetch.
    let preparing: Rc<std::cell::RefCell<Option<Preparing>>> =
        Rc::new(std::cell::RefCell::new(None));
    let cur = cur_for_save.clone();
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur.clone();
        w.on_open_instance(move |id| {
            let Some(w) = weak.upgrade() else { return };
            *cur.borrow_mut() = id.to_string();
            detail(&w, &layout, id.as_str());
        });
    }
    {
        let weak = w.as_weak();
        let cur = cur.clone();
        w.on_play_detail(move || {
            if let Some(w) = weak.upgrade() {
                let id = cur.borrow().clone();
                w.invoke_play(id.into());
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let dl_job: Rc<std::cell::RefCell<Option<DlJob>>> = Rc::new(std::cell::RefCell::new(None));
        w.on_download_detail(move || {
            let Some(w) = weak.upgrade() else { return };
            // A second press stops the fetch this page started. The child handles Ctrl+C by
            // stopping cleanly and keeping what it has already fetched.
            if let Some(j) = dl_job.borrow_mut().take() {
                #[cfg(unix)]
                let _ = std::process::Command::new("kill")
                    .arg("-INT")
                    .arg(j.pid.to_string())
                    .status();
                #[cfg(not(unix))]
                let _ =
                    kokomc_core::platform::with_no_window(std::process::Command::new("taskkill"))
                        .args(["/PID", &j.pid.to_string(), "/T", "/F"])
                        .status();
                w.set_d_dl_running(false);
                w.set_d_dl(format!("stopped {}: files already downloaded are kept", j.id).into());
                return;
            }
            let id = w.get_d_id().to_string();
            if id.is_empty() {
                return;
            }
            let Ok(exe) = std::env::current_exe() else {
                w.set_d_dl("could not start the download".into());
                return;
            };
            let mut cmd = kokomc_core::platform::with_no_window(std::process::Command::new(exe));
            cmd.arg("--data-dir")
                .arg(layout.root())
                .arg("launch")
                .arg(&id)
                .arg("--print-command");
            start_download(&w, &layout, &id, dl_job.clone(), cmd);
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_palette_query(move |q| {
            if let Some(w) = weak.upgrade() {
                let items: Vec<SharedString> = palette_entries(&layout, q.as_str())
                    .into_iter()
                    .map(Into::into)
                    .collect();
                w.set_palette_items(ModelRc::from(Rc::new(VecModel::from(items))));
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur.clone();
        w.on_palette_run(move |idx| {
            let Some(w) = weak.upgrade() else { return };
            let items = palette_entries(&layout, "");
            let shown: Vec<SharedString> = w.get_palette_items().iter().collect();
            let Some(cmd) = shown.get(idx as usize).map(|s| s.to_string()) else {
                return;
            };
            let _ = items;
            // A page jump lands on the page. The sheet that was open when the palette ran used to
            // stay on top of it, so the page the person asked for was hidden behind a form.
            let page = match cmd.as_str() {
                "go to instances" => Some(0),
                "go to accounts" => Some(1),
                "go to java" => Some(5),
                "go to bedrock" => Some(6),
                "go to activity" => Some(7),
                "go to server" => Some(8),
                "go to settings" => Some(2),
                "go to about" => Some(3),
                _ => None,
            };
            if let Some(p) = page {
                close_sheets(&w);
                w.set_page(p);
                return;
            }
            match cmd.as_str() {
                "new instance" => w.set_new_open(true),
                // The second press of a delete, shown in the palette's own list: the page's rule is
                // two presses at least 700ms apart, and this is the second one.
                sure if sure.starts_with("sure: delete ") => {
                    let name = sure.trim_start_matches("sure: delete ");
                    let found = Instance::list(&layout.instances())
                        .into_iter()
                        .flatten()
                        .find(|i| i.config.name == name);
                    if let Some(i) = found {
                        *cur.borrow_mut() = i.id.clone();
                        w.invoke_delete_instance();
                    }
                }
                other => {
                    let (verb, name) = other.split_once(' ').unwrap_or(("", ""));
                    let found = Instance::list(&layout.instances())
                        .into_iter()
                        .flatten()
                        .find(|i| i.config.name == name);
                    if let Some(i) = found {
                        if verb == "play" {
                            w.invoke_play(i.id.clone().into());
                        } else if verb == "delete" {
                            *cur.borrow_mut() = i.id.clone();
                            // First press: the instance page's handler arms it. The palette then asks
                            // in place, rather than sending the person to another page.
                            w.invoke_delete_instance();
                            w.set_palette_items(ModelRc::from(Rc::new(VecModel::from(vec![
                                SharedString::from(format!("sure: delete {}", i.config.name)),
                            ]))));
                            w.set_pal_sel(0);
                            w.set_pal_open(true);
                        } else if verb == "duplicate" || verb == "back up" {
                            // Same path the instance page's buttons take, so the palette cannot
                            // drift from what those buttons do.
                            *cur.borrow_mut() = i.id.clone();
                            if verb == "duplicate" {
                                w.invoke_duplicate_instance();
                            } else {
                                w.invoke_backup_instance();
                            }
                        } else {
                            *cur.borrow_mut() = i.id.clone();
                            detail(&w, &layout, &i.id);
                            w.set_tab(0);
                            w.set_page(4);
                        }
                    }
                }
            }
        });
    }
    {
        let layout = layout.clone();
        // Custom title bar (no-frame window): minimize, maximize, close and
        // drag. Slint 1.19 has set_minimized/set_maximized but no window
        // move, so dragging applies pointer deltas to the window position.
        w.on_win_minimize({
            let weak = w.as_weak();
            move || {
                if let Some(w) = weak.upgrade() {
                    w.window().set_minimized(true);
                }
            }
        });
        w.on_win_maximize({
            let weak = w.as_weak();
            move || {
                if let Some(w) = weak.upgrade() {
                    let win = w.window();
                    win.set_maximized(!win.is_maximized());
                }
            }
        });
        w.on_win_close({
            let weak = w.as_weak();
            let layout = layout.clone();
            move || {
                if let Some(w) = weak.upgrade() {
                    remember_window(&w, &layout);
                    let _ = w.hide();
                }
            }
        });
        // A window manager close (alt-F4, the taskbar) never reaches the title bar, so the
        // same bookkeeping hangs off the close request.
        {
            let weak = w.as_weak();
            let layout = layout.clone();
            w.window().on_close_requested(move || {
                if let Some(w) = weak.upgrade() {
                    remember_window(&w, &layout);
                }
                slint::CloseRequestResponse::HideWindow
            });
        }
        w.on_win_drag_start({
            let weak = w.as_weak();
            move || {
                if let Some(w) = weak.upgrade() {
                    if w.window().is_maximized() {
                        return;
                    }
                    // the OS runs the move, so it is smooth and snaps like a native title bar
                    use slint::winit_030::WinitWindowAccessor;
                    let _ = w.window().with_winit_window(|ww| ww.drag_window());
                }
            }
        });
        w.on_win_resize_start({
            let weak = w.as_weak();
            move |dir| {
                let Some(w) = weak.upgrade() else { return };
                if w.window().is_maximized() {
                    return;
                }
                // the OS runs the resize, so it is smooth and snaps like a native window
                use slint::winit_030::WinitWindowAccessor;
                let Some(dir) = resize_direction(dir.as_str()) else {
                    return;
                };
                let _ = w
                    .window()
                    .with_winit_window(|ww| ww.drag_resize_window(dir));
            }
        });
        w.on_first_run_done({
            let layout = layout.clone();
            move || {
                let mut st = Settings::load(&layout.settings_file()).unwrap_or_default();
                st.setup_done = true;
                let _ = st.save(&layout.settings_file());
            }
        });
    }
    {
        // Two cards with the same name cannot be told apart, so the new-instance sheet says
        // when a name is already taken instead of quietly making a second one.
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_new_name_hint(move |text| {
            let Some(w) = weak.upgrade() else { return };
            let name = text.trim();
            if name.is_empty() {
                w.set_new_name_note("".into());
                w.set_new_name_taken(false);
                return;
            }
            let base = kokomc_core::instance::slug(name);
            let taken = Instance::list(&layout.instances())
                .into_iter()
                .flatten()
                .any(|i| i.id == base || i.config.name.eq_ignore_ascii_case(name));
            if taken {
                w.set_new_name_note(
                    format!("an instance called {name} already exists; pick another name").into(),
                );
            } else {
                w.set_new_name_note("".into());
            }
            w.set_new_name_taken(taken);
        });
    }
    {
        // The sheet's create, its two ways out, and the refresh that gives the note a new date.
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_new_create(move |name, mc, loader| {
            let Some(w) = weak.upgrade() else { return };
            sheet_create(
                &w,
                &layout,
                name.to_string(),
                mc.to_string(),
                loader.to_string(),
                false,
            );
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_new_mc_anyway(move || {
            let Some(w) = weak.upgrade() else { return };
            let (name, mc, loader) = (
                w.get_new_name().trim().to_string(),
                w.get_new_mc().trim().to_string(),
                loader_word(w.get_new_loader()),
            );
            sheet_create(&w, &layout, name, mc, loader, true);
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_new_mc_refresh(move || {
            let Some(w) = weak.upgrade() else { return };
            let (name, mc, loader) = (
                w.get_new_name().trim().to_string(),
                w.get_new_mc().trim().to_string(),
                loader_word(w.get_new_loader()),
            );
            if mc.is_empty() {
                return;
            }
            w.set_new_mc_busy(true);
            let weak2 = w.as_weak();
            let layout2 = (*layout).clone();
            let conc = Settings::load(&layout2.settings_file())
                .unwrap_or_default()
                .download_concurrency;
            std::thread::spawn(move || {
                let rules = Settings::load(&layout2.settings_file())
                    .unwrap_or_default()
                    .net_rules();
                let res = fetch_manifest(layout2.root(), conc, rules);
                let _ = weak2.upgrade_in_event_loop(move |w| {
                    w.set_new_mc_busy(false);
                    match res {
                        None => w.set_new_mc_note(
                            format!(
                                "the list could not be refreshed, so it is still the one from before. {mc} is still not in it, so an instance on it could not install. use {mc} anyway still works."
                            )
                            .into(),
                        ),
                        Some(m) => {
                            show_hits(&w, &m, &mc, 1);
                            if !m.versions.iter().any(|v| v.id == mc) {
                                w.set_new_mc_note(
                                    version_unknown_note(&mc, cached_list_date(&layout2.cache()))
                                        .into(),
                                );
                                w.set_new_mc_hold(true);
                                w.set_new_anyway_label(format!("use {mc} anyway").into());
                            } else {
                                w.set_new_mc_note("".into());
                                w.set_new_mc_hold(false);
                                sheet_create(&w, &layout2, name, mc, loader, true);
                            }
                        }
                    }
                });
            });
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_create_instance(move |name, mc, loader| {
            let Some(w) = weak.upgrade() else { return };
            let (name, mc, loader) = (name.to_string(), mc.to_string(), loader.to_string());
            let layout = (*layout).clone();
            // Vanilla with a named version, and Bedrock, need no network: do it right here.
            // The label a create reports is one for a person to read ("opened (Bedrock Edition)"), not
            // the folder it made, so the instance to open is the one that was not there before.
            let before: std::collections::BTreeSet<String> =
                instance_ids(&layout).into_iter().collect();
            if loader == "bedrock" || (loader == "vanilla" && !mc.trim().is_empty()) {
                match create_guarded(&layout, &name, &mc, &loader) {
                    Ok(label) => {
                        toast(&w, &format!("created {label}"));
                        open_new_instance(&w, layout.root(), &before);
                    }
                    Err(e) => toast_fault(&w, "could not create", &e),
                }
                return;
            }
            toast(&w, "creating instance");
            let weak = w.as_weak();
            std::thread::spawn(move || {
                let res = create_guarded(&layout, &name, &mc, &loader);
                let _ = weak.upgrade_in_event_loop(move |w| match res {
                    Ok(label) => {
                        toast(&w, &format!("created {label}"));
                        open_new_instance(&w, layout.root(), &before);
                    }
                    Err(e) => toast_fault(&w, "could not create", &e),
                });
            });
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let accts = accts.clone();
        w.on_add_offline(move |name| -> bool {
            let Some(w) = weak.upgrade() else {
                return false;
            };
            if name.trim().is_empty() {
                toast(&w, "type a name for the local profile");
                w.set_wiz_name_note("type a name for the local profile".into());
                return false;
            }
            // The answer goes back to the page: a name the model refuses must leave what was typed
            // in the box, and the new-instance sheet must not step forward on a profile that was
            // never added.
            match add_offline_profile(&layout, name.as_str()) {
                Ok(()) => {
                    w.set_wiz_name_note("".into());
                    accts.set_vec(account_rows(&layout));
                    // the footer names the account, and it is read from the same list: leaving it
                    // alone here left "account: no account" on screen until the next launch.
                    set_instance_list(&w, &layout);
                    toast(&w, "local profile added");
                    true
                }
                Err(e) => {
                    toast_fault(&w, "could not add the profile", &e);
                    // Measured on 0.1.136: the welcome screen took "a b", did not advance and said
                    // nothing - the toast is gone in seconds and this screen is otherwise empty.
                    // The same sentence stays under the box while the name is still wrong.
                    w.set_wiz_name_note(e.to_string().into());
                    false
                }
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let accts = accts.clone();
        w.on_use_account(move |name| {
            let Some(w) = weak.upgrade() else { return };
            let res = switch_account(&layout, name.as_str());
            match res {
                Ok(()) => {
                    accts.set_vec(account_rows(&layout));
                    // switching accounts moves the footer line with it, not just on the next launch.
                    set_instance_list(&w, &layout);
                }
                Err(e) => toast_fault(&w, "could not switch account", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_play_world(move |world| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            if id.is_empty() {
                return;
            }
            let exe = match std::env::current_exe() {
                Ok(e) => e,
                Err(e) => return toast_fault(&w, "could not start into the world", &e),
            };
            match kokomc_core::platform::with_no_window(std::process::Command::new(exe))
                .arg("--data-dir")
                .arg(layout.root())
                .arg("launch")
                .arg(&id)
                .arg("--world")
                .arg(world.as_str())
                .spawn()
            {
                Ok(_) => toast(&w, &format!("starting into world {world}")),
                Err(e) => toast_fault(&w, "could not start into the world", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_world_backup(move |folder| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            if i.is_bedrock() {
                match kokomc_core::bedrock_worlds::backup(&i, folder.as_str()) {
                    Ok(p) => {
                        eprintln!("backed up to {}", p.display());
                        toast(
                            &w,
                            "world backed up. It is on the settings page, under backups.",
                        );
                    }
                    Err(e) => toast_fault(&w, "could not back up the world", &e),
                }
            } else {
                match kokomc_core::worlds::backup_world(&i, folder.as_str()) {
                    Ok(p) => {
                        // The path is a dot-directory a person will never open, so it goes to the
                        // log; the toast says where in the app the backup can be found.
                        eprintln!("backed up to {}", p.display());
                        toast(
                            &w,
                            "world backed up. It is on the settings page, under backups.",
                        );
                    }
                    Err(e) => toast_fault(&w, "could not back up the world", &e),
                }
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_world_duplicate(move |folder| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            match kokomc_core::bedrock_worlds::duplicate(&i, folder.as_str()) {
                Ok(n) => {
                    toast(&w, &format!("copied as {n}"));
                    detail(&w, &layout, &id);
                }
                Err(e) => toast_fault(&w, "could not copy the world", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_bedrock_use(move |game| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(mut i) = open_instance(&layout, &id) else {
                return;
            };
            i.config.bedrock_game = game.to_string();
            match i.save() {
                Ok(()) => {
                    toast(&w, "game build saved");
                    detail(&w, &layout, &id);
                }
                Err(e) => toast_fault(&w, "could not save", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_pack_install(move |path| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            match kokomc_core::bedrock_packs::install(&i, std::path::Path::new(path.as_str())) {
                Ok(done) => {
                    let names: Vec<&str> = done.packs.iter().map(|p| p.name.as_str()).collect();
                    if done.failed.is_empty() {
                        toast(&w, &format!("installed {}", names.join(", ")));
                    } else {
                        let bad: Vec<&str> = done.failed.iter().map(|(n, _)| n.as_str()).collect();
                        toast(
                            &w,
                            &format!(
                                "installed {}; {} could not be installed: {}",
                                if names.is_empty() {
                                    "nothing".to_string()
                                } else {
                                    names.join(", ")
                                },
                                kokomc_core::util::count(done.failed.len(), "pack", "packs"),
                                bad.join(", ")
                            ),
                        );
                    }
                    w.set_d_pack_path("".into());
                    detail(&w, &layout, &id);
                }
                Err(e) => toast_fault(&w, "could not install the pack", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_pack_world(move |folder| {
            let Some(w) = weak.upgrade() else { return };
            PACK_WORLD.with(|c| *c.borrow_mut() = folder.to_string());
            let id = cur.borrow().clone();
            detail(&w, &layout, &id);
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_pack_toggle(move |uuid| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            let world = pack_world(&kokomc_core::bedrock_worlds::list(&i));
            if world.is_empty() {
                return toast(&w, "no world to enable the pack for");
            }
            let on = kokomc_core::bedrock_packs::scan(&i)
                .into_iter()
                .find(|p| p.uuid == uuid.as_str())
                .and_then(|p| {
                    kokomc_core::bedrock_packs::world_packs(&i, &world, &p.kind)
                        .ok()
                        .map(|list| !list.iter().any(|(u, _)| *u == p.uuid))
                });
            let Some(on) = on else { return };
            match kokomc_core::bedrock_packs::set_enabled(&i, &world, uuid.as_str(), on) {
                Ok(()) => {
                    toast(
                        &w,
                        if on {
                            "pack enabled for the world"
                        } else {
                            "pack disabled for the world"
                        },
                    );
                    detail(&w, &layout, &id);
                }
                Err(e) => toast_fault(&w, "could not toggle the pack", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_world_import(move |path| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            match kokomc_core::bedrock_worlds::import(&i, std::path::Path::new(path.as_str())) {
                Ok(n) => {
                    toast(&w, &format!("imported as {n}"));
                    w.set_d_world_path("".into());
                    detail(&w, &layout, &id);
                }
                Err(e) => toast_fault(&w, "could not import the world", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_world_export(move |folder| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            let dir = layout.root().join("exports");
            let _ = std::fs::create_dir_all(&dir);
            let out = dir.join(format!("{}.mcworld", folder.as_str()));
            match kokomc_core::bedrock_worlds::export(&i, folder.as_str(), &out) {
                Ok(()) => toast(&w, &format!("exported to {}", out.display())),
                Err(e) => toast_fault(&w, "could not export the world", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_bd_opt_set(move |key, value| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(mut i) = open_instance(&layout, &id) else {
                return;
            };
            match kokomc_core::bedrock_options::normalise(key.as_str(), value.as_str()) {
                Ok(v) => {
                    i.config.bedrock_game_options.insert(key.to_string(), v);
                    match i.save() {
                        Ok(()) => {
                            toast(&w, "option saved");
                            w.set_d_opt_key("".into());
                            w.set_d_opt_value("".into());
                            detail(&w, &layout, &id);
                        }
                        Err(e) => toast_fault(&w, "could not save", &e),
                    }
                }
                Err(e) => toast_fault(&w, "bad option", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        w.on_pads_refresh(move || {
            let Some(w) = weak.upgrade() else { return };
            w.set_d_bd_pads(ModelRc::from(Rc::new(VecModel::from(pad_rows()))));
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_bd_opt_unset(move |key| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(mut i) = open_instance(&layout, &id) else {
                return;
            };
            i.config.bedrock_game_options.remove(key.as_str());
            match i.save() {
                Ok(()) => {
                    toast(&w, "option removed");
                    detail(&w, &layout, &id);
                }
                Err(e) => toast_fault(&w, "could not save", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_pack_check(move || {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            let problems = kokomc_core::bedrock_packs::check(&i);
            w.set_d_pack_msg(
                if problems.is_empty() {
                    "packs look fine".to_string()
                } else {
                    problems.join("; ")
                }
                .into(),
            );
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_world_delete(move |folder| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            let gone = if i.is_bedrock() {
                kokomc_core::bedrock_worlds::delete(&i, folder.as_str())
            } else {
                kokomc_core::worlds::delete_world(&i, folder.as_str())
            };
            match gone {
                Ok(()) => {
                    toast(&w, "world deleted");
                    detail(&w, &layout, &id);
                }
                Err(e) => toast_fault(&w, "could not delete the world", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_mod_toggled(move |file| {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            let Ok(i) = open_instance(&layout, &id) else {
                return;
            };
            let list = kokomc_core::mods::list(&i.mods_dir());
            let Some(m) = list.iter().find(|m| m.file_name == file.as_str()) else {
                return;
            };
            match kokomc_core::mods::set_enabled(m, !m.enabled) {
                Ok(_) => {
                    toast(
                        &w,
                        if m.enabled {
                            "mod disabled"
                        } else {
                            "mod enabled"
                        },
                    );
                    detail(&w, &layout, &id);
                }
                Err(e) => toast_fault(&w, "could not toggle the mod", &e),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_mods_update(move || {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            if id.is_empty() {
                return;
            }
            w.set_mods_status("checking...".into());
            let exe = match std::env::current_exe() {
                Ok(e) => e,
                Err(e) => return toast_fault(&w, "could not check for updates", &e),
            };
            let weak2 = w.as_weak();
            let root = layout.root().to_path_buf();
            std::thread::spawn(move || {
                let out = kokomc_core::platform::with_no_window(std::process::Command::new(exe))
                    .arg("--data-dir")
                    .arg(&root)
                    .arg("mods")
                    .arg("update")
                    .arg(&id)
                    .output();
                let mut found = 0;
                let text = match out {
                    Ok(o) => {
                        let stdout = String::from_utf8_lossy(&o.stdout);
                        found = updates_listed(&stdout);
                        let stderr = String::from_utf8_lossy(&o.stderr);
                        let first = stdout
                            .lines()
                            .chain(stderr.lines())
                            .take(2)
                            .collect::<Vec<_>>()
                            .join("; ");
                        if first.is_empty() {
                            "no answer".to_string()
                        } else {
                            first
                        }
                    }
                    Err(e) => e.to_string(),
                };
                let _ = weak2.upgrade_in_event_loop(move |w| {
                    w.set_mods_status(text.into());
                    w.set_mods_updates(found);
                });
            });
        });
    }
    {
        // Applying what the check found is a second command: the command line keeps a snapshot
        // before it touches a jar, and `kokomc mods undo` reverses it.
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_mods_apply(move || {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            if id.is_empty() {
                return;
            }
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            let root = layout.root().to_path_buf();
            let weak2 = w.as_weak();
            let root3 = root.clone();
            std::thread::spawn(move || {
                let mut cmd =
                    kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
                cmd.arg("--data-dir")
                    .arg(&root)
                    .arg("mods")
                    .arg("update")
                    .arg(&id)
                    .arg("--apply");
                let msg = stream_mods(
                    weak2.clone(),
                    "updating".to_string(),
                    cmd,
                    std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
                    0,
                    Layout::new(&root),
                );
                // The command line ends an apply with "updated 1. Undo with: kokomc mods undo
                // ...", which is a command to type. The window can run that itself, so the hint
                // comes off the line and a button takes its place.
                let line = match msg.find(" Undo with:") {
                    Some(i) => msg[..i].to_string(),
                    None => msg.clone(),
                };
                let can_undo = line.starts_with("updated ");
                let _ = weak2.upgrade_in_event_loop(move |w| {
                    w.set_mods_updates(0);
                    w.set_mods_undo(can_undo);
                    w.set_mods_status(line.clone().into());
                    detail(&w, &Layout::new(&root3), &id);
                });
            });
        });
    }
    {
        // Technic's Solder publishes one list of its own packs and no search, so the sheet reads
        // that list and offers each pack by name; installing is the same technic:<slug> ref the
        // code box takes, so there is no second install path.
        let weak = w.as_weak();
        let layout_tech = layout.clone();
        w.on_technic_list(move || {
            if let Some(why) = net_refusal(&layout_tech, NetPurpose::ModApis) {
                if let Some(w) = weak.upgrade() {
                    toast(&w, &why);
                }
                return;
            }
            let weak2 = weak.clone();
            // Read here, at the press, and carried into the thread as a plain value: Layout is
            // shared by Rc and cannot cross a thread boundary.
            let tech_rules = Settings::load(&layout_tech.settings_file())
                .unwrap_or_default()
                .net_rules();
            std::thread::spawn(move || {
                let packs = (|| -> Result<Vec<(String, String)>, String> {
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .map_err(|e| e.to_string())?;
                    let dl = kokomc_core::download::Downloader::new(1, "kokomc-gui", tech_rules)
                        .map_err(|e| e.to_string())?;
                    rt.block_on(kokomc_core::technic::official_packs(
                        &dl,
                        kokomc_core::technic::SOLDER,
                    ))
                    .map_err(|e| e.to_string())
                })();
                // The rows are built on the window's own thread: a ModRow holds a slint image,
                // which cannot cross from a worker thread.
                match packs {
                    Ok(list) => {
                        let _ = weak2.upgrade_in_event_loop(move |w| {
                            let rows: Vec<ModRow> = list
                                .into_iter()
                                .map(|(slug, name)| ModRow {
                                    a: name.into(),
                                    b: slug.clone().into(),
                                    c: "".into(),
                                    file: slug.into(),
                                    icon: slint::Image::default(),
                                })
                                .collect();
                            w.set_d_technic(ModelRc::from(Rc::new(VecModel::from(rows))));
                        });
                    }
                    Err(e) => {
                        let _ = weak2.upgrade_in_event_loop(move |w| {
                            w.set_mods_status(
                                fault_line("could not read Technic's pack list", &e).into(),
                            );
                        });
                    }
                }
            });
        });
    }
    {
        // Putting the mods back is one command over the snapshot the apply took, so the tab runs
        // it instead of telling the user to.
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_mods_undo_run(move || {
            let Some(w) = weak.upgrade() else { return };
            let id = cur.borrow().clone();
            if id.is_empty() {
                return;
            }
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            let root = layout.root().to_path_buf();
            let weak2 = w.as_weak();
            let root3 = root.clone();
            std::thread::spawn(move || {
                let mut cmd =
                    kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
                cmd.arg("--data-dir")
                    .arg(&root)
                    .arg("mods")
                    .arg("undo")
                    .arg(&id);
                let msg = stream_mods(
                    weak2.clone(),
                    "undoing".to_string(),
                    cmd,
                    std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
                    0,
                    Layout::new(&root),
                );
                let _ = weak2.upgrade_in_event_loop(move |w| {
                    w.set_mods_undo(false);
                    w.set_mods_status(msg.clone().into());
                    detail(&w, &Layout::new(&root3), &id);
                });
            });
        });
    }
    // ---- get-content browser ----
    fn kind_name(k: i32) -> &'static str {
        match k {
            1 => "shader",
            2 => "resourcepack",
            3 => "modpack",
            _ => "mod",
        }
    }
    /// The rows the sheet shows for one page of hits, icons included.
    fn browse_rows(
        hits: &[serde_json::Value],
        icons: &[Option<std::path::PathBuf>],
    ) -> Vec<BrowseRow> {
        hits.iter()
            .enumerate()
            .map(|(n, h)| BrowseRow {
                slug: h["slug"].as_str().unwrap_or("").into(),
                title: h["title"].as_str().unwrap_or("").into(),
                desc: h["description"].as_str().unwrap_or("").into(),
                downloads: fmt_downloads(h["downloads"].as_u64().unwrap_or(0)).into(),
                selected: false,
                icon: icons
                    .get(n)
                    .and_then(|p| p.as_ref())
                    .map(|p| cached_image(p))
                    .unwrap_or_default(),
            })
            .collect()
    }

    fn cli_search(
        exe: &std::path::Path,
        root: &std::path::Path,
        q: &str,
        kind: &str,
        loader: Option<&str>,
        mc: Option<&str>,
        page: Paging,
    ) -> Result<Vec<serde_json::Value>, String> {
        let mut cmd = kokomc_core::platform::with_no_window(std::process::Command::new(exe));
        cmd.arg("--data-dir")
            .arg(root)
            .arg("mods")
            .arg("search")
            .arg(q)
            .arg("--kind")
            .arg(kind)
            .arg("--json");
        if let Some(l) = loader {
            cmd.arg("--loader").arg(l);
        }
        if let Some(v) = mc {
            cmd.arg("--mc").arg(v);
        }
        cmd.arg("--offset").arg(page.offset.to_string());
        cmd.arg("--limit").arg(page.limit.to_string());
        let out = cmd.output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(cli_reason(&String::from_utf8_lossy(&out.stderr)));
        }
        serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
    }
    {
        // "modpack" on the new-instance sheet: open the content browser on its modpacks tab,
        // with no instance selected so the search is not filtered by an old one.
        let weak = w.as_weak();
        let cur = cur_for_save.clone();
        w.on_open_modpacks(move || {
            let Some(w) = weak.upgrade() else { return };
            cur.borrow_mut().clear();
            w.set_browse_kind(3);
            w.set_browse_open(true);
            w.invoke_browse_search("".into());
        });
    }
    {
        // A pack code typed on the modpacks tab: an FTB id or a Modrinth slug installs
        // the same way the selected rows do, as its own instance.
        let weak = w.as_weak();
        let layout = layout.clone();
        let islot = install_slot.clone();
        w.on_pack_from_code(move |text| {
            let Some(w) = weak.upgrade() else { return };
            let Some(target) = pack_target(text.as_str()) else {
                w.set_browse_status(
                    "that is not a pack code. try a number like 96, ftb:96, or a slug like better-mc"
                        .into(),
                );
                return;
            };
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            let root = layout.root().to_path_buf();
            let before: std::collections::BTreeSet<String> = Instance::list(&layout.instances())
                .into_iter()
                .flatten()
                .map(|i| i.id)
                .collect();
            let head = match &target {
                PackTarget::Ftb(id) => format!("ftb:{id}"),
                PackTarget::Slug(slug) => slug.clone(),
                PackTarget::Technic(slug, Some(b)) => format!("technic:{slug}:{b}"),
                PackTarget::Technic(slug, None) => format!("technic:{slug}"),
                PackTarget::Atl(pack, Some(v)) => format!("atl:{pack}:{v}"),
                PackTarget::Atl(pack, None) => format!("atl:{pack}"),
            };
            w.set_browse_status(format!("installing {head}...").into());
            // The row says what is being fetched from the first moment, so it does not sit
            // blank until the importer prints its first progress line.
            let seed = format!("downloading {head}");
            let iid = imp_add(&islot, Install {
                id: next_import_id(),
                state: "installing".to_string(),
                name: head.clone(),
                pid: 0,
                started: std::time::Instant::now(),
                before: before.clone(),
                creates_instance: true,
                owned: None,
                detail: seed.clone(),
                spec: Some(JobSpec {
                    argv: pack_argv(&target),
                    sheet: Sheet::Browse,
                    name: head.clone(),
                    creates_instance: true,
                }),
            });
            sync_imp_rows(&w, &islot);
            let slot = islot.clone();
            let lay = (*layout).clone();
            let weak2 = w.as_weak();
            std::thread::spawn(move || {
                let mut cmd =
                    kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
                cmd.arg("--data-dir").arg(&root);
                match &target {
                    PackTarget::Ftb(id) => {
                        cmd.arg("import").arg(format!("ftb:{id}"));
                    }
                    PackTarget::Slug(slug) => {
                        cmd.arg("mods").arg("pack-install").arg(slug);
                    }
                    PackTarget::Technic(slug, b) => {
                        let mut r = format!("technic:{slug}");
                        if let Some(b) = b {
                            r.push(':');
                            r.push_str(b);
                        }
                        cmd.arg("import").arg(r);
                    }
                    PackTarget::Atl(pack, v) => {
                        let mut r = format!("atl:{pack}");
                        if let Some(v) = v {
                            r.push(':');
                            r.push_str(v);
                        }
                        cmd.arg("import").arg(r);
                    }
                }
                let msg = stream_pack(weak2.clone(), head.clone(), cmd, slot.clone(), iid, lay.clone());
                let shown = format!("{head}: {msg}");
                let root3 = root.clone();
                let before3 = before.clone();
                let _ = weak2.upgrade_in_event_loop(move |w| {
                    w.set_browse_status(shown.into());
                    open_new_instance(&w, &root3, &before3);
                });
            });
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_browse_search(move |q| {
            let Some(w) = weak.upgrade() else { return };
            // The box shows the query that actually ran. The sheet used to reopen with the old
            // words in the box and a blank search under them, so the default list sat beneath a
            // name the person had typed.
            w.set_browse_query(q.as_str().into());
            w.set_browse_status("searching...".into());
            w.set_browse_more(false);
            let kind = kind_name(w.get_browse_kind()).to_string();
            let exe = match std::env::current_exe() {
                Ok(e) => e,
                Err(_) => return,
            };
            let root = layout.root().to_path_buf();
            // Filter by the open instance: its loader (mods only) and its
            // Minecraft version, like Prism does.
            let (loader, mc) = Instance::load(&layout.instances().join(cur.borrow().as_str()))
                .map(|i| search_filter(&i.config))
                .unwrap_or((None, None));
            let weak2 = w.as_weak();
            std::thread::spawn(move || {
                let mut r = cli_search(
                    &exe,
                    &root,
                    &q,
                    &kind,
                    loader.as_deref(),
                    mc.as_deref(),
                    Paging {
                        offset: 0,
                        limit: BROWSE_PAGE,
                    },
                );
                // Modpack searches also list FTB packs; a failed FTB lookup just adds nothing.
                if kind == "modpack" && !q.trim().is_empty() {
                    let out =
                        kokomc_core::platform::with_no_window(std::process::Command::new(&exe))
                            .arg("--data-dir")
                            .arg(&root)
                            .arg("mods")
                            .arg("ftb-search")
                            .arg(&q)
                            .output();
                    if let (Ok(hits), Ok(o)) = (r.as_mut(), out) {
                        if o.status.success() {
                            if let Ok(more) =
                                serde_json::from_slice::<Vec<serde_json::Value>>(&o.stdout)
                            {
                                hits.extend(more);
                            }
                        }
                    }
                }
                let icons = r.as_ref().ok().map(|hits| cache_project_icons(&root, hits));
                let _ = weak2.upgrade_in_event_loop(move |w| match r {
                    Ok(hits) => {
                        let icons = icons.unwrap_or_default();
                        let rows = browse_rows(&hits, &icons);
                        let more = page_is_full(rows.len());
                        w.set_browse_status(
                            format!(
                                "{} result{}",
                                rows.len(),
                                if rows.len() == 1 { "" } else { "s" }
                            )
                            .into(),
                        );
                        w.set_browse_results(ModelRc::from(Rc::new(VecModel::from(rows))));
                        w.set_browse_any(false);
                        w.set_browse_more(more);
                    }
                    Err(e) => w.set_browse_status(e.into()),
                });
            });
        });
    }
    {
        // The next page: the sheet showed its first ten hits and said nothing about the rest.
        // This starts where the rows on screen end. Packs from FTB come with the first page only,
        // because that list has no offset of its own.
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        w.on_browse_next(move || {
            let Some(w) = weak.upgrade() else { return };
            if w.get_browse_busy() {
                return;
            }
            let shown = w.get_browse_results().row_count() as u32;
            let q = w.get_browse_query().to_string();
            let kind = kind_name(w.get_browse_kind()).to_string();
            let exe = match std::env::current_exe() {
                Ok(e) => e,
                Err(_) => return,
            };
            let root = layout.root().to_path_buf();
            let (loader, mc) = Instance::load(&layout.instances().join(cur.borrow().as_str()))
                .map(|i| search_filter(&i.config))
                .unwrap_or((None, None));
            w.set_browse_more(false);
            w.set_browse_status("searching...".into());
            let weak2 = w.as_weak();
            std::thread::spawn(move || {
                let r = cli_search(
                    &exe,
                    &root,
                    &q,
                    &kind,
                    loader.as_deref(),
                    mc.as_deref(),
                    Paging {
                        offset: shown,
                        limit: BROWSE_PAGE,
                    },
                );
                let icons = r.as_ref().ok().map(|hits| cache_project_icons(&root, hits));
                let _ = weak2.upgrade_in_event_loop(move |w| match r {
                    Ok(hits) => {
                        let icons = icons.unwrap_or_default();
                        let more = page_is_full(hits.len());
                        let rows = browse_rows(&hits, &icons);
                        let model = w.get_browse_results();
                        if let Some(m) = model.as_any().downcast_ref::<VecModel<BrowseRow>>() {
                            for row in rows {
                                m.push(row);
                            }
                        }
                        let total = w.get_browse_results().row_count();
                        w.set_browse_status(
                            format!("{} result{}", total, if total == 1 { "" } else { "s" }).into(),
                        );
                        w.set_browse_more(more);
                    }
                    Err(e) => w.set_browse_status(e.into()),
                });
            });
        });
    }
    {
        let weak = w.as_weak();
        w.on_browse_toggle(move |i| {
            let Some(w) = weak.upgrade() else { return };
            let model = w.get_browse_results();
            if let Some(m) = model.as_any().downcast_ref::<VecModel<BrowseRow>>() {
                if let Some(mut row) = m.iter().nth(i as usize) {
                    row.selected = !row.selected;
                    m.set_row_data(i as usize, row);
                }
                // "install selected" with nothing selected looked ready and did nothing.
                w.set_browse_any(m.iter().any(|r| r.selected));
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_browse_info(move |i| {
            let Some(w) = weak.upgrade() else { return };
            let model = w.get_browse_results();
            let Some(m) = model.as_any().downcast_ref::<VecModel<BrowseRow>>() else {
                return;
            };
            let Some(row) = m.iter().nth(i as usize) else {
                return;
            };
            let slug = row.slug.to_string();
            let title = row.title.to_string();
            let desc = row.desc.to_string();
            drop(model);
            // FTB packs have no Modrinth page: show the blurb the search already returned.
            if slug.starts_with("ftb:") {
                let mut lines: Vec<Row> = crate::markdown::to_lines(&desc)
                    .into_iter()
                    .map(|l| Row {
                        a: "".into(),
                        b: l.text.into(),
                        c: "".into(),
                        icon: slint::Image::default(),
                        file: "".into(),
                    })
                    .collect();
                lines.push(Row {
                    a: "".into(),
                    b: "Installs as a new instance. Pick it and press download selected.".into(),
                    c: "".into(),
                    icon: slint::Image::default(),
                    file: "".into(),
                });
                w.set_detail_lines(ModelRc::from(Rc::new(VecModel::from(lines))));
                w.set_detail_title(title.into());
                return;
            }
            let exe = match std::env::current_exe() {
                Ok(e) => e,
                Err(_) => return,
            };
            let root = layout.root().to_path_buf();
            let weak2 = w.as_weak();
            w.set_detail_title((title.clone() + "  (loading)").into());
            std::thread::spawn(move || {
                let out = kokomc_core::platform::with_no_window(std::process::Command::new(&exe))
                    .arg("--data-dir")
                    .arg(&root)
                    .arg("mods")
                    .arg("info")
                    .arg(&slug)
                    .arg("--json")
                    .output();
                let _ = weak2.upgrade_in_event_loop(move |w| match out {
                    Ok(o) if o.status.success() => {
                        let v: serde_json::Value = match serde_json::from_slice(&o.stdout) {
                            Ok(v) => v,
                            Err(e) => {
                                kokomc_core::fault::note_text(
                                    &kokomc_core::platform::data_dir(),
                                    "could not read the mod info",
                                    &e.to_string(),
                                );
                                w.set_detail_title(
                                    format!("{title}  (the mod info could not be read)").into(),
                                );
                                return;
                            }
                        };
                        let body = v["body"].as_str().unwrap_or("");
                        let lines: Vec<Row> = crate::markdown::to_lines(body)
                            .into_iter()
                            .take(400)
                            .map(|l| Row {
                                a: match l.kind {
                                    crate::markdown::LineKind::Heading => "h".into(),
                                    crate::markdown::LineKind::Bullet => "b".into(),
                                    crate::markdown::LineKind::Code => "c".into(),
                                    crate::markdown::LineKind::Plain => "".into(),
                                },
                                b: l.text.into(),
                                c: "".into(),
                                icon: slint::Image::default(),
                                file: "".into(),
                            })
                            .collect();
                        w.set_detail_lines(ModelRc::from(Rc::new(VecModel::from(lines))));
                        w.set_detail_title(title.into());
                    }
                    _ => w.set_detail_title(format!("{title}  (could not load details)").into()),
                });
            });
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        let islot = install_slot.clone();
        w.on_browse_download(move || {
            let Some(w) = weak.upgrade() else { return };
            let kind_i = w.get_browse_kind();
            let slugs: Vec<String> = w
                .get_browse_results()
                .iter()
                .filter(|r| r.selected)
                .map(|r| r.slug.to_string())
                .collect();
            if slugs.is_empty() {
                w.set_browse_status("nothing selected".into());
                return;
            }
            // The ticks stayed on after the press, so pressing "install selected" a second
            // time sent the pack that was already on its way again and left a duplicate
            // instance behind (essential-sodium and essential-sodium-2 from one tick).
            // What is installing lives on the activity page now, so clear the sheet here.
            if let Some(m) = w
                .get_browse_results()
                .as_any()
                .downcast_ref::<VecModel<BrowseRow>>()
            {
                for i in 0..m.row_count() {
                    if let Some(mut row) = m.iter().nth(i) {
                        if row.selected {
                            row.selected = false;
                            m.set_row_data(i, row);
                        }
                    }
                }
                w.set_browse_any(false);
            }
            if kind_i == 3 {
                // Modpacks become NEW instances through the pack-install command. One row per
                // pack, all of them at once and in the order they will run: the queue is what the
                // page shows, so a batch of six is six rows, each naming the pack it waits behind,
                // and a failure names the pack it belongs to instead of hiding inside "6 packs".
                for slug in &slugs {
                    let argv = if slug.starts_with("ftb:") {
                        vec!["import".to_string(), slug.clone()]
                    } else {
                        vec!["mods".to_string(), "pack-install".to_string(), slug.clone()]
                    };
                    let _ = start_job(
                        &w,
                        &islot,
                        &layout,
                        JobSpec {
                            argv,
                            sheet: Sheet::Browse,
                            name: slug.clone(),
                            creates_instance: true,
                        },
                    );
                }
                return;
            }
            let id = cur.borrow().clone();
            if id.is_empty() {
                return;
            }
            let exe = match std::env::current_exe() {
                Ok(e) => e,
                Err(_) => return,
            };
            let root = layout.root().to_path_buf();
            let kind = kind_name(kind_i).to_string();
            let n = slugs.len();
            let head = if n == 1 {
                slugs[0].clone()
            } else {
                format!("{n} {kind}s")
            };
            let weak2 = w.as_weak();
            w.set_browse_status(format!("downloading {n}...").into());
            // A mod download lands in an instance that already exists, so it gets the same row and
            // the same cancel as a pack install. The row names the instance, and cancel keeps it.
            // The row names the instance and what is going into it; the cancel note names the
            // instance alone, because that is the thing that stays.
            let row = format!("{id} · {head}");
            let start = format!("downloading {head}");
            let iid = imp_add(
                &islot,
                Install {
                    id: next_import_id(),
                    state: "installing".to_string(),
                    name: row.clone(),
                    pid: 0,
                    started: std::time::Instant::now(),
                    before: std::collections::BTreeSet::new(),
                    creates_instance: false,
                    owned: None,
                    detail: start.clone(),
                    spec: Some(JobSpec {
                        argv: {
                            let mut a = vec!["mods".to_string(), "add".to_string(), id.clone()];
                            a.push("--kind".to_string());
                            a.push(kind.clone());
                            a.extend(slugs.iter().cloned());
                            a
                        },
                        sheet: Sheet::Mods,
                        name: row.clone(),
                        creates_instance: false,
                    }),
                },
            );
            sync_imp_rows(&w, &islot);
            let slot = islot.clone();
            let lay = (*layout).clone();
            std::thread::spawn(move || {
                let weak3 = weak2.clone();
                let id2 = id.clone();
                let lay2 = lay.clone();
                let mut cmd =
                    kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
                cmd.arg("--data-dir")
                    .arg(&root)
                    .arg("mods")
                    .arg("add")
                    .arg(&id)
                    .arg("--kind")
                    .arg(&kind)
                    .args(&slugs);
                let msg = stream_mods(weak2, head, cmd, slot, iid, lay);
                let landed = !msg.starts_with("failed") && !msg.starts_with("cancelled");
                let shown = if msg.starts_with("failed") {
                    msg
                } else {
                    format!("done: {msg}")
                };
                let _ = weak3.upgrade_in_event_loop(move |w| {
                    w.set_browse_status(shown.into());
                    // The jar is in the folder the moment the command exits, so the tab is
                    // rebuilt here instead of on the next visit: otherwise a person who installs
                    // a mod sees the list unchanged and the count still short, and concludes it
                    // did not land.
                    if landed {
                        let filter = w.get_d_mod_filter().to_string();
                        detail_with(&w, &lay2, &id2, filter);
                    }
                });
            });
        });
    }

    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        let islot = install_slot.clone();
        w.on_import_zip(move || {
            let Some(w) = weak.upgrade() else { return };
            // Native picker without a new dependency: zenity or kdialog when present.
            let picked = ["zenity", "kdialog"].iter().find_map(|p| {
                let out = kokomc_core::platform::with_no_window(std::process::Command::new(p))
                    .args(if *p == "zenity" {
                        vec!["--file-selection", "--title=import a zip, mrpack or jar"]
                    } else {
                        vec!["--getopenfilename", ".", "*.zip *.mrpack *.jar"]
                    })
                    .output()
                    .ok()?;
                if out.status.success() {
                    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if s.is_empty() {
                        None
                    } else {
                        Some(s)
                    }
                } else {
                    None
                }
            });
            let Some(path) = picked else {
                // No picker on this machine. Asking for a path in the tab beats sending someone
                // to a terminal, and it is the only way an import starts on a box without zenity.
                w.set_mods_path_open(true);
                toast(&w, "no file picker here; type the path in the box");
                return;
            };
            let id = cur.borrow().clone();
            let root = layout.root().to_path_buf();
            import_from_mods_tab(w.as_weak(), root, id, path, islot.clone());
        });
    }
    {
        let weak_f = w.as_weak();
        let layout_f = layout.clone();
        let cur_f = cur_for_save.clone();
        w.on_mods_filter_changed(move |t| {
            let Some(w) = weak_f.upgrade() else { return };
            let id = cur_f.borrow().clone();
            if id.is_empty() {
                return;
            }
            detail_with(&w, &layout_f, &id, t.to_string());
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let cur = cur_for_save.clone();
        let islot = install_slot.clone();
        w.on_import_path(move |path| {
            let Some(w) = weak.upgrade() else { return };
            let p = path.trim().to_string();
            if p.is_empty() {
                return;
            }
            let id = cur.borrow().clone();
            let root = layout.root().to_path_buf();
            import_from_mods_tab(w.as_weak(), root, id, p, islot.clone());
        });
    }
    let launch_pid = Rc::new(std::cell::Cell::new(0u32));
    let user_stopped = Rc::new(std::cell::Cell::new(false));
    // Whether the launch ever got as far as starting the game: a launch stopped while it was
    // still fetching files has no play time to report.
    let game_started = Rc::new(std::cell::Cell::new(false));
    {
        let pid = launch_pid.clone();
        let weak = w.as_weak();
        {
            let weak = w.as_weak();
            let layout = layout.clone();
            let queue = queue.clone();
            let preparing = preparing.clone();
            let pid = launch_pid.clone();
            w.on_cancel_queued(move |id| {
                let Some(w) = weak.upgrade() else { return };
                let id_s = id.to_string();
                // A request that is already fetching has a process of its own to end; leaving it
                // running would fetch files for a launch that is never going to start.
                let fetching = preparing.borrow().as_ref().is_some_and(|p| p.id == id_s);
                if fetching {
                    let stopped = preparing.borrow_mut().take();
                    if let Some(p) = stopped {
                        let _ = stop_process(p.pid);
                    }
                }
                let before = queue.borrow().len();
                queue.borrow_mut().retain(|x| x.as_str() != id_s);
                let gone = before > queue.borrow().len();
                refresh_queue(&w, &layout, &queue, &preparing);
                if gone {
                    toast(&w, &format!("cancelled {id}"));
                }
                // The next one in line can start fetching now.
                start_prepare(&w, &layout, &queue, &preparing, pid.get());
            });
        }
        let weak_i = w.as_weak();
        let layout_i = layout.clone();
        let slot = install_slot.clone();
        {
            let weak_i = w.as_weak();
            let slot = install_slot.clone();
            let layout = (*layout).clone();
            w.on_retry_import(move |id| {
                let Some(w) = weak_i.upgrade() else { return };
                retry_import(&w, &slot, &layout, id as u64);
            });
        }
        w.on_cancel_import(move |id| {
            let Some(w) = weak_i.upgrade() else { return };
            let id = id as u64;
            // This import leaves the list before anything is stopped. The importer exit path
            // clears it as soon as the child it killed goes away and used to win that race: the
            // row vanished, the cleanup below never ran, and a half-built instance was left
            // sitting in the list. Taking it out here makes this handler its only owner.
            let taken = {
                let mut g = lock_installs(&slot);
                let pos = g.iter().position(|i| i.id == id);
                pos.map(|p| g.remove(p))
            };
            let Some(i) = taken else {
                return;
            };
            // A queued import has no process and no folder of its own yet: cancelling it removes
            // the row and nothing else, and it never starts.
            if i.state == "queued" {
                sync_imp_rows(&w, &slot);
                toast(
                    &w,
                    &format!(
                        "cancelled {} before it started; nothing was downloaded",
                        i.name
                    ),
                );
                return;
            }
            // Nothing is measured or removed while something may still be writing into it, and a
            // stop that did not happen is not reported as one: the row stays and the folder is
            // left alone.
            if i.pid == 0 || !stop_process(i.pid) {
                lock_installs(&slot).push(i.clone());
                sync_imp_rows(&w, &slot);
                toast(
                    &w,
                    &format!("could not stop {}; it is still running", i.name),
                );
                return;
            }
            let took = fmt_duration(i.started.elapsed().as_secs());
            let note = cancel_import_note(&i, &layout_i, &took);
            sync_imp_rows(&w, &slot);
            set_instance_list(&w, &layout_i);
            w.invoke_refresh_total();
            toast(&w, &note);
        });
        w.on_pause_resume(move || {
            let n = pid.get();
            let Some(w) = weak.upgrade() else { return };
            if n == 0 {
                return;
            }
            // Pause is SIGSTOP on the launch process, which holds the downloads
            // (only offered while files download; the game itself is never paused).
            #[cfg(unix)]
            {
                let pausing = !w.get_dl_paused();
                let sig = if pausing { "-STOP" } else { "-CONT" };
                match std::process::Command::new("kill")
                    .arg(sig)
                    .arg(n.to_string())
                    .status()
                {
                    Ok(s) if s.success() => {
                        w.set_dl_paused(pausing);
                        toast(
                            &w,
                            if pausing {
                                "download paused"
                            } else {
                                "download resumed"
                            },
                        );
                    }
                    _ => toast(&w, "could not pause the download"),
                }
            }
            #[cfg(not(unix))]
            toast(&w, "pause is not available on Windows");
        });
    }
    {
        let pid = launch_pid.clone();
        let stopped = user_stopped.clone();
        let weak = w.as_weak();
        w.on_stop_game(move || {
            let n = pid.get();
            let Some(w) = weak.upgrade() else { return };
            if n == 0 {
                return;
            }
            // The launch process handles Ctrl+C by stopping the game cleanly.
            // Windows has no console signal to send, so the whole tree is ended.
            #[cfg(unix)]
            let res = std::process::Command::new("kill")
                .arg("-INT")
                .arg(n.to_string())
                .status();
            #[cfg(not(unix))]
            let res = kokomc_core::platform::with_no_window(std::process::Command::new("taskkill"))
                .args(["/PID", &n.to_string(), "/T", "/F"])
                .status();
            // A paused (SIGSTOP) process would hold the interrupt until it runs again.
            #[cfg(unix)]
            let _ = std::process::Command::new("kill")
                .arg("-CONT")
                .arg(n.to_string())
                .status();
            w.set_dl_paused(false);
            match res {
                Ok(s) if s.success() => {
                    stopped.set(true);
                    // A launch that is still downloading is not a game to stop: say what is
                    // happening, and that the files already fetched are kept.
                    if w.get_dl_active() {
                        w.set_launch_stage("cancelling".into());
                        toast(&w, "cancelling the launch; downloaded files are kept")
                    } else {
                        toast(&w, "stopping the game")
                    }
                }
                _ => toast(&w, "could not stop the game"),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let presence = presence.clone();
        let launch_pid = launch_pid.clone();
        let user_stopped = user_stopped.clone();
        let queue = queue.clone();
        let preparing = preparing.clone();
        let game_started = game_started.clone();
        w.on_play(move |id| {
            let Some(w) = weak.upgrade() else { return };
            // One game at a time: a double click or a second card must not spawn a second copy.
            // A second request is not refused, it waits its turn: the panel shows it, and it
            // starts on its own when the slot frees.
            // The game that is already running is not a request to start it a second time.
            if !w.get_running_id().is_empty() && id.as_str() == w.get_running_id().as_str() {
                return toast(&w, &format!("{id} is already running"));
            }
            if !w.get_running_id().is_empty() {
                let id_s = id.to_string();
                {
                    let mut q = queue.borrow_mut();
                    if q.iter().any(|x| x == &id_s) {
                        drop(q);
                        return toast(&w, &format!("{id} is already waiting"));
                    }
                    q.push(id_s);
                }
                refresh_queue(&w, &layout, &queue, &preparing);
                // The files the next launch needs do not need the game slot, so the head of the
                // line starts fetching them now, beside the game that is open.
                start_prepare(&w, &layout, &queue, &preparing, launch_pid.get());
                let fetching = preparing
                    .borrow()
                    .as_ref()
                    .is_some_and(|p| p.id == id.as_str());
                if fetching {
                    return toast(
                        &w,
                        &format!("queued {id}: fetching its files beside the game; it starts when the game stops"),
                    );
                }
                let waiting = queue.borrow().len();
                return toast(
                    &w,
                    &format!("queued {id}: it starts when the current game stops, {waiting} waiting"),
                );
            }
            // An instance on a version the list does not carry cannot start at all, whatever the
            // account or the files say, so the page says so here - before the launch prepares
            // anything, and in the same words the new-instance sheet uses.
            if let Ok(inst) = Instance::load(&layout.instances().join(id.as_str())) {
                if inst.config.edition != kokomc_core::instance::Edition::Bedrock
                    && cached_has_version(&layout.cache(), &inst.config.mc_version) == Some(false)
                {
                    w.set_d_dl(
                        version_missing_page_note(
                            &format!("{id} did not start"),
                            &inst.config.mc_version,
                            "press play again",
                        )
                        .into(),
                    );
                    return;
                }
            }
            {
                let s = Settings::load(&layout.settings_file()).unwrap_or_default();
                let mut slot = presence.borrow_mut();
                if slot.is_none() && s.discord_presence && !s.discord_app_id.trim().is_empty() {
                    *slot = Some(crate::presence::spawn());
                }
                if s.discord_presence {
                    if let Some(tx) = slot.as_ref() {
                        let _ = tx.send(crate::presence::Cmd::Start {
                            app_id: s.discord_app_id.clone(),
                            instance: id.to_string(),
                        });
                    }
                }
            }
            // A Bedrock instance with no imported game cannot start: send the user to the page
            // that imports one instead of spawning a launch that can only fail.
            if let Ok(inst) = Instance::load(&layout.instances().join(id.as_str())) {
                if inst.config.edition == kokomc_core::instance::Edition::Bedrock {
                    let builds = kokomc_core::bedrock::list_games(layout.root());
                    if !bedrock_can_play(&builds, &inst.config.bedrock_game) {
                        toast(&w, "no game files yet: import your Bedrock APK first");
                        w.set_page(6);
                        return;
                    }
                    // Game files are no use without the client they run on: the backend is a
                    // download of its own, and a first launch should say so up front.
                    if kokomc_core::bedrock::detect(layout.root()).is_none() {
                        toast(&w, "the bedrock backend is not set up yet: download it on the bedrock page");
                        w.set_page(6);
                        return;
                    }
                }
            }
            let exe = match std::env::current_exe() {
                Ok(e) => e,
                Err(e) => return toast_fault(&w, "could not start the game", &e),
            };
            let child = kokomc_core::platform::with_no_window(std::process::Command::new(exe))
                .arg("--data-dir")
                .arg(layout.root())
                .arg("launch")
                .arg(id.as_str())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::piped())
                .spawn();
            match child {
                Ok(mut c) => {
                    // Stream the CLI's download progress into the activity row, and keep a
                    // short tail of its other messages so a failed launch can say why.
                    let (ptx, prx) = std::sync::mpsc::channel::<String>();
                    let err_tail =
                        std::sync::Arc::new(std::sync::Mutex::new(std::collections::VecDeque::<
                            String,
                        >::new(
                        )));
                    let reader = c.stderr.take().map(|err| {
                        let err_tail2 = err_tail.clone();
                        std::thread::spawn(move || {
                            use std::io::BufRead;
                            for line in std::io::BufReader::new(err).lines() {
                                let Ok(line) = line else { break };
                                if !line.starts_with("downloaded ") {
                                    if let Ok(mut t) = err_tail2.lock() {
                                        if t.len() == 6 {
                                            t.pop_front();
                                        }
                                        t.push_back(line.clone());
                                    }
                                }
                                if line.starts_with("downloaded ") {
                                    let _ = ptx.send(line);
                                } else if line.starts_with("Java ") {
                                    let _ = ptx.send("starting the game".to_string());
                                }
                            }
                        })
                    });
                    w.set_running_id(id.clone());
                    RUNNING_NOW.with(|c| *c.borrow_mut() = id.to_string());
                    // With a game up, the next request in line can fetch its files beside it.
                    start_prepare(&w, &layout, &queue, &preparing, launch_pid.get());
                    // Before the first progress line there is still a download to do, so the card
                    // says something rather than nothing.
                    w.set_launch_stage("preparing".into());
                    w.set_launch_counts(SharedString::new());
                    w.set_launch_file(SharedString::new());
                    w.set_last_launch(row_name(&layout, id.as_str()).into());
                    let started_at_note = clock_now();
                    w.set_last_note(format!("running since {started_at_note}").as_str().into());
                    kokomc_core::lastlaunch::LastLaunch::record(
                        layout.root(),
                        &id,
                        "running",
                        &started_at_note,
                    );
                    launch_pid.set(c.id());
                    user_stopped.set(false);
                    game_started.set(false);
                    let model = w.get_activity();
                    if let Some(m) = model.as_any().downcast_ref::<VecModel<Row>>() {
                        m.insert(
                            0,
                            Row {
                                a: row_name(&layout, id.as_str()).into(),
                                b: "running".into(),
                                c: SharedString::new(),
                                icon: slint::Image::default(),
                                file: "".into(),
                            },
                        );
                    }
                    let weak = w.as_weak();
                    let presence_tx = presence.borrow().clone();
                    let (tx, rx) = std::sync::mpsc::channel();
                    let note_name = id.to_string();
                    let queue2 = queue.clone();
                    let preparing2 = preparing.clone();
                    let layout3 = layout.clone();
                    std::thread::spawn(move || {
                        let status = c.wait().ok();
                        // The CLI can exit before its last stderr line is read. Wait for the reader
                        // to finish so a launch that fails at once keeps the reason it gave.
                        if let Some(reader) = reader {
                            let _ = reader.join();
                        }
                        let ok = status.as_ref().map(|s| s.success()).unwrap_or(false);
                        let cli_note = err_tail
                            .lock()
                            .map(|t| t.iter().cloned().collect::<Vec<_>>().join("\n"))
                            .unwrap_or_default();
                        // Desktop notice for a crash with an exit code. A signal kill
                        // (no code) is usually the user pressing stop, so it stays quiet.
                        // A launch the CLI explained itself is shown in the window instead:
                        // a "see the logs tab" notice would point at a log that does not exist.
                        let explained = cli_note.lines().any(|l| l.starts_with("error:"));
                        if let Some(code) = status
                            .as_ref()
                            .and_then(|s| s.code())
                            .filter(|_| !explained)
                        {
                            if let Some((t, b)) =
                                kokomc_core::notify::game_ended(&note_name, Some(code))
                            {
                                let _ = kokomc_core::notify::send(&t, &b);
                            }
                        }
                        if let Some(p) = &presence_tx {
                            let _ = p.send(crate::presence::Cmd::Stop);
                        }
                        let _ = tx.send((ok, cli_note));
                    });
                    let timer = Rc::new(slint::Timer::default());
                    let t2 = timer.clone();
                    let layout2 = layout.clone();
                    let id2 = id.clone();
                    let eta2 = Rc::new(std::cell::RefCell::new(Eta::new()));
                    let launch_pid2 = launch_pid.clone();
                    let stopped2 = user_stopped.clone();
                    let game_started2 = game_started.clone();
                    let started_at = std::time::Instant::now();
                    timer.start(
                        slint::TimerMode::Repeated,
                        std::time::Duration::from_millis(500),
                        move || {
                            // Drain progress lines into the launch row's detail column.
                            let mut progressed = false;
                            while let Ok(p) = prx.try_recv() {
                                progressed = true;
                                if let Some(w) = weak.upgrade() {
                                    #[cfg(unix)]
                                    if p.starts_with("downloaded ") {
                                        w.set_dl_active(true);
                                    } else if p == "starting the game" {
                                        game_started2.set(true);
                                        w.set_dl_active(false);
                                        w.set_dl_paused(false);
                                    }
                                    if let Some(stage) = stage_for_line(&p) {
                                        w.set_launch_stage(stage.into());
                                    }
                                    if let Some(f) = progress_fraction(&p) {
                                        w.set_launch_frac(f);
                                    }
                                    // How long the fetch has left, in the page's header line. It
                                    // is a sentence there rather than a column in the row, so it
                                    // cannot take width from a row's name, counts or buttons.
                                    let said = eta2
                                        .borrow_mut()
                                        .feed(&p, std::time::Instant::now());
                                    if let Some(text) = said {
                                        w.set_dl_eta(text.as_str().into());
                                    }
                                    if let Some(m) =
                                        w.get_activity().as_any().downcast_ref::<VecModel<Row>>()
                                    {
                                        // What each column of a launch row is for: the label,
                                        // then the run's state (the middle column says "running"
                                        // and drives the bar under the row), then what it is
                                        // doing. The launch's session id is not on the row at
                                        // all; it stays in the launch log and the crash report,
                                        // where a bug report can still get it.
                                        //
                                        // The file goes after the counts, and only when it reads
                                        // as a name. Most of a Minecraft install is stored under
                                        // hashes - every asset object is named by its hash - and
                                        // "objects/5b/5b1675279bbc245fc6bbb705de8ea09fb3f32" tells
                                        // a person nothing, so those lines keep the counts.
                                        let (counts, file) = match p.split_once(" | ") {
                                            Some((c, f)) => (c.to_string(), f.to_string()),
                                            None => (p.clone(), String::new()),
                                        };
                                        // The mods tab reads these for the instance it shows, so
                                        // a launch started anywhere is not invisible there. A line
                                        // that only names a stage ("starting the game") carries no
                                        // counts, and writing it here printed the stage twice.
                                        if progress_fraction(&p).is_some() {
                                            w.set_launch_counts(counts.clone().into());
                                            w.set_launch_file(
                                                file_label(&file).unwrap_or_default().into(),
                                            );
                                        }
                                        let counts = compact_counts(&counts);
                                        let shown = match file_label(&file) {
                                            Some(name) => format!("{counts} · {name}"),
                                            None => counts,
                                        };
                                        let want = row_name(&layout2, id2.as_str());
                                        for i in 0..m.row_count() {
                                            if let Some(mut r) = m.row_data(i) {
                                                if r.a == want {
                                                    r.c = shown.into();
                                                    m.set_row_data(i, r);
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            let _ = progressed;
                            if let Ok((ok, cli_note)) = rx.try_recv() {
                                let was_stopped = stopped2.get();
                                let ok = ok || was_stopped;
                                launch_pid2.set(0);
                                if let Some(w) = weak.upgrade() {
                                    w.set_running_id(SharedString::new());
                                    RUNNING_NOW.with(|c| c.borrow_mut().clear());
                                    w.set_launch_stage(SharedString::new());
                                    w.set_dl_active(false);
                                    w.set_dl_paused(false);
                                    w.set_launch_frac(0.0);
                                    w.set_launch_counts(SharedString::new());
                                    w.set_launch_file(SharedString::new());
                                    // The launch is over, so there is nothing left to estimate.
                                    w.set_dl_eta(SharedString::new());
                                    let outcome = if was_stopped {
                                        "stopped".to_string()
                                    } else if ok {
                                        "finished".to_string()
                                    } else {
                                        "crashed".to_string()
                                    };
                                    let ended_at_note = clock_now();
                                    w.set_last_note(
                                        format!("{outcome} at {ended_at_note}").as_str().into(),
                                    );
                                    kokomc_core::lastlaunch::LastLaunch::record(
                                        layout2.root(),
                                        &id2,
                                        &outcome,
                                        &ended_at_note,
                                    );
                                    // The launch wrote its play time as it ended, so the page has
                                    // to be rebuilt from the files now: without this the row kept
                                    // saying "playing now" and the header kept the count it had
                                    // before the session.
                                    w.invoke_refresh_total();
                                    set_instance_list(&w, &layout2);
                                    if !ok {
                                        crash_report(&w, &layout2, &id2, &cli_note);
                                    }
                                    if let Some(m) =
                                        w.get_activity().as_any().downcast_ref::<VecModel<Row>>()
                                    {
                                        if m.row_count() > 0 {
                                            let mut r = m.row_data(0).unwrap_or_default();
                                            r.b = if was_stopped {
                                                "stopped".into()
                                            } else if ok {
                                                "finished".into()
                                            } else {
                                                "crashed".into()
                                            };
                                            let took = fmt_duration(started_at.elapsed().as_secs());
                                            r.c = end_note(
                                                ok,
                                                was_stopped,
                                                game_started2.get(),
                                                &cli_note,
                                                &took,
                                            )
                                            .into();
                                            m.set_row_data(0, r);
                                        }
                                    }
                                }
                                t2.stop();
                                // The slot is free. The next request in line starts now, through
                                // the same path a press takes, so a queued launch is not a
                                // second implementation of launching.
                                match after_game_ends(&queue2.borrow(), preparing2.borrow().as_ref()) {
                                    Next::Start(next) => {
                                        if preparing2
                                            .borrow()
                                            .as_ref()
                                            .is_some_and(|p| p.id == next)
                                        {
                                            preparing2.borrow_mut().take();
                                        }
                                        queue2.borrow_mut().retain(|x| x != &next);
                                        refresh_queue(&w, &layout3, &queue2, &preparing2);
                                        w.invoke_play(next.into());
                                    }
                                    Next::WaitForFiles(_) => {
                                        // Its own fetch is what starts it, once the files are in.
                                        refresh_queue(&w, &layout3, &queue2, &preparing2);
                                    }
                                    Next::Nothing => {
                                        refresh_queue(&w, &layout3, &queue2, &preparing2);
                                    }
                                }
                            }
                        },
                    );
                    std::mem::forget(timer);
                }
                Err(e) => toast_fault(&w, "could not start", &e),
            }
        });
    }
    {
        let layout = layout.clone();
        let weak = w.as_weak();
        w.on_setting_changed(move |key, value| {
            let path = layout.settings_file();
            let mut s = Settings::load(&path).unwrap_or_default();
            match key.as_str() {
                "check_launcher_updates" => s.check_launcher_updates = value,
                "auto_update_koko" => s.auto_update_koko = value,
                "update_beta" => s.update_channel = if value { "beta" } else { "stable" }.into(),
                "reduce_motion" => {
                    s.reduce_motion = value;
                    if let Some(w) = weak.upgrade() {
                        w.set_no_splash(value);
                    }
                }
                "offline_mode" => s.offline_mode = value,
                "discord_presence" => s.discord_presence = value,
                _ => return,
            }
            let _ = s.save(&path);
        });
    }
    {
        let layout = layout.clone();
        let weak = w.as_weak();
        w.on_setting_str_changed(move |key, value| {
            let Some(w) = weak.upgrade() else { return };
            let path = layout.settings_file();
            let mut s = Settings::load(&path).unwrap_or_default();
            let before = s.clone();
            match key.as_str() {
                "jvm_preset" => s.jvm_preset = value.to_string(),
                "on_game_launch" => s.on_game_launch = value.to_string(),
                "discord_app_id" => s.discord_app_id = value.to_string(),
                "curseforge_api_key" => s.curseforge_api_key = value.trim().to_string(),
                "ms_client_id" => s.ms_client_id = value.trim().to_string(),
                "theme" => {
                    s.theme = if value == "light" {
                        "light".into()
                    } else {
                        "dark".into()
                    }
                }
                _ => return,
            }
            let _ = s.save(&path);
            // The save buttons on this page had no answer at all: a person pressed save
            // and the window said nothing, so a save could not be told from a press that
            // missed. Same wording as the version field save.
            toast(
                &w,
                if s == before {
                    "nothing changed"
                } else {
                    "saved"
                },
            );
        });
    }
    {
        let layout = layout.clone();
        let weak = w.as_weak();
        w.on_setting_num_changed(move |key, value| {
            let Some(w) = weak.upgrade() else { return };
            let path = layout.settings_file();
            let mut s = Settings::load(&path).unwrap_or_default();
            let before = s.clone();
            let (handled, note) = num_setting_apply(key.as_str(), value, &mut s);
            if !handled {
                return;
            }
            let _ = s.save(&path);
            // The box shows what was saved, not what was typed: a row left reading 0 while
            // downloads run at 1 is the page telling the person something the app does not do.
            w.set_def_min_mem(s.default_min_mem_mb.to_string().into());
            w.set_def_max_mem(s.default_max_mem_mb.to_string().into());
            w.set_dl_concurrency(s.download_concurrency.to_string().into());
            let line = match note {
                Some(t) => t,
                None if s == before => "nothing changed".to_string(),
                None => "saved".to_string(),
            };
            toast(&w, line.as_str());
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let accts = accts.clone();
        let armed: Rc<Arm> = Rc::new(Arm::default());
        w.on_remove_account(move |uuid| {
            let Some(w) = weak.upgrade() else { return };
            let uuid = uuid.to_string();
            let name = w
                .get_accounts()
                .iter()
                .find(|r| r.uuid.as_str() == uuid)
                .map(|r| r.name.to_string())
                .unwrap_or_default();
            // a Microsoft account loses its saved sign-in here, so ask twice
            if !(w.get_acc_del().as_str() == uuid && armed.ready(&uuid)) {
                armed.arm(&uuid);
                w.set_acc_del(uuid.as_str().into());
                return;
            }
            armed.clear();
            w.set_acc_del("".into());
            let path = layout.accounts_file();
            let res = Accounts::load(&path).and_then(|mut a| {
                let removed = a.remove(uuid.as_str(), &kokomc_core::platform::Keychain)?;
                a.save(&path)?;
                Ok(removed)
            });
            match res {
                Ok(removed) => {
                    accts.set_vec(account_rows(&layout));
                    // the footer names the account, and it is read from the same list: leaving it
                    // alone here left "account: no account" on screen until the next launch.
                    set_instance_list(&w, &layout);
                    let head = if name.is_empty() {
                        "account removed".to_string()
                    } else {
                        format!("removed the account {name}")
                    };
                    // removing the account in use moves the launch to another one, or to none;
                    // the toast has to say which, or the switch happens where nobody sees it.
                    // With nothing left, it points at the add control sitting below the list.
                    let said = match removed.launches_now() {
                        Some(tail) => format!("{head}; {tail}"),
                        None if removed.left_nothing() => {
                            format!("{head}; no account is left, add one below before launching")
                        }
                        None => head,
                    };
                    toast(&w, &said);
                }
                Err(e) => toast_fault(&w, "could not remove the account", &e),
            }
        });
    }
    {
        // one sign-in at a time; the child lives in a slot so the cancel button can stop it
        let login_slot: std::sync::Arc<std::sync::Mutex<Option<std::process::Child>>> =
            std::sync::Arc::new(std::sync::Mutex::new(None));
        let login_cancelled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        {
            let weak = w.as_weak();
            let layout = layout.clone();
            let slot = login_slot.clone();
            let cancelled = login_cancelled.clone();
            w.on_login_microsoft(move || {
                let Some(w) = weak.upgrade() else { return };
                if w.get_login_busy() {
                    return;
                }
                // Offline mode is the whole reason the sign-in is not started, and saying so is
                // better than letting Microsoft's own error explain it.
                if let Some(why) = net_refusal(&layout, NetPurpose::SignIn) {
                    w.set_login_status(why.into());
                    return;
                }
                let root = layout.root().to_path_buf();
                let weak = w.as_weak();
                let slot = slot.clone();
                let cancelled = cancelled.clone();
                cancelled.store(false, std::sync::atomic::Ordering::SeqCst);
                w.set_login_busy(true);
                w.set_login_code("".into());
                w.set_login_url("".into());
                w.set_login_status("asking Microsoft for a code...".into());
                std::thread::spawn(move || {
                    let accounts_before = account_rows(&Layout::new(root.clone())).len();
                    let exe = match std::env::current_exe() {
                        Ok(exe) => exe,
                        Err(e) => {
                            let msg = fault_line("could not start the sign-in", &e);
                            let _ = weak.upgrade_in_event_loop(move |w| {
                                w.set_login_status(msg.into());
                                w.set_login_busy(false);
                            });
                            return;
                        }
                    };
                    let mut cmd =
                        kokomc_core::platform::with_no_window(std::process::Command::new(&exe));
                    cmd.arg("--data-dir")
                        .arg(&root)
                        .arg("login")
                        .stdin(std::process::Stdio::null())
                        .stdout(std::process::Stdio::piped())
                        .stderr(std::process::Stdio::piped());
                    let mut child = match cmd.spawn() {
                        Ok(c) => c,
                        Err(e) => {
                            let msg = fault_line("could not start the sign-in", &e);
                            let _ = weak.upgrade_in_event_loop(move |w| {
                                w.set_login_status(msg.into());
                                w.set_login_busy(false);
                            });
                            return;
                        }
                    };
                    let err = child.stderr.take();
                    let out = child.stdout.take();
                    let err_t = std::thread::spawn(move || {
                        use std::io::Read;
                        let mut s = String::new();
                        if let Some(mut e) = err {
                            let _ = e.read_to_string(&mut s);
                        }
                        s
                    });
                    if let Ok(mut g) = slot.lock() {
                        *g = Some(child);
                    }
                    use std::io::BufRead;
                    let mut last = String::new();
                    if let Some(out) = out {
                        for line in std::io::BufReader::new(out).lines() {
                            let Ok(line) = line else { break };
                            last = line.clone();
                            match login_line(&line) {
                                LoginLine::Url(u) => {
                                    let _ = weak
                                        .upgrade_in_event_loop(move |w| w.set_login_url(u.into()));
                                }
                                LoginLine::Code(c) => {
                                    let _ = weak
                                        .upgrade_in_event_loop(move |w| w.set_login_code(c.into()));
                                }
                                LoginLine::Other(t) => {
                                    let _ = weak.upgrade_in_event_loop(move |w| {
                                        w.set_login_status(t.into())
                                    });
                                }
                            }
                        }
                    }
                    // reap without holding the lock, so a cancel can still kill the child
                    let mut ok = false;
                    loop {
                        let mut done = false;
                        match slot.lock() {
                            Ok(mut g) => match g.as_mut() {
                                Some(c) => match c.try_wait() {
                                    Ok(Some(status)) => {
                                        ok = status.success();
                                        let _ = g.take();
                                        done = true;
                                    }
                                    Ok(None) => {}
                                    Err(_) => {
                                        let _ = g.take();
                                        done = true;
                                    }
                                },
                                None => done = true,
                            },
                            Err(_) => done = true,
                        }
                        if done {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(120));
                    }
                    if cancelled.load(std::sync::atomic::Ordering::SeqCst) {
                        return;
                    }
                    let errtxt = err_t.join().unwrap_or_default();
                    let e = errtxt.lines().last().unwrap_or("").trim();
                    let e = e.strip_prefix("error: ").unwrap_or(e).to_string();
                    let why = if e.is_empty() { last.clone() } else { e };
                    let accounts_after = account_rows(&Layout::new(root.clone())).len();
                    let msg = login_message(ok, &last, &why, accounts_before, accounts_after);
                    let landed = ok && accounts_after > accounts_before;
                    let _ = weak.upgrade_in_event_loop(move |w| {
                        w.set_login_status(msg.into());
                        w.set_login_code("".into());
                        w.set_login_url("".into());
                        w.set_login_busy(false);
                        // rebuild the layout here: it is not Send, the path is
                        if let Some(m) = w
                            .get_accounts()
                            .as_any()
                            .downcast_ref::<VecModel<AccountRow>>()
                        {
                            m.set_vec(account_rows(&Layout::new(root)));
                        }
                        if landed {
                            toast(&w, "signed in");
                        } else if ok {
                            toast(&w, "the sign-in finished but no account was added");
                        }
                    });
                });
            });
        }
        {
            let weak = w.as_weak();
            let slot = login_slot.clone();
            let cancelled = login_cancelled.clone();
            w.on_cancel_login(move || {
                cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
                if let Ok(mut g) = slot.lock() {
                    if let Some(mut c) = g.take() {
                        let _ = c.kill();
                        let _ = c.wait();
                    }
                }
                if let Some(w) = weak.upgrade() {
                    w.set_login_status("sign-in cancelled".into());
                    w.set_login_code("".into());
                    w.set_login_url("".into());
                    w.set_login_busy(false);
                }
            });
        }
    }
    {
        let weak = w.as_weak();
        let layout_u = layout.clone();
        w.on_check_update_now(move || {
            let Some(win) = weak.upgrade() else { return };
            if let Some(why) = net_refusal(&layout_u, NetPurpose::UpdateCheck) {
                win.set_update_text(why.into());
                win.set_update_detail("".into());
                return;
            }
            win.set_update_text("checking...".into());
            let weak = weak.clone();
            let us = Settings::load(&layout_u.settings_file()).unwrap_or_default();
            let rules = us.net_rules();
            let ch = us.update_channel;
            std::thread::spawn(move || {
                let (text, detail, tag, url) = check_text(&ch, rules);
                let _ = weak.upgrade_in_event_loop(move |w| {
                    w.set_update_text(text.into());
                    w.set_update_detail(detail.into());
                    if !tag.is_empty() {
                        w.set_update_tag(tag.into());
                        w.set_update_url(url.into());
                        w.set_update_open(true);
                    }
                });
            });
        });
    }
    w.set_can_self_update(self_update_possible());
    {
        let weak = w.as_weak();
        let layout_u = layout.clone();
        w.on_apply_update(move || {
            // The sheet can be on screen from a check made before offline mode was switched on, so
            // the setting is read here, at the press, and not when the sheet was drawn.
            if let Some(why) = net_refusal(&layout_u, NetPurpose::UpdateCheck) {
                if let Some(w) = weak.upgrade() {
                    w.set_update_busy(false);
                    w.set_update_open(false);
                    w.set_update_text(why.into());
                    w.set_update_detail("".into());
                }
                return;
            }
            let weak = weak.clone();
            let us = Settings::load(&layout_u.settings_file()).unwrap_or_default();
            let rules = us.net_rules();
            let ch = us.update_channel;
            std::thread::spawn(move || {
                let msg = apply_text(&ch, rules);
                let _ = weak.upgrade_in_event_loop(move |w| {
                    w.set_update_busy(false);
                    w.set_update_open(false);
                    w.set_update_text(msg.clone().into());
                    toast(&w, &msg);
                });
            });
        });
    }
    Ok(w)
}

/// True when this program can replace itself: Linux, and the folder it lives in is writable
/// (not a package manager's folder, not an AppImage mount).
fn self_update_possible() -> bool {
    #[cfg(target_os = "linux")]
    {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let Some(dir) = exe.parent() else {
            return false;
        };
        let probe = dir.join(".kokomc-write-test");
        let ok = std::fs::write(&probe, b"").is_ok();
        let _ = std::fs::remove_file(&probe);
        ok && kokomc_core::update::binary_name().is_some()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

fn apply_text(channel: &str, rules: kokomc_core::settings::NetRules) -> String {
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return "could not start the update".into();
    };
    let dl = match kokomc_core::download::Downloader::new(1, "kokomc-gui", rules) {
        Ok(d) => d,
        Err(e) => return e.to_string(),
    };
    match rt.block_on(kokomc_core::update::apply(
        &dl,
        env!("KOKOMC_VERSION"),
        channel,
    )) {
        Ok(m) => m,
        Err(e) => e.to_string(),
    }
}

/// The game (or its launch) failed: read the newest log, run the crash patterns and show what
/// usually fixes it. Falls back to a plain message when no pattern matches.
/// A launch error is written for a terminal. When one of them reaches the window's dialog it says
/// the same thing in words a person can act on there: the accounts page holds both paths, and
/// nothing in the window asks anyone to type a command.
fn window_launch_note(msg: &str) -> String {
    let Some(rest) = msg.trim().strip_prefix(crate::launchcmd::NO_ACCOUNT_NOTE) else {
        return msg.to_string();
    };
    let mut out = String::from(
        "no account yet. Add one on the accounts page: sign in with Microsoft, or add a local profile to play without one.",
    );
    if let Some(proxy) = proxy_in(rest) {
        // The window has no field for this setting, so name the fact and what it means instead of
        // sending anyone to a page that cannot change it.
        out.push_str(&format!(
            "\n\nA proxy is set for downloads ({proxy}). If it is not running, nothing downloads."
        ));
    }
    out
}

/// The proxy address a launch note mentions, when it mentions one.
fn proxy_in(note: &str) -> Option<String> {
    let rest = note.split_once("a proxy is set: ")?.1;
    let url = rest.split(';').next()?.trim().trim_end_matches(')').trim();
    (!url.is_empty()).then(|| url.to_string())
}

fn crash_report(w: &AppWindow, layout: &Layout, id: &str, cli_note: &str) {
    // The CLI's own error (for example "no Bedrock game files yet") is more useful than a
    // generic "see the logs tab" when the game never started and there is no log.
    if let Some(msg) = cli_note
        .lines()
        .find(|l| l.starts_with("error:"))
        .map(|l| l.trim_start_matches("error:").trim().to_string())
    {
        w.set_crash_title("the game did not start".into());
        w.set_crash_has_log(false);
        w.set_crash_text(window_launch_note(&msg).into());
        w.set_crash_open(true);
        return;
    }
    let inst = Instance::load(&layout.instances().join(id));
    let has_log = inst
        .as_ref()
        .map(|i| !kokomc_core::logs::list_logs(i).is_empty())
        .unwrap_or(false);
    let text = inst
        .ok()
        .and_then(|i| {
            let logs = kokomc_core::logs::list_logs(&i);
            logs.first()
                .and_then(|l| kokomc_core::logs::read_log_tail(&l.path, 256_000, 2_000).ok())
        })
        .map(|log| {
            let findings = kokomc_core::crashes::analyze(&log);
            if findings.is_empty() {
                "The game exited with an error and no known crash pattern matched. The logs tab has the full log.".to_string()
            } else {
                findings
                    .iter()
                    .map(|f| format!("{}: {}", f.rule, f.fix))
                    .collect::<Vec<_>>()
                    .join("\n\n")
            }
        })
        .unwrap_or_else(|| {
            if has_log {
                "The game exited with an error. The logs tab has the full log.".to_string()
            } else {
                "The game did not start and nothing was written to a log. Check the accounts and java pages, then try again.".to_string()
            }
        });
    w.set_crash_title("the game stopped".into());
    w.set_crash_has_log(has_log);
    w.set_crash_text(text.into());
    w.set_crash_open(true);
}

/// Why the window must not reach the network for this purpose right now, or None when it may.
///
/// The settings page promises "offline mode (no network at all)", so every action that can reach
/// out asks here at the moment it is pressed rather than when the page was drawn: offline mode can
/// be switched on while a page or the update sheet is already open. Before this, the only caller of
/// `allows_network` in the whole tree was the command line's mod commands, and the window asked
/// nowhere, so the toggle was decorative for everything the window did.
fn net_refusal(layout: &Layout, purpose: NetPurpose) -> Option<String> {
    let settings = Settings::load(&layout.settings_file()).unwrap_or_default();
    if settings.allows_network(purpose) {
        return None;
    }
    // Name the switch that is actually off. Offline mode stops everything, so when it is on it is
    // always the honest answer; when it is off the refusal came from the one setting for this
    // purpose, and saying "offline mode" there sends a person to a switch that is already off.
    let why = if settings.offline_mode {
        "offline mode is on"
    } else {
        match purpose {
            NetPurpose::SignIn
            | NetPurpose::JavaRuntime
            | NetPurpose::ServerFiles
            | NetPurpose::GameFiles
            | NetPurpose::ServerQuery => "offline mode is on",
            NetPurpose::UpdateCheck => "checking for launcher updates is turned off in settings",
            NetPurpose::VersionManifest => "fetching the version list is turned off in settings",
            NetPurpose::ModApis => "fetching from the mod sites is turned off in settings",
        }
    };
    Some(match purpose {
        NetPurpose::SignIn => format!("{why}, so the sign-in was not started"),
        NetPurpose::UpdateCheck => format!("{why}, so no update check was made"),
        NetPurpose::VersionManifest => format!("{why}, so the version list was not fetched"),
        NetPurpose::ModApis => format!("{why}, so nothing was fetched from the mod sites"),
        NetPurpose::JavaRuntime => format!("{why}, so no Java runtime was downloaded"),
        NetPurpose::ServerFiles => format!("{why}, so no server files were downloaded"),
        NetPurpose::GameFiles => format!("{why}, so the game files were not downloaded"),
        NetPurpose::ServerQuery => format!("{why}, so the server was not contacted"),
    })
}

fn check_text(
    channel: &str,
    rules: kokomc_core::settings::NetRules,
) -> (String, String, String, String) {
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return (
            "could not start the check".into(),
            String::new(),
            String::new(),
            String::new(),
        );
    };
    let dl = match kokomc_core::download::Downloader::new(1, "kokomc-gui", rules) {
        Ok(d) => d,
        Err(e) => return (e.to_string(), String::new(), String::new(), String::new()),
    };
    match rt.block_on(kokomc_core::update::check(
        &dl,
        env!("KOKOMC_VERSION"),
        channel,
    )) {
        Ok(r) if r.newer => (
            format!("new release {} available", r.tag),
            String::new(),
            r.tag,
            r.url,
        ),
        Ok(_) => (
            "up to date".into(),
            String::new(),
            String::new(),
            String::new(),
        ),
        // The reason is the useful part of a failure, and the row used to elide it to
        // "error sen...". The row says the check failed; this line carries why.
        Err(e) => (
            "update check failed".into(),
            e.to_string(),
            String::new(),
            String::new(),
        ),
    }
}

#[cfg(test)]
mod tests;

/// Bar fill for a progress line: bytes when the line has "X of Y MB",
/// otherwise the file count.
fn progress_fraction(line: &str) -> Option<f32> {
    if let Some((_, mb)) = line.split_once("files, ") {
        // The commands write the unit in two places: "50.0 of 200.0 MB" and
        // "136.3 MB of 743.1 MB". Reading only the first fell through to the file count, so the
        // bar showed 160 of 3844 files while the sentence beside it said 136.3 of 743.1 MB.
        let mut it = mb.split_whitespace();
        let done = it.next()?.parse::<f32>().ok()?;
        let mut tok = it.next()?;
        if tok != "of" {
            tok = it.next()?;
        }
        if tok == "of" {
            let total = it.next()?.parse::<f32>().ok()?;
            if total > 0.0 {
                return Some((done / total).clamp(0.0, 1.0));
            }
        }
    }
    files_fraction(line)
}

/// Turn "downloaded 12/340 files" or "ftb:4: files 1271/1421" into 0.0..1.0.
///
/// The count sits in a different place in each line the commands print, so it is found
/// wherever it appears: the line has to mention files, and the first "n/m" in it is the
/// count. Matching only the line that starts with "downloaded " left the install sheet's bar
/// empty for a whole pack install, because the pack command writes "files 1271/1421".
fn files_fraction(line: &str) -> Option<f32> {
    if !line.contains("files") {
        return None;
    }
    for word in line.split_whitespace() {
        let Some((a, b)) = word.split_once('/') else {
            continue;
        };
        let (Ok(done), Ok(total)) = (a.trim().parse::<f32>(), b.trim().parse::<f32>()) else {
            continue;
        };
        if total > 0.0 && done >= 0.0 && done <= total {
            return Some((done / total).clamp(0.0, 1.0));
        }
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod eta_tests {
    use super::{eta_sentence, mb_pair, Eta};
    use std::time::{Duration, Instant};

    #[test]
    fn minutes_are_floored_not_rounded() {
        assert_eq!(eta_sentence(220.0), "about 3 min left"); // 3:40 is 3, never 4
        assert_eq!(eta_sentence(179.0), "about 2 min left");
        assert_eq!(eta_sentence(60.0), "about 1 min left");
        assert_eq!(eta_sentence(59.9), "under a minute left");
        assert_eq!(eta_sentence(3661.0), "over 1 h left");
        assert_eq!(eta_sentence(0.0), "");
        assert_eq!(eta_sentence(f64::NAN), "");
    }

    #[test]
    fn the_number_before_of_may_carry_its_unit() {
        // The line the launcher really prints, unit in front of "of".
        assert_eq!(
            mb_pair("downloaded 3941/3948 files, 882.7 MB of 917.7 MB | mods/a.jar"),
            Some((882.7, 917.7))
        );
        // And without the unit, which the pack commands print.
        assert_eq!(
            mb_pair("files 1271/1421, 50.0 of 200.0 MB"),
            Some((50.0, 200.0))
        );
        assert_eq!(mb_pair("downloaded 3941/3948 files"), None);
        assert_eq!(mb_pair("nothing here"), None);
        assert_eq!(mb_pair("of 10 MB"), None);
    }

    #[test]
    fn nothing_is_said_before_there_is_a_rate() {
        let t0 = Instant::now();
        let mut e = Eta::new();
        assert_eq!(e.feed("downloaded 1/10 files, 1.0 of 500.0 MB", t0), None);
        // One second and one megabyte later is not a rate yet.
        let early = t0 + Duration::from_secs(1);
        assert_eq!(
            e.feed("downloaded 2/10 files, 2.0 of 500.0 MB", early),
            None
        );
    }

    #[test]
    fn a_settled_rate_gives_a_floored_estimate() {
        let t0 = Instant::now();
        let mut e = Eta::new();
        e.feed("downloaded 1/10 files, 0.0 of 500.0 MB", t0);
        // 5 MB in 10 s is 0.5 MB/s, so 495 MB left is 990 s: 16 minutes, floored.
        let later = t0 + Duration::from_secs(10);
        assert_eq!(
            e.feed("downloaded 2/10 files, 5.0 of 500.0 MB", later),
            Some("about 16 min left".to_string())
        );
    }

    #[test]
    fn a_rate_that_swings_keeps_the_last_honest_number() {
        let t0 = Instant::now();
        let mut e = Eta::new();
        e.feed("downloaded 1/10 files, 0.0 of 500.0 MB", t0);
        let steady = e.feed(
            "downloaded 2/10 files, 5.0 of 500.0 MB",
            t0 + Duration::from_secs(10),
        );
        assert!(steady.is_some());
        // Four times the rate in the next window: too uneven to believe, so the old words stay.
        let burst = e.feed(
            "downloaded 3/10 files, 15.0 of 500.0 MB",
            t0 + Duration::from_secs(20),
        );
        assert_eq!(burst, steady);
    }

    #[test]
    fn a_finished_download_says_nothing() {
        let t0 = Instant::now();
        let mut e = Eta::new();
        e.feed("downloaded 1/10 files, 0.0 of 500.0 MB", t0);
        assert_eq!(
            e.feed(
                "downloaded 10/10 files, 500.0 of 500.0 MB",
                t0 + Duration::from_secs(30)
            ),
            None
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod only_new_tests {
    use super::only_new;
    use std::collections::BTreeSet;

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_pack_that_just_landed() {
        let before = set(&["vanilla-one", "two"]);
        let after = vec![
            "vanilla-one".to_string(),
            "two".to_string(),
            "all of fabric".to_string(),
        ];
        assert_eq!(only_new(&before, &after), Some("all of fabric".to_string()));
    }

    #[test]
    fn nothing_new_means_no_jump() {
        let before = set(&["one"]);
        assert_eq!(only_new(&before, &["one".to_string()]), None);
        assert_eq!(only_new(&before, &[]), None);
    }

    #[test]
    fn two_at_once_is_ambiguous() {
        let before = set(&["one"]);
        let after = vec!["one".to_string(), "a".to_string(), "b".to_string()];
        assert_eq!(only_new(&before, &after), None);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod files_fraction_tests {
    use super::files_fraction;

    #[test]
    fn duration_text() {
        assert_eq!(super::fmt_duration(45), "45 s");
        assert_eq!(super::fmt_duration(192), "3 min 12 s");
        assert_eq!(super::fmt_duration(7500), "2 h 05 min");
    }

    #[test]
    fn total_played_wording() {
        assert_eq!(super::total_played_text(5, 0), "");
        assert_eq!(
            super::total_played_text(0, 4),
            "no play time recorded yet across 4 instances"
        );
        assert_eq!(
            super::total_played_text(0, 1),
            "no play time recorded yet in 1 instance"
        );
        assert_eq!(
            super::total_played_text(51, 4),
            "total played 51 s across 4 instances"
        );
        assert_eq!(
            super::total_played_text(7500, 1),
            "total played 2 h 05 min in 1 instance"
        );
        assert_eq!(
            super::total_played_text(60, 3),
            "total played 1 min across 3 instances"
        );
    }

    #[test]
    fn every_loader_tab_maps_to_its_own_loader() {
        use kokomc_core::instance::LoaderKind as K;
        assert_eq!(super::loader_kind_for("fabric"), K::Fabric);
        assert_eq!(super::loader_kind_for("quilt"), K::Quilt);
        assert_eq!(super::loader_kind_for("forge"), K::Forge);
        assert_eq!(super::loader_kind_for("neoforge"), K::Neoforge);
        // The sheet's liteloader tab used to fall through to vanilla.
        assert_eq!(super::loader_kind_for("liteloader"), K::LiteLoader);
        assert_eq!(super::loader_kind_for("vanilla"), K::Vanilla);
    }

    #[test]
    fn a_bedrock_instance_is_made_without_network() {
        let d = tempfile::tempdir().unwrap();
        let layout = kokomc_core::Layout::new(d.path());
        let label = super::create_instance(&layout, "Pocket", "", "bedrock").unwrap();
        assert!(label.contains("Bedrock"));
        let i = kokomc_core::instance::Instance::list(&layout.instances())
            .into_iter()
            .next()
            .unwrap()
            .unwrap();
        assert!(i.is_bedrock());
        assert!(i.config.bedrock_isolated);
    }

    #[test]
    fn version_and_loader_survive_a_reload() {
        let d = tempfile::tempdir().unwrap();
        let layout = kokomc_core::Layout::new(d.path());
        super::create_instance(&layout, "Probe", "1.21.1", "vanilla").unwrap();
        let dir = layout
            .instances()
            .join(kokomc_core::instance::slug("Probe"));
        use kokomc_core::instance::{Instance, Loader, LoaderKind};
        let mut i = Instance::load(&dir).unwrap();
        i.config.mc_version = "1.20.1".into();
        i.config.loader = Loader {
            kind: LoaderKind::Fabric,
            version: String::new(),
        };
        i.save().unwrap();
        let again = Instance::load(&dir).unwrap();
        assert_eq!(again.config.mc_version, "1.20.1");
        assert_eq!(again.config.loader.kind, LoaderKind::Fabric);
        assert_eq!(super::loader_index(LoaderKind::Fabric), 1);
        assert_eq!(super::loader_kind(1), LoaderKind::Fabric);
    }

    #[test]
    fn a_bedrock_row_says_bedrock_not_vanilla() {
        let d = tempfile::tempdir().unwrap();
        let layout = kokomc_core::Layout::new(d.path());
        super::create_instance(&layout, "Pocket", "", "bedrock").unwrap();
        let rows = super::instance_rows(&layout);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].loader.as_str(), "Bedrock");
    }

    #[test]
    fn pack_world_falls_back_to_the_first_world() {
        let ws = vec![kokomc_core::bedrock_worlds::BWorld {
            folder: "w1".into(),
            name: "One".into(),
            size_bytes: 0,
            last_played: 0,
        }];
        super::PACK_WORLD.with(|c| *c.borrow_mut() = "gone".to_string());
        assert_eq!(super::pack_world(&ws), "w1");
        assert_eq!(super::pack_world(&ws), "w1");
        let none: Vec<kokomc_core::bedrock_worlds::BWorld> = Vec::new();
        super::PACK_WORLD.with(|c| *c.borrow_mut() = String::new());
        assert_eq!(super::pack_world(&none), "");
    }

    #[test]
    fn bedrock_world_rows_keep_the_folder_as_key() {
        let ws = vec![kokomc_core::bedrock_worlds::BWorld {
            folder: "aXf9=".into(),
            name: "My World".into(),
            size_bytes: 2048,
            last_played: 0,
        }];
        let rows = super::b_world_rows(&ws);
        assert_eq!(rows[0].a.as_str(), "aXf9=");
        assert_eq!(rows[0].b.as_str(), "My World");
        assert_eq!(rows[0].c.as_str(), "2 KB");
    }

    #[test]
    fn instance_count_label_is_singular_for_one() {
        assert_eq!(super::instances_label(0), "0 instances");
        assert_eq!(super::instances_label(1), "1 instance");
        assert_eq!(super::instances_label(2), "2 instances");
        assert_eq!(super::instances_label_filtered(1, 4), "1 of 4 instances");
        assert_eq!(super::instances_label_filtered(4, 4), "4 instances");
    }

    #[test]
    fn size_text_units() {
        assert_eq!(super::size_text(0), "0 B");
        assert_eq!(super::size_text(940), "940 B");
        assert_eq!(super::size_text(1_234), "1.2 KB");
        assert_eq!(super::size_text(40_000), "40 KB");
        assert_eq!(super::size_text(999_999), "1 MB");
        assert_eq!(super::size_text(12_500_000), "12.5 MB");
        assert_eq!(super::size_text(1_500_000_000), "1.5 GB");
    }

    #[test]
    fn parses_progress_lines() {
        assert_eq!(files_fraction("downloaded 50/200 files"), Some(0.25));
        assert_eq!(files_fraction("downloaded 5/5 files"), Some(1.0));
        assert_eq!(files_fraction("downloaded 0/0 files"), None);
        assert_eq!(files_fraction("starting the game"), None);
        // What the pack command writes. Matching only "downloaded n/m files" left the install
        // sheet's bar empty for a whole pack install.
        assert_eq!(
            files_fraction("ftb:4: files 1271/1421"),
            Some(1271.0 / 1421.0)
        );
        assert_eq!(files_fraction("files 0/10"), Some(0.0));
        assert_eq!(files_fraction("files 10/10"), Some(1.0));
        assert_eq!(files_fraction("ftb:4: downloading"), None);
        assert_eq!(files_fraction("see docs/microsoft-login.md"), None);
        assert_eq!(files_fraction("files 12/0"), None);
        assert_eq!(
            super::progress_fraction("downloaded 5/200 files, 50.0 of 200.0 MB"),
            Some(0.25)
        );
        assert_eq!(
            super::progress_fraction("downloaded 50/200 files"),
            Some(0.25)
        );
        // The launcher writes the unit before "of": "136.3 MB of 743.1 MB". Reading only the
        // first form fell through to the file count, so a bar beside "136.3 of 743.1 MB" showed
        // 160 of 3844 files instead.
        let bytes = super::progress_fraction("downloaded 160/3844 files, 136.3 MB of 743.1 MB")
            .expect("the bytes are in the line");
        assert!((bytes - 0.1834).abs() < 0.01, "{bytes}");
        // A line that only names a stage has no fraction, which is what keeps it out of the counts.
        assert_eq!(super::progress_fraction("starting the game"), None);
        assert_eq!(super::progress_fraction("preparing"), None);
    }

    #[test]
    fn a_failed_launch_row_carries_the_reason_it_gave() {
        // The dialog that shows a failed launch is gone once it is dismissed; the row stays. So the
        // row says why: the line the launch ended on, cut to what the row holds at 760 wide, and
        // with the timing dropped rather than the end of the reason when both will not fit.
        // A reason short enough for the row keeps the time beside it.
        assert_eq!(
            super::failure_note("no java at /x", "0 s"),
            "no java at /x \u{00b7} 0 s"
        );
        // A reason that fits the line the row gives it keeps the time beside it: the reason used to
        // be cut at 26 characters for the 180px column, which left "...01; check it or clear it)".
        assert_eq!(
            super::failure_note("error: no java at /nonexistent/bin/java", "0 s"),
            "error: no java at /nonexistent/bin/java \u{00b7} 0 s"
        );
        // A longer one keeps both ends, says it was cut in the middle, and gives up the time first.
        let long_line = format!("no account yet: {}", "x".repeat(200));
        let long = super::failure_note(&long_line, "0 s");
        assert!(
            long.starts_with("no account yet:"),
            "the subject survives: {long}"
        );
        assert!(long.ends_with('x'), "{long}");
        assert!(long.contains('\u{2026}'), "it says it was cut: {long}");
        assert!(!long.contains("0 s"), "the time gave way: {long}");
        // keep_ends keeps the head and the tail of a string that will not fit, and leaves a short
        // one alone.
        assert_eq!(super::keep_ends("short", 20), "short");
        let cut = super::keep_ends("abcdefghijklmnopqrstuvwxyz", 11);
        assert_eq!(cut.chars().count(), 11);
        assert!(cut.starts_with("abcde") && cut.ends_with("wxyz"), "{cut}");
        // The reason is the line the launch ended on, not the note it printed on the way there.
        let ended_on = super::failure_note(
            "local profile Player: online-mode servers and Realms need an account\n\
             downloaded 3948/3948 files | assets\n\
             error: /nonexistent/bin/java is not a working Java\n",
            "0 s",
        );
        assert!(
            ended_on.starts_with("error: /nonexistent/bin/java is not a working Java"),
            "{ended_on}"
        );
        assert!(!ended_on.contains("online-mode"), "{ended_on}");
        // A launch that said nothing at all falls back to the timing.
        assert_eq!(super::failure_note("   ", "0 s"), "did not start after 0 s");
        // keep_tail leaves a string that already fits alone, and cuts the front when it does not.
        assert_eq!(super::keep_tail("short", 26), "short");
        assert_eq!(
            super::keep_tail("abcdefghijklmnopqrstuvwxyz", 10),
            "\u{2026}rstuvwxyz"
        );
    }

    #[test]
    fn the_mods_count_follows_the_filter() {
        assert_eq!(super::mods_label_filtered(340, 340), "340 mods");
        assert_eq!(super::mods_label_filtered(12, 340), "12 of 340 mods");
        assert_eq!(super::mods_label_filtered(1, 1), "1 mod");
        assert_eq!(super::mods_label_filtered(0, 0), "no mods");
    }

    #[test]
    fn the_activity_row_shows_bytes_when_the_download_knows_them() {
        // The shape the importer prints while a single big file streams: the count, the bytes,
        // then the name. The row drops the count because the bytes are the part that moves.
        assert_eq!(
            super::row_detail("files 0/1 · 1.4 of 2.1 MB · slow.jar"),
            "1.4 of 2.1 MB · slow.jar"
        );
        // A pack of many small files keeps the count, which is the only thing that moves there.
        assert_eq!(
            super::row_detail("files 12/340 · mods/sodium.jar"),
            "12/340 · mods/sodium.jar"
        );
        // The naming line is not progress and is passed through whole.
        assert_eq!(
            super::row_detail("installing as slowpack2"),
            "installing as slowpack2"
        );
        assert_eq!(super::row_detail("files 3/9"), "3/9");
    }

    #[test]
    fn a_cancelled_import_is_not_reported_as_a_failure() {
        // The cancel path takes the install out of the slot before it stops the child, so the
        // exit path sees an empty slot. That is the only difference between a cancel and a real
        // failure, and it is what this sentence turns on.
        assert_eq!(
            super::import_end_message(false, true, String::new(), "files 0/1".to_string()),
            "cancelled"
        );
        assert_eq!(
            super::import_end_message(false, false, "boom".to_string(), "files 0/1".to_string()),
            "failed: boom"
        );
        assert_eq!(
            super::import_end_message(false, false, String::new(), "files 0/1".to_string()),
            "failed: files 0/1"
        );
        assert_eq!(
            super::import_end_message(true, false, String::new(), "installed".to_string()),
            "installed"
        );
    }

    #[test]
    fn progress_parts_splits_the_counts_from_the_file_name() {
        // The line the mods tab shows above its bar: the counts, then the file when it is worth
        // showing. The prefix is stripped so the row reads "5/200", not "files 5/200".
        assert_eq!(
            super::progress_parts("files 5/200 · oshi-core-6.4.10.jar"),
            ("5/200".to_string(), "oshi-core-6.4.10.jar".to_string())
        );
        assert_eq!(
            super::progress_parts("files 1/2 ·  path/to/thing.jar "),
            ("1/2".to_string(), "path/to/thing.jar".to_string())
        );
        // No file part: the counts stay whole and nothing is invented.
        assert_eq!(
            super::progress_parts("downloaded 5/200 files"),
            ("downloaded 5/200 files".to_string(), String::new())
        );
        assert_eq!(super::progress_parts(""), (String::new(), String::new()));
    }

    #[test]
    fn a_check_lists_updates_and_the_window_counts_them() {
        let out = "sodium-fabric-0.5.jar  ->  sodium-fabric-0.6.jar (mc1.21.1-0.6.0)\n\
                   lithium-fabric-0.12.jar  ->  lithium-fabric-0.13.jar (mc1.21.1-0.13)\n\
                   dry run, nothing changed. Run again with --apply.\n";
        assert_eq!(super::updates_listed(out), 2);
        assert_eq!(super::updates_listed("everything is up to date\n"), 0);
    }

    #[test]
    fn the_pack_row_says_where_an_import_came_from() {
        // An instance a pack platform made has no recorded pack state, and used to read
        // "not from a pack" even though a pack made it.
        assert_eq!(
            super::pack_row(None, "ATLauncher SkyFactory4 4.2.4"),
            "ATLauncher SkyFactory4 4.2.4"
        );
        assert_eq!(super::pack_row(None, "  "), "not from a pack");
        // A recorded pack state still wins, and reads as before.
        let st = kokomc_core::modpack::PackState {
            name: "Fabulously Optimized".into(),
            version: "6.0.0".into(),
            ..Default::default()
        };
        assert_eq!(
            super::pack_row(Some(st), "ATLauncher x 1"),
            "Fabulously Optimized 6.0.0"
        );
    }

    #[test]
    fn a_progress_line_splits_into_its_count_and_its_file() {
        // What an import prints now: the count, then the file the download is on. Each has its
        // own line, so a long name cannot push the bar or the count away.
        assert_eq!(
            super::progress_parts("files 12/34 · mods/sodium.jar"),
            ("12/34".to_string(), "mods/sodium.jar".to_string())
        );
        assert_eq!(
            super::progress_fraction("files 12/34 · mods/sodium.jar"),
            Some(12.0 / 34.0)
        );
    }

    #[test]
    fn the_import_box_knows_what_it_was_given() {
        assert_eq!(super::import_kind("/tmp/sodium.jar"), Ok(false));
        assert_eq!(super::import_kind("/tmp/better-mc.MRPACK"), Ok(true));
        assert_eq!(super::import_kind("/tmp/pack.zip"), Ok(true));
        // A right path that is not an archive is refused by name, not copied into the mods folder.
        let e = super::import_kind("/tmp/notes.txt").unwrap_err();
        assert!(e.contains("notes.txt"), "{e}");
        assert!(e.contains("not a .jar, .zip or .mrpack"), "{e}");
        // Short enough for the toast, which elides: the file name and the reason only.
        assert!(e.len() < 60, "{e}");
    }

    #[test]
    fn a_line_without_a_file_keeps_its_own_words() {
        let (counts, file) = super::progress_parts("imported as pack-fo (1.21.1 fabric)");
        assert_eq!(counts, "imported as pack-fo (1.21.1 fabric)");
        assert!(file.is_empty());
        assert_eq!(super::progress_fraction("imported as pack-fo"), None);
    }

    #[test]
    fn a_launch_line_still_fills_the_bar_and_keeps_its_megabytes() {
        let line = "downloaded 5/200 files, 50.0 of 200.0 MB · indexes/5.json";
        assert_eq!(super::progress_fraction(line), Some(0.25));
        let (counts, file) = super::progress_parts(line);
        assert_eq!(counts, "downloaded 5/200 files, 50.0 of 200.0 MB");
        assert_eq!(file, "indexes/5.json");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod version_hit_tests {
    use super::version_hits;

    fn manifest() -> kokomc_core::meta::mojang::Manifest {
        let e = |id: &str, kind: &str| {
            format!(r#"{{"id":"{id}","type":"{kind}","url":"u","sha1":"s","releaseTime":"t"}}"#)
        };
        let json = format!(
            r#"{{"latest":{{"release":"1.21.8","snapshot":"25w01a"}},"versions":[{},{},{},{},{}]}}"#,
            e("25w01a", "snapshot"),
            e("1.21.8", "release"),
            e("1.21", "release"),
            e("1.8.9", "release"),
            e("b1.7.3", "old_beta")
        );
        kokomc_core::meta::mojang::Manifest::parse(&json).unwrap()
    }

    #[test]
    fn an_empty_box_shows_no_list() {
        assert!(version_hits(&manifest(), "", 6).is_empty());
        assert!(version_hits(&manifest(), "   ", 6).is_empty());
    }

    #[test]
    fn a_number_lists_releases_first_then_anything_else_that_matches() {
        let ids: Vec<String> = version_hits(&manifest(), "1", 6)
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        assert_eq!(ids, vec!["1.21.8", "1.21", "1.8.9", "25w01a", "b1.7.3"]);
        // A number still reaches a snapshot when the snapshot is the only match.
        assert_eq!(
            version_hits(&manifest(), "25", 6),
            vec![("25w01a".to_string(), "snapshot")]
        );
    }

    #[test]
    fn a_prefix_comes_before_a_contains_match() {
        let h = version_hits(&manifest(), "1.8", 6);
        assert_eq!(h[0].0, "1.8.9");
    }

    #[test]
    fn a_name_with_letters_searches_snapshots_and_old_versions() {
        assert_eq!(
            version_hits(&manifest(), "25w", 6),
            vec![("25w01a".to_string(), "snapshot")]
        );
        assert_eq!(
            version_hits(&manifest(), "b1", 6),
            vec![("b1.7.3".to_string(), "old version")]
        );
    }

    #[test]
    fn the_limit_is_kept() {
        assert_eq!(version_hits(&manifest(), "1.", 2).len(), 2);
    }

    #[test]
    fn a_batch_behind_another_says_so_in_the_same_words_as_its_row() {
        assert_eq!(super::batch_words(None, "1 pack"), "installing 1 pack...");
        assert_eq!(super::batch_words(None, "2 packs"), "installing 2 packs...");
        assert_eq!(
            super::batch_words(Some("essential-sodium"), "1 pack"),
            "queued: waiting for essential-sodium to finish"
        );
    }
}
