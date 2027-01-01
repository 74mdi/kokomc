#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Headless GUI tests on Slint's testing backend: every page renders, the main flow works
//! through the real callbacks and the real core, and every control has an accessible label.

use super::*;
use i_slint_backend_testing::{ElementHandle, ElementQuery};
use slint::Model;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use std::sync::atomic::{AtomicU64, Ordering};

static NOW_MS: AtomicU64 = AtomicU64::new(0);

/// Headless platform: one software-rendered window and a clock the tests advance by hand.
struct TestPlatform(Rc<MinimalSoftwareWindow>);

impl Platform for TestPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
    fn duration_since_start(&self) -> std::time::Duration {
        std::time::Duration::from_millis(NOW_MS.load(Ordering::SeqCst))
    }
}

thread_local! {
    static WIN: Rc<MinimalSoftwareWindow> = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
}

fn advance(ms: u64) {
    NOW_MS.fetch_add(ms, Ordering::SeqCst);
    slint::platform::update_timers_and_animations();
}

fn render() -> slint::SharedPixelBuffer<slint::Rgb8Pixel> {
    let win = WIN.with(|w| w.clone());
    let mut buf = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(1024, 700);
    win.draw_if_needed(|r| {
        r.render(buf.make_mut_slice(), 1024);
    });
    buf
}

thread_local! {
    // Slint's backend belongs to the thread that installed it, and every test thread builds its own
    // window. A process-wide Once meant only the first thread got a platform: the rest fell through
    // to winit and failed with "no display" as soon as a second test thread drew first.
    static PLATFORM_SET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Build a window over a data dir the test has already set up, on the headless platform.
fn build_in(data: std::path::PathBuf) -> AppWindow {
    PLATFORM_SET.with(|set| {
        if !set.get() {
            let win = WIN.with(|w| w.clone());
            // An error here is the process-wide case: another thread already installed one, and
            // this thread can use it. A thread left without a platform fails at build() below,
            // with Slint's own error, which is the one worth reading.
            let _ = slint::platform::set_platform(Box::new(TestPlatform(win)));
            set.set(true);
        }
    });
    let w = build(Layout::new(data)).unwrap();
    w.window().set_size(slint::PhysicalSize::new(1024, 700));
    w.show().unwrap();
    advance(3000);
    w
}

fn window() -> (tempfile::TempDir, AppWindow) {
    let dir = tempfile::tempdir().unwrap();
    let w = build_in(dir.path().join("data"));
    (dir, w)
}

/// A row for a folder that is gone is a promise the window cannot keep. The list drew "5 instances"
/// with a live play button for an instance deleted outside the app, and only refreshed when the
/// press failed. Measured against 0.1.136 before the tick existed.
fn a_row_for_a_deleted_folder_goes_away_by_itself() {
    let (d, w) = window();
    w.set_page(0);
    w.invoke_create_instance("Gone".into(), "1.21.1".into(), "vanilla".into());
    assert_eq!(w.get_instances().row_count(), 1);
    // creating opens the instance's own page, so come back to the list before watching it
    w.set_page(0);
    std::fs::remove_dir_all(d.path().join("data").join("instances").join("gone")).unwrap();
    advance(2500);
    assert_eq!(
        w.get_instances().row_count(),
        0,
        "the row outlived the folder it points at"
    );
}

/// A name the welcome screen refuses has to say why. Measured on 0.1.136: typing "a b" and pressing
/// next left the screen silent - no advance, no reason, nothing to correct against.
fn a_refused_welcome_name_says_why() {
    let (_d, w) = window();
    assert!(w.get_first_run());
    assert_eq!(w.get_wiz_name_note().as_str(), "");
    assert!(!w.invoke_add_offline("a b".into()), "the name is refused");
    let note = w.get_wiz_name_note().to_string();
    assert!(!note.is_empty(), "the refusal said nothing");
    assert!(note.to_lowercase().contains("name"), "{note}");
    assert!(
        w.get_first_run(),
        "a refused name does not leave the welcome"
    );
    assert!(
        w.invoke_add_offline("rehearse".into()),
        "a good name is taken"
    );
    assert_eq!(
        w.get_wiz_name_note().as_str(),
        "",
        "the note clears on success"
    );
}

fn first_run_shows_for_empty_data_dir() {
    let (_d, w) = window();
    assert!(w.get_first_run());
}

/// Create in the new instance sheet closes the sheet, and the window used to stay on whatever
/// page it was on, so a toast was the only sign of the instance that had just been made. It opens
/// the instance now, the same place a row click lands.
fn creating_an_instance_opens_it() {
    let (_d, w) = window();
    w.set_page(0);
    w.invoke_create_instance("Opened".into(), "1.21.1".into(), "vanilla".into());
    assert_eq!(w.get_instances().row_count(), 1);
    assert_eq!(w.get_page(), 4, "create should open the instance it made");
    assert_eq!(w.get_d_name().as_str(), "Opened");
    assert!(
        w.get_d_id().eq_ignore_ascii_case("opened"),
        "{}",
        w.get_d_id()
    );
}

fn flow_offline_account_then_instance_then_palette() {
    let (_d, w) = window();
    w.invoke_add_offline("Steve".into());
    assert_eq!(w.get_accounts().row_count(), 1);
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    assert_eq!(w.get_instances().row_count(), 1);
    w.invoke_palette_query("surv".into());
    let items: Vec<String> = w
        .get_palette_items()
        .iter()
        .map(|s| s.to_string())
        .collect();
    // What can be done to the instance the query names, play first because that is what a launcher
    // is for, then open it, then the two that change it.
    assert_eq!(
        items,
        vec![
            "play Survival",
            "open Survival",
            "duplicate Survival",
            "back up Survival",
            "delete Survival"
        ]
    );
    // "open Survival" is the second entry now, and it still lands on the instance.
    w.invoke_palette_run(1);
    assert_eq!(w.get_page(), 4);
    assert_eq!(w.get_d_name(), "Survival");
}

fn settings_toggle_persists() {
    let (d, w) = window();
    w.invoke_setting_changed("reduce_motion".into(), true);
    let s = Settings::load(&Layout::new(d.path().join("data")).settings_file()).unwrap();
    assert!(s.reduce_motion);
}

fn every_page_renders_and_is_not_blank() {
    let (_d, w) = window();
    w.set_first_run(false);
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    let out = std::env::var("KOKOMC_SNAP_OUT").ok();
    for page in [0, 1, 2, 3, 4, 5, 6, 7] {
        w.set_page(page);
        advance(1500);
        let snap = render();
        let px = snap.as_slice();
        let first = px[0];
        assert!(px.iter().any(|p| *p != first), "page {page} rendered blank");
        if let Some(dir) = &out {
            let _ = std::fs::create_dir_all(dir);
            let img = image_bytes(&snap);
            let _ = std::fs::write(format!("{dir}/page-{page}.ppm"), img);
        }
    }
}

fn image_bytes(b: &slint::SharedPixelBuffer<slint::Rgb8Pixel>) -> Vec<u8> {
    let mut v = format!("P6\n{} {}\n255\n", b.width(), b.height()).into_bytes();
    for p in b.as_slice() {
        v.extend_from_slice(&[p.r, p.g, p.b]);
    }
    v
}

fn every_button_and_tab_has_a_label() {
    let (_d, w) = window();
    w.set_first_run(false);
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    for role in [
        i_slint_backend_testing::AccessibleRole::Button,
        i_slint_backend_testing::AccessibleRole::Tab,
        i_slint_backend_testing::AccessibleRole::Checkbox,
    ] {
        let found = ElementQuery::from_root(&w)
            .match_descendants()
            .match_accessible_role(role)
            .find_all();
        for e in found {
            let l = e.accessible_label().unwrap_or_default();
            assert!(!l.is_empty(), "unlabelled {role:?}");
        }
    }
}

fn nav_click_changes_page() {
    let (_d, w) = window();
    w.set_first_run(false);
    let h = ElementHandle::find_by_accessible_label(&w, "java")
        .next()
        .unwrap();
    h.invoke_accessible_default_action();
    assert_eq!(w.get_page(), 5);
}

// Regression: a unicode-only instance name goes through slug's "instance"
// fallback and must create cleanly, never panic (user-reported create crash).
fn unicode_instance_name_creates_cleanly() {
    let (_d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("نمط حياة".into(), "1.21.1".into(), "vanilla".into());
    assert_eq!(w.get_instances().row_count(), 1);
}

// Regression: the GUI thread lives inside the app's #[tokio::main] runtime,
// and a no-network create (vanilla with a named version) must not build and
// drop a runtime of its own there: tokio forbids dropping a runtime inside
// another runtime's context, which was the user-reported create crash.
#[test]
fn a_sign_in_that_added_no_account_does_not_say_ready_to_use() {
    let quiet = login_message(true, "", "", 1, 1);
    assert!(quiet.contains("no account was added"), "{quiet}");
    assert!(!quiet.contains("ready to use"), "{quiet}");
    let grown = login_message(true, "", "", 1, 2);
    assert!(grown.contains("ready to use"), "{grown}");
    let said = login_message(true, "signed in as hamdi", "", 0, 1);
    assert!(said.starts_with("signed in as hamdi."), "{said}");
    let failed = login_message(false, "", "no internet", 1, 1);
    assert_eq!(failed, "sign-in did not finish: no internet");
    let no_id = login_message(false, "", "no client id set", 1, 1);
    assert!(no_id.contains("needs a Microsoft client id"), "{no_id}");
}

#[test]
fn vanilla_create_inside_tokio_context_does_not_panic() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let d = std::env::temp_dir().join(format!("kokomc-guitest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let layout = Layout::new(d.clone());
        let r = create_instance(&layout, "Test", "1.21.1", "vanilla");
        assert!(r.is_ok(), "{r:?}");
        let _ = std::fs::remove_dir_all(&d);
    });
}

// Regression: the settings page has a microsoft client id field since 0.0.44, but
// the string-setting handler had no arm for it and returned early, so the value
// was never written to settings.toml and sign-in kept asking for one.
fn ms_client_id_setting_persists() {
    let (d, w) = window();
    w.invoke_setting_str_changed("ms_client_id".into(), "abc-123".into());
    let s = Settings::load(&Layout::new(d.path().join("data")).settings_file()).unwrap();
    assert_eq!(s.ms_client_id, "abc-123");
}

// Regression: the dark theme toggle only changed the open window. The choice was
// never written, so the next start was dark again whatever you picked.
fn theme_choice_persists() {
    let (d, w) = window();
    w.invoke_setting_str_changed("theme".into(), "light".into());
    let path = Layout::new(d.path().join("data")).settings_file();
    assert_eq!(Settings::load(&path).unwrap().theme, "light");
    let again = build(Layout::new(d.path().join("data"))).unwrap();
    assert!(!again.get_dark());
}

// Regression: a sign-in that never finishes used to leave the button stuck on
// "waiting for Microsoft..." with no way out. Cancel must clear the busy flag
// and say so, so the button comes back and can be pressed again.
fn cancel_clears_a_pending_sign_in() {
    let (_d, w) = window();
    w.set_login_busy(true);
    w.set_login_status("asking Microsoft for a code...".into());
    w.invoke_cancel_login();
    assert!(!w.get_login_busy());
    assert_eq!(w.get_login_status(), "sign-in cancelled");
}

#[derive(Default)]
struct Probe {
    area: f32,
    pages: [f32; 9],
}

thread_local! {
    static PROBE: std::rc::Rc<std::cell::RefCell<Probe>> =
        std::rc::Rc::new(std::cell::RefCell::new(Probe::default()));
}

// The pages area and each page root report their laid-out height here: a parent element cannot
// read a child's height, and the point of the check is the height itself, not a screenshot.
fn probe_of(w: &AppWindow) -> std::rc::Rc<std::cell::RefCell<Probe>> {
    let probe = PROBE.with(|p| p.clone());
    let a = probe.clone();
    w.on_areaheight(move |h| a.borrow_mut().area = h);
    let p = probe.clone();
    w.on_pageheight(move |i, h| {
        if let Some(slot) = p.borrow_mut().pages.get_mut(i as usize) {
            *slot = h;
        }
    });
    probe
}

// The footer row names the account and the shortcuts, and it owns its own space at the bottom of
// the window. A page that is taller than its area must clip at the footer, not draw over it: at
// 760x480 settings put "check for kokomc updates" on the account line, both at the top of the
// page and again once it was scrolled. So every page is checked in both states, at the smallest
// window the app allows and at the default one, and the assertion names the page that fails.
fn no_page_draws_over_the_footer() {
    let (_d, w) = window();
    let probe = probe_of(&w);
    w.set_first_run(false);
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    let names = [
        "instances",
        "accounts",
        "settings",
        "about",
        "instance",
        "java",
        "bedrock",
        "activity",
        "server",
    ];
    for (wd, ht) in [(760u32, 480u32), (1024u32, 700u32)] {
        // Nudge the height so the geometry handlers fire even when the size is already right.
        w.window().set_size(slint::PhysicalSize::new(wd, ht - 1));
        advance(300);
        w.window().set_size(slint::PhysicalSize::new(wd, ht));
        advance(1500);
        w.set_page(3);
        advance(1500);
        // The invariant the footer row establishes: every page root fills the pages area rather
        // than sizing itself from the window height. A page that subtracted a constant again
        // shows up here even when its content never overflowed.
        let (area, heights) = {
            let p = probe.borrow();
            (p.area, p.pages)
        };
        assert!(area > 0.0, "the pages area reported no height at {wd}x{ht}");
        for (i, h) in heights.iter().enumerate() {
            assert!(
                (h - area).abs() < 0.5,
                "page {i} ({}) is {h} tall in an area of {area} at {wd}x{ht}",
                names[i]
            );
        }
        let clean = footer_band(&render_sized(wd, ht));
        for page in 0..=8 {
            w.set_page(page);
            advance(1500);
            let top = render_sized(wd, ht);
            assert_eq!(
                footer_band(&top),
                clean,
                "page {page} ({}) draws over the footer at {wd}x{ht} before scrolling",
                names[page as usize]
            );
            for _ in 0..6 {
                w.window()
                    .dispatch_event(slint::platform::WindowEvent::PointerScrolled {
                        position: slint::LogicalPosition::new(wd as f32 / 2.0, ht as f32 / 2.0),
                        delta_x: 0.0,
                        delta_y: -120.0,
                    });
                advance(120);
            }
            let scrolled = render_sized(wd, ht);
            // Settings is taller than 760x480, so it must have moved; the pages that fit are
            // allowed to stay put, and the band check below still runs on them.
            if page == 2 && wd == 760 {
                assert_ne!(
                    top.as_slice(),
                    scrolled.as_slice(),
                    "settings did not scroll at {wd}x{ht}, so the scrolled check proves nothing"
                );
            }
            assert_eq!(
                footer_band(&scrolled),
                clean,
                "page {page} ({}) draws over the footer at {wd}x{ht} when scrolled",
                names[page as usize]
            );
        }
    }
}

// The backend is a 100+ MB download from upstream. The page has to say what it is and how big
// before anyone presses anything, or the button is a leap of faith.
fn bedrock_page_names_the_backend_size() {
    let (_d, w) = window();
    w.set_first_run(false);
    advance(1500);
    let note = w.get_bd_note();
    assert!(note.starts_with("the official build"), "{note}");
    assert!(note.contains(" MB"), "{note}");
    assert_ne!(
        note, "the official build",
        "the size never reached the page"
    );
}

fn render_sized(wd: u32, ht: u32) -> slint::SharedPixelBuffer<slint::Rgb8Pixel> {
    let win = WIN.with(|w| w.clone());
    let mut buf = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(wd, ht);
    win.draw_if_needed(|r| {
        r.render(buf.make_mut_slice(), wd as usize);
    });
    buf
}

// The footer band is the bottom 22px of the window: the footer's own row.
fn footer_band(b: &slint::SharedPixelBuffer<slint::Rgb8Pixel>) -> Vec<(u8, u8, u8)> {
    let wd = b.width() as usize;
    let ht = b.height() as usize;
    b.as_slice()[(ht - 22) * wd..]
        .iter()
        .map(|p| (p.r, p.g, p.b))
        .collect()
}

// A failed row stays on the page when the next job starts. The sentence a person reads after a
// failed install says the row is still there, so a new import must not take the previous one away.
fn a_failed_row_survives_the_next_job() {
    let (d, w) = window();
    let layout = Layout::new(d.path().join("data"));
    let installs: Installs = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    let first = imp_add(
        &installs,
        Install {
            id: 11,
            state: "installing".to_string(),
            name: "qf1.mrpack".to_string(),
            pid: 0,
            started: std::time::Instant::now(),
            before: std::collections::BTreeSet::new(),
            creates_instance: true,
            owned: Some("qf1-1".to_string()),
            detail: String::new(),
            spec: None,
        },
    );
    imp_fail(&w, &installs, &layout, first, "error: qf1.mrpack: http 404");
    assert_eq!(
        w.get_imp_rows().row_count(),
        1,
        "the failed row is on the page"
    );
    let _second = imp_add(
        &installs,
        Install {
            id: 12,
            state: "installing".to_string(),
            name: "fab · distanthorizons".to_string(),
            pid: 0,
            started: std::time::Instant::now(),
            before: std::collections::BTreeSet::new(),
            creates_instance: false,
            owned: None,
            detail: "downloading distanthorizons".to_string(),
            spec: None,
        },
    );
    sync_imp_rows(&w, &installs);
    let rows = w.get_imp_rows();
    assert_eq!(
        rows.row_count(),
        2,
        "the failed row is still there beside the new job"
    );
    assert_eq!(
        rows.row_data(0).unwrap().state.as_str(),
        "failed",
        "and it is still the failed one"
    );
}

// A failed row survives a second job into the same instance. The comment on `imp_fail` says a row
// stays "until the person dismisses it or starts another import into the same instance", and the
// second half of that is what a retry would hit: pressing the download again after a failure.
fn a_failed_row_survives_a_job_into_the_same_instance() {
    let (d, w) = window();
    let layout = Layout::new(d.path().join("data"));
    let installs: Installs = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    let first = imp_add(
        &installs,
        Install {
            id: 21,
            state: "installing".to_string(),
            name: "fab · distanthorizons".to_string(),
            pid: 0,
            started: std::time::Instant::now(),
            before: std::collections::BTreeSet::new(),
            creates_instance: false,
            owned: None,
            detail: String::new(),
            spec: None,
        },
    );
    imp_fail(
        &w,
        &installs,
        &layout,
        first,
        "error: DistantHorizons.jar: cdn.modrinth.com: http 404",
    );
    let _second = imp_add(
        &installs,
        Install {
            id: 22,
            state: "installing".to_string(),
            name: "fab · distanthorizons".to_string(),
            pid: 0,
            started: std::time::Instant::now(),
            before: std::collections::BTreeSet::new(),
            creates_instance: false,
            owned: None,
            detail: "downloading distanthorizons".to_string(),
            spec: None,
        },
    );
    sync_imp_rows(&w, &installs);
    let rows = w.get_imp_rows();
    assert_eq!(
        rows.row_count(),
        2,
        "the failed row is still there when the same instance is asked for again"
    );
    assert_eq!(rows.row_data(0).unwrap().state.as_str(), "failed");
    assert_eq!(
        rows.row_data(0).unwrap().action.as_str(),
        "dismiss",
        "the failed row's button dismisses it"
    );
    assert_eq!(
        rows.row_data(1).unwrap().action.as_str(),
        "cancel",
        "the running row's button still cancels it"
    );
}

// A failed row can be asked again only when it kept the job it ran. The retry button is drawn from
// this flag, so a row that kept nothing never offers a retry it could not honour.
fn a_failed_row_offers_retry_only_when_it_kept_its_job() {
    let (d, w) = window();
    let layout = Layout::new(d.path().join("data"));
    let installs: Installs = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    let job = JobSpec {
        argv: vec![
            "mods".to_string(),
            "add".to_string(),
            "fab".to_string(),
            "--kind".to_string(),
            "mod".to_string(),
            "distanthorizons".to_string(),
        ],
        sheet: Sheet::Mods,
        name: "fab · distanthorizons".to_string(),
        creates_instance: false,
    };
    let kept = imp_add(
        &installs,
        Install {
            id: 31,
            state: "installing".to_string(),
            name: "fab · distanthorizons".to_string(),
            pid: 0,
            started: std::time::Instant::now(),
            before: std::collections::BTreeSet::new(),
            creates_instance: false,
            owned: None,
            detail: String::new(),
            spec: Some(job),
        },
    );
    let empty = imp_add(
        &installs,
        Install {
            id: 32,
            state: "installing".to_string(),
            name: "old row".to_string(),
            pid: 0,
            started: std::time::Instant::now(),
            before: std::collections::BTreeSet::new(),
            creates_instance: false,
            owned: None,
            detail: String::new(),
            spec: None,
        },
    );
    imp_fail(
        &w,
        &installs,
        &layout,
        kept,
        "error: Distant.jar: cdn.modrinth.com: http 404",
    );
    imp_fail(
        &w,
        &installs,
        &layout,
        empty,
        "error: other.jar: cdn.modrinth.com: http 404",
    );
    let rows = w.get_imp_rows();
    assert_eq!(rows.row_count(), 2);
    assert!(
        rows.row_data(0).unwrap().can_retry,
        "the row that kept its job offers retry"
    );
    assert!(
        !rows.row_data(1).unwrap().can_retry,
        "the row that kept nothing does not offer one"
    );
    // Asking a row with no job to run again changes nothing on the page.
    retry_import(&w, &installs, &layout, empty);
    assert_eq!(
        w.get_imp_rows().row_count(),
        2,
        "a row with no job is not started again"
    );
}

// Slint's platform and components are bound to one thread, so every check runs from this one test.
//
// Anything that opens a window belongs here as a plain function called from the list below, never
// as its own `#[test]`: a window test written separately passes when run alone and dies with
// "Could not initialize backend" when the test harness runs it beside this one. The gate catches it
// and a local run of that single test does not, which is the worst way to find out.
/// The content browser asks for the next page only while the last one came back full, so a
/// short page is the end of the list rather than a reason to ask again for nothing.
fn a_full_page_offers_more_and_a_short_one_does_not() {
    assert!(page_is_full(10));
    assert!(page_is_full(11));
    assert!(!page_is_full(9));
    assert!(!page_is_full(0));
}

#[test]
/// A page jump from the palette lands on the page itself: the new-instance sheet that was open
/// when the palette ran used to stay on top of the page the person had just asked for.
fn a_palette_page_jump_closes_the_open_sheet() {
    let (_d, w) = window();
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    w.set_new_open(true);
    assert!(w.get_new_open());
    w.invoke_palette_query("settings".into());
    let items: Vec<String> = w
        .get_palette_items()
        .iter()
        .map(|s| s.to_string())
        .collect();
    let idx = items
        .iter()
        .position(|s| s == "go to settings")
        .expect("settings is offered");
    w.invoke_palette_run(idx as i32);
    assert_eq!(w.get_page(), 2);
    assert!(
        !w.get_new_open(),
        "the sheet stayed over the page it jumped to"
    );
}

#[test]
fn gui_suite() {
    // The window tests run under this one #[test] because the headless platform is set up once
    // per process; a window test with its own #[test] tries the real backend and dies without a
    // display.
    a_failed_import_keeps_its_row_and_removes_only_its_own_folder();
    a_full_page_offers_more_and_a_short_one_does_not();
    a_palette_page_jump_closes_the_open_sheet();
    a_failed_row_survives_the_next_job();
    a_failed_row_survives_a_job_into_the_same_instance();
    a_failed_row_offers_retry_only_when_it_kept_its_job();
    a_row_for_a_deleted_folder_goes_away_by_itself();
    a_refused_welcome_name_says_why();
    first_run_shows_for_empty_data_dir();
    creating_an_instance_opens_it();
    flow_offline_account_then_instance_then_palette();
    settings_toggle_persists();
    every_page_renders_and_is_not_blank();
    no_page_draws_over_the_footer();
    bedrock_page_names_the_backend_size();
    every_button_and_tab_has_a_label();
    nav_click_changes_page();
    unicode_instance_name_creates_cleanly();
    cancel_clears_a_pending_sign_in();
    ms_client_id_setting_persists();
    theme_choice_persists();
    counts_read_as_words();
    a_failed_command_says_why();
    deleting_a_running_instance_is_refused_with_a_reason();
    restoring_a_backup_that_is_gone_says_so();
    copying_options_from_the_same_instance_is_refused();
    a_running_instance_does_not_read_as_never_played();
    a_second_launch_waits_its_turn_instead_of_starting();
    the_mods_tab_shows_a_launch_it_did_not_start();
    a_write_that_fails_says_so();
    a_delete_that_cannot_happen_says_so();
    geyser_on_a_vanilla_server_says_why_it_cannot();
    importing_something_that_is_not_an_apk_says_so();
    an_armed_delete_says_what_it_will_take();
    a_second_server_job_says_one_is_already_running();
    starting_a_server_without_the_eula_says_so();
    the_version_list_does_not_move_the_create_button();
    the_instance_sheet_says_what_is_missing_instead_of_saving_nothing();
    the_sheet_says_when_there_is_nothing_to_work_with();
    a_bedrock_instance_with_no_game_says_where_to_get_one();
    an_empty_loadout_name_says_what_is_missing();
    an_empty_offline_name_says_what_is_missing();
    an_empty_java_version_says_what_it_needs();
    the_server_page_names_the_gate_holding_the_buttons();
    the_server_page_names_the_java_a_version_needs();
    the_start_line_names_the_java_the_server_runs_on();
    the_palette_follows_the_rail_and_reaches_every_page();
    the_palette_deletes_on_the_second_press_only();
    a_waiting_row_says_whether_it_is_fetching_or_waiting();
    the_slot_goes_to_the_head_of_the_line();
    a_cancelled_fetch_does_not_read_as_play_time();
    play_on_the_running_game_says_so();
    the_counts_get_short_before_a_button_does();
    an_activity_row_falls_back_to_the_id_it_cannot_name();
    the_download_button_reports_what_the_child_said();
}

// Play time and download counts are read by people, so they are checked as text, not
// as numbers. Zero used to read "played 0 min", which looks like a placeholder.
#[test]
fn counts_read_as_words() {
    assert_eq!(played(0), "never played");
    assert_eq!(played(59), "played 59 s");
    assert_eq!(played(60), "played 1 min");
    assert_eq!(played(3_599), "played 59 min 59 s");
    assert_eq!(played(3_600), "played 1 h");
    assert_eq!(played(7_380), "played 2 h 03 min");
    assert_eq!(played_value(0), "never");
    assert_eq!(played_value(3_600), "1 h");
    // A row and the activity header read the same number the same way.
    assert_eq!(played_value(51), "51 s");
    assert!(super::total_played_text(51, 1).contains("51 s"));
    assert_eq!(fmt_downloads(0), "no downloads");
    assert_eq!(fmt_downloads(1), "1 download");
    assert_eq!(fmt_downloads(999), "999 downloads");
    assert_eq!(fmt_downloads(1_000), "1k downloads");
    assert_eq!(fmt_downloads(1_250), "1.3k downloads");
    assert_eq!(fmt_downloads(20_086_185), "20.1M downloads");
}

// The window shows one line about a failed command. It used to take whichever line came
// first or last, so a progress line could stand in for the reason.
#[test]
fn a_failed_command_says_why() {
    assert_eq!(
        cli_reason("downloaded 3/9 files\nerror: that file is not an .apk\n"),
        "that file is not an .apk"
    );
    assert_eq!(
        cli_reason("progress 1\nprogress 2\nerror: first\nerror: second\n"),
        "second"
    );
    assert_eq!(
        cli_reason("warning: odd\nsomething broke\n"),
        "something broke"
    );
    assert_eq!(cli_reason(""), "it did not say why");
    assert_eq!(cli_reason("   \n\n"), "it did not say why");
}

#[test]
fn elide_mid_keeps_the_root_and_the_end_of_a_path() {
    let long = "/data/tmp/tmp.DGOZXq9wTk/.local/share/kokomc/instances";
    // A wide panel has room for the whole path: nothing is hidden.
    assert_eq!(elide_mid(long, 500.0), long);
    // The about page's longest value is 29 characters and the panel gives it 220px at the default
    // window. It came out as "...tmp/w183s/settings.toml": the start of the path was gone, so it
    // read as if it were relative, and the row stopped 47px short of the panel's edge.
    let settings = "/data/tmp/w183s/settings.toml";
    assert_eq!(
        elide_mid(settings, 220.0),
        "/data/\u{2026}/w183s/settings.toml"
    );
    // A shorter install fits whole.
    let short = "/data/tmp/w1/settings.toml";
    assert_eq!(elide_mid(short, 220.0), short);
    // Narrower: the root gives way before the file name does, and no component is half shown.
    assert_eq!(elide_mid(settings, 200.0), "/data/\u{2026}/settings.toml");
    assert_eq!(elide_mid(settings, 120.0), "\u{2026}/settings.toml");
    // Never wider than the budget it was given, except at the 10-character floor below which a
    // path stops being readable at all.
    for px in [60.0, 80.0, 104.0, 140.0, 200.0] {
        let t = elide_mid(long, px);
        let w = (t.chars().count() as f32) * 7.4;
        assert!(w <= px.max(10.0 * 7.4), "{px}: {t} {w}");
    }
    // A single long component has no separator to cut at: keep its end, do not panic.
    let one = "/data/tmp/tmp.DGOZXq9wTk/tmp.DGOZXq9wTk/tmp.DGOZXq9wTk";
    assert!((elide_mid(one, 100.0).chars().count() as f32) * 7.4 <= 100.0);
    // Multibyte characters count as one each and never split a character.
    let wide =
        "/data/tmp/\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}/instances/survival";
    assert!((elide_mid(wide, 100.0).chars().count() as f32) * 7.4 <= 100.0);
}

// The detail page's refusals, tested directly: memory that is not a number or too small, an empty
// name, a java path that does not exist, and the ways a save is allowed.
#[test]
fn detail_page_says_why_it_will_not_save() {
    let mem_err = "memory must be a number of MB, 512 or more";
    assert_eq!(check_detail("Survival", "abc", ""), Err(mem_err));
    assert_eq!(check_detail("Survival", "511", ""), Err(mem_err));
    assert_eq!(check_detail("Survival", "-1024", ""), Err(mem_err));
    assert_eq!(
        check_detail("   ", "4096", ""),
        Err("an instance needs a name")
    );
    assert_eq!(
        check_detail("Survival", "4096", "/nonexistent/java"),
        Err("java path is not a file; leave it empty to use the default")
    );
    // Empty memory means the default, and a real file is a valid java path.
    assert_eq!(check_detail("Survival", "", ""), Ok(None));
    assert_eq!(check_detail(" Survival ", " 4096 ", ""), Ok(Some(4096)));
    let java = std::env::current_exe().unwrap();
    assert_eq!(
        check_detail("Survival", "512", &java.display().to_string()),
        Ok(Some(512))
    );
    // The order is the order the page checks them in, so the first fault is the one it names.
    assert_eq!(check_detail("", "abc", "/nope"), Err(mem_err));
}

// A server name is joined into a path, so anything that could escape the servers folder or make a
// name ambiguous has to be refused before a directory is created.
#[test]
fn server_names_stay_inside_the_servers_folder() {
    assert_eq!(server_folder_name("survival"), Some("survival".to_string()));
    assert_eq!(
        server_folder_name(" my-server_1 "),
        Some("my-server_1".to_string())
    );
    assert_eq!(server_folder_name(""), None);
    assert_eq!(server_folder_name("   "), None);
    assert_eq!(server_folder_name("../escape"), None);
    assert_eq!(server_folder_name("a/b"), None);
    assert_eq!(server_folder_name("a\\b"), None);
    assert_eq!(server_folder_name("two words"), None);
    assert_eq!(server_folder_name(".hidden"), None);
    assert_eq!(server_folder_name("/etc/passwd"), None);
}

// Every callback on the detail page loads the instance the same way and says the same sentence when
// its folder is gone - a real case, since the page can be open while the folder is deleted. That
// sentence used to be untestable because the loading happened inside each callback.
#[test]
fn a_missing_instance_says_so_instead_of_panicking() {
    let dir = tempfile::tempdir().unwrap();
    let layout = Layout::new(dir.path().join("data"));
    std::fs::create_dir_all(layout.instances()).unwrap();
    match open_instance(&layout, "gone") {
        Err(says) => assert_eq!(says, "could not open instance"),
        Ok(_) => panic!("a missing instance folder must not load"),
    }

    create_instance(&layout, "Old school", "1.8.9", "vanilla").unwrap();
    let id = std::fs::read_dir(layout.instances())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .next()
        .unwrap();
    let found = open_instance(&layout, &id).unwrap();
    assert_eq!(found.config.name, "Old school");
}

// The mod and pack search filters by the open instance's loader and version. Vanilla has no loader to
// filter on, and every loader the app supports has to map to the name the search service knows.
#[test]
fn the_search_filters_by_the_instance_loader_and_version() {
    use kokomc_core::instance::{Loader, LoaderKind};
    let mut cfg = InstanceConfig::new("Survival", "1.21.1", Loader::default());
    assert_eq!(
        search_filter(&cfg),
        (None, Some("1.21.1".to_string())),
        "vanilla has no loader filter"
    );
    for (kind, name) in [
        (LoaderKind::Fabric, "fabric"),
        (LoaderKind::Quilt, "quilt"),
        (LoaderKind::Forge, "forge"),
        (LoaderKind::Neoforge, "neoforge"),
        (LoaderKind::LiteLoader, "liteloader"),
    ] {
        cfg.loader.kind = kind;
        assert_eq!(
            search_filter(&cfg),
            (Some(name.to_string()), Some("1.21.1".to_string())),
            "{name}"
        );
    }
}

// Deleting an instance takes its worlds with it and cannot be undone, so the button is two-step: the
// first press arms it and a press at least 0.7 s later acts. A habit double-click must only arm. That
// rule was a struct with no test, and it guards the most expensive click in the app.
#[test]
fn the_destructive_button_needs_a_deliberate_second_press() {
    let a = Arm::default();
    assert!(!a.ready("survival"), "nothing is armed yet");
    a.arm("survival");
    assert!(!a.ready("survival"), "a fast second click must only arm");
    std::thread::sleep(std::time::Duration::from_millis(750));
    assert!(a.ready("survival"), "a deliberate second press acts");
    assert!(
        !a.ready("other"),
        "an arm belongs to the instance it was armed for"
    );
    a.clear();
    assert!(!a.ready("survival"), "clearing disarms");
    a.arm("survival");
    a.clear();
    std::thread::sleep(std::time::Duration::from_millis(750));
    assert!(
        !a.ready("survival"),
        "a cleared arm does not come back after the wait"
    );
}

// Two error paths in the instance sheet that a person reaches by pressing the obvious button with
// the obvious thing missing, and that had no test: saving a version with the box empty, and asking
// whether the mods match a lockfile that was never written.
fn the_instance_sheet_says_what_is_missing_instead_of_saving_nothing() {
    let (_d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    // "open" first so the palette's own ordering cannot decide which action this test takes.
    w.invoke_palette_query("open surv".into());
    w.invoke_palette_run(0);
    assert_eq!(w.get_page(), 4, "the detail page is open");

    w.invoke_save_version("   ".into(), 0);
    assert_eq!(
        w.get_toast_text().as_str(),
        "enter a Minecraft version",
        "an empty version is refused with the words the sheet shows"
    );

    // No lockfile has ever been written for this instance, so the check says so rather than
    // claiming the mods match, and it does not call an ordinary state a failure. The answer stays
    // on the page rather than in a toast that is gone before a person reads it.
    w.invoke_lock_check();
    assert_eq!(
        w.get_d_status().as_str(),
        "nothing is pinned yet; press pin mods to pin this instance's files"
    );

    // Pinning an instance with no mods says there was nothing to pin, not "pinned 0 mods".
    w.invoke_lock_pin();
    assert_eq!(
        w.get_d_status().as_str(),
        "no mods installed in this instance, so nothing was pinned"
    );
    // And a check over nothing to compare says that, rather than claiming the mods match.
    w.invoke_lock_check();
    assert_eq!(
        w.get_d_status().as_str(),
        "no mods installed in this instance, so there is nothing to compare"
    );
}

// The window has no OS frame, so these eight handles are the only way to resize it. The strings
// come from the Slint side and the mapping is a match with eight arms, which is exactly the shape
// where a typo turns a corner into an edge and nothing else notices.
#[test]
fn every_resize_handle_maps_to_its_own_edge_or_corner() {
    use slint::winit_030::winit::window::ResizeDirection as D;
    assert_eq!(super::resize_direction("w"), Some(D::West));
    assert_eq!(super::resize_direction("e"), Some(D::East));
    assert_eq!(super::resize_direction("n"), Some(D::North));
    assert_eq!(super::resize_direction("s"), Some(D::South));
    assert_eq!(super::resize_direction("nw"), Some(D::NorthWest));
    assert_eq!(super::resize_direction("ne"), Some(D::NorthEast));
    assert_eq!(super::resize_direction("sw"), Some(D::SouthWest));
    assert_eq!(super::resize_direction("se"), Some(D::SouthEast));
    // Anything else is a handle that was added to the window without being taught here, and it
    // must not resize by accident.
    assert_eq!(super::resize_direction(""), None);
    assert_eq!(super::resize_direction("middle"), None);
}

// Two more error paths a person only meets after something has gone wrong, and that had no test:
// asking to enable a Bedrock pack on an instance with no world, and copying options from an
// instance that has none.
fn the_sheet_says_when_there_is_nothing_to_work_with() {
    let (d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    w.invoke_create_instance("Creative".into(), "1.21.1".into(), "vanilla".into());
    // "open" first so the palette's own ordering cannot decide which action this test takes.
    w.invoke_palette_query("open surv".into());
    w.invoke_palette_run(0);
    assert_eq!(w.get_page(), 4, "the detail page is open");

    // A Java instance has no Bedrock worlds, so there is nothing to enable a pack for.
    w.invoke_pack_toggle("some-pack-uuid".into());
    assert_eq!(
        w.get_toast_text().as_str(),
        "no world to enable the pack for"
    );

    // A source that has never been launched has no options.txt. Saying that in words matters:
    // the raw read error put a filesystem path in the toast where a person expects an answer.
    w.invoke_options_sync("Creative".into());
    assert_eq!(
        w.get_toast_text().as_str(),
        "Creative has no options.txt yet: launch it once, then copy"
    );

    // A source that has an options.txt but shares no key with the defaults copies nothing, and
    // the sheet says that rather than reporting a copy of zero things as success.
    let src = d
        .path()
        .join("data/instances/creative/minecraft/options.txt");
    std::fs::write(&src, "fancyGraphics:true\n").unwrap();
    w.invoke_options_sync("Creative".into());
    assert_eq!(w.get_toast_text().as_str(), "no matching options to copy");

    // A name that is not an instance at all says which name it could not find.
    w.invoke_options_sync("Ghost".into());
    assert_eq!(w.get_toast_text().as_str(), "no instance named Ghost");

    // A server that was never set up says so and leaves the status line saying what to do,
    // instead of a start button that appears to work and does nothing.
    w.set_srv_name("Fresh".into());
    w.invoke_srv_start();
    assert_eq!(w.get_toast_text().as_str(), "no server Fresh yet");
    assert!(
        w.get_srv_status().contains("set up"),
        "the status line has to say what to do instead: {}",
        w.get_srv_status()
    );
}

// A Bedrock instance with no imported game cannot start: pressing play has to send the person to
// the page that imports one rather than spawning a launch that can only fail.
fn a_bedrock_instance_with_no_game_says_where_to_get_one() {
    let (_d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Pocket".into(), "1.21.1".into(), "bedrock".into());
    let id = w.get_instances().row_data(0).unwrap().id.to_string();
    w.invoke_play(id.into());
    assert_eq!(
        w.get_toast_text().as_str(),
        "no game files yet: import your Bedrock APK first"
    );
    assert_eq!(
        w.get_page(),
        6,
        "the bedrock page is where the import lives"
    );
}

// A loadout button used to sit greyed with nothing saying why. It stays live now and says what
// it is missing.
fn an_empty_loadout_name_says_what_is_missing() {
    let (_d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    // "open" first so the palette's own ordering cannot decide which action this test takes.
    w.invoke_palette_query("open surv".into());
    w.invoke_palette_run(0);
    assert_eq!(w.get_page(), 4, "the detail page is open");
    w.invoke_loadout_save("".into());
    assert_eq!(w.get_toast_text().as_str(), "name the loadout first");
    w.invoke_loadout_apply("  ".into());
    assert_eq!(w.get_toast_text().as_str(), "name the loadout first");
}

// Add offline was disabled until a name was typed, with no reason on the page.
fn an_empty_offline_name_says_what_is_missing() {
    let (_d, w) = window();
    w.invoke_add_offline("   ".into());
    assert_eq!(
        w.get_toast_text().as_str(),
        "type a name for the local profile"
    );
    assert_eq!(w.get_accounts().row_count(), 0, "nothing was added");
}

// Install was disabled until a version was typed, on a page that already says the runtime comes
// by itself on first launch, so the dead button read as a broken feature.
fn an_empty_java_version_says_what_it_needs() {
    let (_d, w) = window();
    w.invoke_java_install("temurin".into(), "  ".into());
    assert_eq!(
        w.get_java_status().as_str(),
        "the version is a number, like 21"
    );
}

// The card says what the launch is doing, so the word has to follow the process and not sit
// still: these are the only two lines the launch process names a stage on.
#[test]
fn a_launch_line_names_a_stage() {
    assert_eq!(
        stage_for_line("downloaded 3/9 files"),
        Some("downloading files")
    );
    assert_eq!(
        stage_for_line("downloaded 12/40 files, 3.1 of 24.0 MB | client.jar"),
        Some("downloading files")
    );
    assert_eq!(
        stage_for_line("starting the game"),
        Some("starting the game")
    );
    assert_eq!(stage_for_line("Java 21 at /home/x/java"), None);
    assert_eq!(stage_for_line("note: using the bundled runtime"), None);
    assert_eq!(stage_for_line(""), None);
}

#[test]
fn a_progress_name_shows_only_when_it_reads_as_a_name() {
    assert!(super::names_a_file("6.4.10/oshi-core-6.4.10.jar"));
    assert!(super::names_a_file("1.21.1.json"));
    assert!(!super::names_a_file(""));
    // Most of an install is stored under hashes, and those tell a person nothing.
    assert!(!super::names_a_file(
        "5b/5b1675279bbc245fc6bbb705de8ea09fb3f32"
    ));
    assert!(!super::names_a_file(
        "objects/2c/2c8f3d1b0e6a4f5c9d8e7b6a5c4d3e2f1a0b9c8d"
    ));
    // Long enough to push the row's counts off the edge.
    assert!(!super::names_a_file(
        "netty-transport-native-epoll-4.1.97.jar"
    ));
}

#[test]
fn a_hash_named_file_is_shown_by_its_kind() {
    // A vanilla install is asset objects all the way through, so the row said only how many were
    // left. The hash is replaced by what the thing is, and a readable name is still shown as it is.
    assert_eq!(
        super::file_label("objects/2c/2c8f3d1b0e6a4f5c9d8e7b6a5c4d3e2f1a0b9c8d").as_deref(),
        Some("assets")
    );
    assert_eq!(
        super::file_label("5b/5b1675279bbc245fc6bbb705de8ea09fb3f32").as_deref(),
        Some("assets")
    );
    assert_eq!(
        super::file_label("6.4.10/oshi-core-6.4.10.jar").as_deref(),
        Some("6.4.10/oshi-core-6.4.10.jar")
    );
    assert_eq!(super::file_label(""), None);
    // A name too long for the row is not a hash, so there is no kind to put in its place.
    assert_eq!(
        super::file_label("netty-transport-native-epoll-4.1.97.jar"),
        None
    );
}

// The most expensive click in the app: a delete takes the worlds with it. It must refuse while a
// game is running, and it must say why rather than doing nothing.
fn deleting_a_running_instance_is_refused_with_a_reason() {
    let (d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    let id = w.get_instances().row_data(0).unwrap().id.to_string();
    // Opening the instance is what the delete button acts on.
    // "open" first so the palette's own ordering cannot decide which action this test takes.
    w.invoke_palette_query("open surv".into());
    w.invoke_palette_run(0);
    assert_eq!(w.get_page(), 4);
    w.set_running_id(id.clone().into());
    // One press only arms the button; the second, after the wait, is the one that would act.
    w.invoke_delete_instance();
    assert_ne!(
        w.get_toast_text().as_str(),
        "stop the game before deleting it",
        "a first press must only arm the button"
    );
    std::thread::sleep(std::time::Duration::from_millis(750));
    w.invoke_delete_instance();
    assert_eq!(
        w.get_toast_text().as_str(),
        "stop the game before deleting it",
        "the refusal has to say why"
    );
    assert!(
        d.path().join("data/instances").join(&id).exists(),
        "the instance folder must still be there"
    );
}

// A backup list can be stale: the file may be gone by the time the row is pressed. Restoring has to
// say so instead of failing silently.
fn restoring_a_backup_that_is_gone_says_so() {
    let (_d, w) = window();
    // A row number the list no longer holds: the page was drawn, then the file went away.
    w.invoke_restore_backup(3);
    assert_eq!(
        w.get_toast_text().as_str(),
        "that backup is no longer there",
        "a stale row has to say why nothing happened"
    );
    assert!(w.get_toast_shown());
}

// Copying options from an instance onto itself would rewrite its own options.txt from itself.
fn copying_options_from_the_same_instance_is_refused() {
    let (_d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    let id = w.get_instances().row_data(0).unwrap().id.to_string();
    // "open" first so the palette's own ordering cannot decide which action this test takes.
    w.invoke_palette_query("open surv".into());
    w.invoke_palette_run(0);
    assert_eq!(w.get_page(), 4);
    w.invoke_options_sync(id.into());
    assert_eq!(
        w.get_toast_text().as_str(),
        "pick a different instance to copy from"
    );
}

// A row must not say "never played" about the game in front of you, and must not claim a game is
// playing when nothing is: the window own running id decides, not the record on disk, which a
// close or a kill leaves saying "running".
fn a_running_instance_does_not_read_as_never_played() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let row = |id: &str| InstanceRow {
        id: id.into(),
        name: id.into(),
        mc: "1.21.1".into(),
        loader: "Vanilla".into(),
        version_cell: "1.21.1".into(),
        played: "never played".into(),
    };
    // A record left behind by a launcher that closed while a game ran, with nothing running here.
    kokomc_core::lastlaunch::LastLaunch::record(root, "survival", "running", "13:10");
    let mut idle = vec![row("survival")];
    super::mark_running(&mut idle, root);
    assert_eq!(
        idle[0].played.as_str(),
        "never played",
        "a closed launcher is not a running game"
    );
    // Now this window is running it.
    super::RUNNING_NOW.with(|c| *c.borrow_mut() = "survival".to_string());
    let mut rows = vec![row("survival"), row("vanilla")];
    super::mark_running(&mut rows, root);
    assert_eq!(rows[0].played.as_str(), "playing now");
    assert_eq!(
        rows[1].played.as_str(),
        "never played",
        "only the running one"
    );
    super::RUNNING_NOW.with(|c| c.borrow_mut().clear());
}

// A double click on play, or a second card, must not spawn a second game - and it is not refused
// either: the request waits in the queue, shows as a queued row, and starts when the slot frees.
fn a_second_launch_waits_its_turn_instead_of_starting() {
    let (_d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    w.invoke_create_instance("Creative".into(), "1.21.1".into(), "vanilla".into());
    // By name: the list is not in creation order.
    let id_of = |name: &str| -> String {
        w.get_instances()
            .iter()
            .find(|r| r.name == name)
            .unwrap()
            .id
            .to_string()
    };
    let running = id_of("Survival");
    let waiting = id_of("Creative");
    w.set_running_id(running.clone().into());
    w.invoke_play(waiting.clone().into());
    // Nothing started: the running id is still the one that was already running.
    assert_eq!(w.get_running_id().as_str(), running.as_str());
    let rows = w.get_queue_rows();
    assert_eq!(rows.row_count(), 1, "the second request waits as one row");
    let row = rows.row_data(0).unwrap();
    assert_eq!(row.id.as_str(), waiting.as_str());
    assert_eq!(row.name.as_str(), "Creative");
    assert_eq!(row.state.as_str(), "queued");
    assert_eq!(row.detail.as_str(), "next");
    // The same request twice is one row, not two: a double click waits once.
    w.invoke_play(waiting.clone().into());
    assert_eq!(w.get_queue_rows().row_count(), 1);
    // Cancelling takes it out of the line, and it does not start.
    w.invoke_cancel_queued(waiting.into());
    assert_eq!(w.get_queue_rows().row_count(), 0);
    assert_eq!(w.get_running_id().as_str(), running.as_str());
}

// A launch started from the overview or the list downloads the instance's assets and mods, and the
// mods tab showed nothing for it: the counts, the file and the bar lived on the activity row alone.
// The tab reads the launch's own line now, and only for the instance whose page is open.
fn the_mods_tab_shows_a_launch_it_did_not_start() {
    let (_d, w) = window();
    w.set_first_run(false);
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    w.invoke_create_instance("Creative".into(), "1.21.1".into(), "vanilla".into());
    // By name: the list is not in creation order, and the id is what the page and the launch
    // are matched on.
    let id_of = |name: &str| -> String {
        (0..w.get_instances().row_count())
            .filter_map(|i| w.get_instances().row_data(i))
            .find(|r| r.name == name)
            .map(|r| r.id.to_string())
            .expect("the instance row")
    };
    let surv = id_of("Survival");
    let creative = id_of("Creative");
    w.invoke_palette_query("open surv".into());
    w.invoke_palette_run(0);
    assert_eq!(w.get_page(), 4);
    w.set_tab(1);
    advance(200);
    assert!(
        !labels(&w).iter().any(|l| l.contains("files 5/200")),
        "nothing is running yet, so the tab has nothing to say about a launch"
    );
    // The launch started from the overview: this instance is running and its progress arrives.
    w.set_running_id(surv.clone().into());
    w.set_launch_stage("downloading files".into());
    w.set_launch_counts("files 5/200".into());
    w.set_launch_file("sodium.jar".into());
    w.set_launch_frac(0.4);
    advance(200);
    let shown = labels(&w);
    assert!(
        shown.iter().any(|l| l == "downloading files"),
        "the tab has to say what the launch is doing: {shown:?}"
    );
    assert!(
        shown.iter().any(|l| l == "files 5/200 · sodium.jar"),
        "the tab has to show the counts and the file: {shown:?}"
    );
    // Between pressing play and the first progress line the launch has a stage and no counts,
    // and the tab has to say so instead of showing nothing.
    w.set_launch_counts("".into());
    w.set_launch_file("".into());
    w.set_launch_stage("preparing".into());
    advance(200);
    let shown = labels(&w);
    assert!(
        shown.iter().any(|l| l == "preparing"),
        "the tab has to name the stage before any counts arrive: {shown:?}"
    );
    w.set_launch_counts("files 5/200".into());
    w.set_launch_file("sodium.jar".into());
    w.set_launch_stage("downloading files".into());
    advance(200);
    // Another instance's launch is not this page's news.
    w.set_running_id(creative.clone().into());
    advance(200);
    assert!(
        !labels(&w).iter().any(|l| l == "files 5/200 · sodium.jar"),
        "another instance's launch must not show on this instance's mods tab"
    );
}

// Every word the window draws, in tree order, so a test can assert what a person would read.
fn labels(w: &AppWindow) -> Vec<String> {
    ElementQuery::from_root(w)
        .match_descendants()
        .find_all()
        .iter()
        .filter_map(|e| e.accessible_label())
        .map(|s| s.to_string())
        .collect()
}

// A save that cannot happen has to say so. This toast only ever appears when the disk says no, so
// nothing exercised it until the folder was made read-only on purpose.
#[cfg(unix)]
fn a_write_that_fails_says_so() {
    use std::os::unix::fs::PermissionsExt;
    let (d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    let id = w.get_instances().row_data(0).unwrap().id.to_string();
    w.invoke_palette_query("open surv".into());
    w.invoke_palette_run(0);
    assert_eq!(w.get_page(), 4);
    let dir = d.path().join("data/instances").join(&id);
    let before = std::fs::metadata(&dir).unwrap().permissions();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o500)).unwrap();
    w.invoke_save_detail("Renamed".into(), "".into(), "".into(), "".into());
    let said = w.get_toast_text().to_string();
    std::fs::set_permissions(&dir, before).unwrap();
    assert!(
        said.starts_with("could not save"),
        "a save that cannot write said {said:?}"
    );
    let on_disk = Instance::load(&dir).expect("the instance still loads");
    assert_eq!(on_disk.config.name, "Survival");
}

// The same for a delete the disk refuses: the toast has to name the reason instead of the row
// vanishing and the folder staying.
#[cfg(unix)]
fn a_delete_that_cannot_happen_says_so() {
    use std::os::unix::fs::PermissionsExt;
    let (d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    let id = w.get_instances().row_data(0).unwrap().id.to_string();
    w.invoke_palette_query("open surv".into());
    w.invoke_palette_run(0);
    let parent = d.path().join("data/instances");
    let before = std::fs::metadata(&parent).unwrap().permissions();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o500)).unwrap();
    w.invoke_delete_instance();
    std::thread::sleep(std::time::Duration::from_millis(750));
    w.invoke_delete_instance();
    let said = w.get_toast_text().to_string();
    std::fs::set_permissions(&parent, before).unwrap();
    assert!(
        said.starts_with("could not delete it"),
        "a delete the disk refused said {said:?}"
    );
    assert!(
        parent.join(&id).exists(),
        "the instance folder is still there, so the list must still show it"
    );
}

// Geyser is a Paper plugin: pressing it on a vanilla server has to say so instead of starting
// something that cannot work.
fn geyser_on_a_vanilla_server_says_why_it_cannot() {
    let (d, w) = window();
    let dir = d.path().join("data/servers/Paperless");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("server.jar"), b"not a real jar").unwrap();
    kokomc_core::localserver::write_kind(&dir, kokomc_core::localserver::Kind::Vanilla).unwrap();
    w.set_srv_name("Paperless".into());
    w.invoke_srv_geyser();
    assert_eq!(w.get_toast_text().as_str(), "geyser needs a Paper server");
    assert!(
        w.get_srv_status().contains("Paper"),
        "the status line has to say what to do instead: {}",
        w.get_srv_status()
    );
}

// Bedrock runs only from an APK the person imported. Handing it a text file must say what to pick
// instead of starting an import that cannot work, and a path that is not there must say that.
fn importing_something_that_is_not_an_apk_says_so() {
    let (d, w) = window();
    let txt = d.path().join("notes.txt");
    std::fs::write(&txt, b"not an apk").unwrap();
    w.invoke_bedrock_import(txt.display().to_string().into(), String::new().into());
    assert_eq!(
        w.get_bd_status().as_str(),
        "that file is not an .apk: pick the .apk you downloaded from Google Play"
    );
    w.invoke_bedrock_import(
        d.path().join("gone.apk").display().to_string().into(),
        String::new().into(),
    );
    assert_eq!(
        w.get_bd_status().as_str(),
        "that file does not exist: use browse to find your APK"
    );
}

// Mojang's EULA has to be accepted before a server may run, and the refusal has to say which step is
// missing rather than leaving a start button that does nothing.
/// One server job at a time: a second press while one is in flight answers with the job that is
/// running rather than starting a second child that would take the first one's stop away and write
/// the same server.jar.part twice.
/// An armed delete says what it would take: the worlds and mods by count, and that it cannot be
/// undone. The button alone read "delete, worlds too" with no idea whether that was two worlds and
/// nine mods or nothing worth keeping.
fn an_armed_delete_says_what_it_will_take() {
    let both = super::del_note("fab", 2, 9, 3);
    assert!(both.contains("delete fab and everything in it"), "{both}");
    assert!(both.contains("2 worlds, 9 mods"), "{both}");
    assert!(
        !both.contains("cannot be undone"),
        "a delete with a backup to restore from is not the irreversible one: {both}"
    );
    // The zips on the backups page survive a delete, and the note says so before the press.
    assert!(
        both.contains("3 backups of it stay on the backups page"),
        "{both}"
    );
    let one = super::del_note("fab", 1, 1, 1);
    assert!(one.contains("1 world, 1 mod."), "{one}");
    assert!(one.contains("One backup of it stays"), "{one}");
    let none = super::del_note("fab", 0, 0, 0);
    assert!(
        !none.contains(':'),
        "no list to read when there is nothing in it: {none}"
    );
    assert!(none.contains("cannot be undone"), "{none}");
    assert!(
        none.contains("There is no backup of it, so this cannot be undone"),
        "{none}"
    );
    let empty = super::del_note("fab", 0, 0, 2);
    assert!(empty.contains("2 backups of it stay"), "{empty}");
}

fn a_second_server_job_says_one_is_already_running() {
    for &(arg, word) in &[
        ("setup", "a set up"),
        ("start", "the server"),
        ("geyser", "a geyser install"),
    ] {
        let line = super::srv_busy(arg);
        assert!(line.contains(word), "{arg}: {line}");
        assert!(line.contains("wait for it to finish"), "{arg}: {line}");
    }
}

fn starting_a_server_without_the_eula_says_so() {
    let (d, w) = window();
    let dir = d.path().join("data/servers/Paperless");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("server.jar"), b"not a real jar").unwrap();
    kokomc_core::localserver::write_kind(&dir, kokomc_core::localserver::Kind::Vanilla).unwrap();
    w.set_srv_name("Paperless".into());
    w.invoke_srv_start();
    assert_eq!(
        w.get_toast_text().as_str(),
        "accept the Minecraft EULA first"
    );
}

// One server-page state, with the name in the field free and no server behind it unless a test
// says otherwise. The walks below read as states this way rather than as argument lists.
fn st<'a>(
    running: bool,
    eula: bool,
    ready: bool,
    kind: &'a str,
    version: &'a str,
    newest: &'a str,
    existing: &'a str,
) -> super::ServerState<'a> {
    super::ServerState {
        running,
        eula,
        ready,
        kind,
        name: "local",
        version,
        newest,
        existing,
    }
}

// The line under the server buttons has to name the gate actually holding them. With a server
// running, ticking the EULA would not light set up, so the running line has to come first and
// must not mention the EULA at all. This is the check that would have caught the wrong order.
#[test]
fn the_server_page_names_the_gate_holding_the_buttons() {
    let run = super::srv_hint(st(true, false, true, "paper", "1.21.8", "", ""));
    assert!(run.contains("running"), "{run}");
    assert!(run.contains("stop"), "it must say where to stop it: {run}");
    assert!(
        !run.contains("EULA"),
        "the EULA is not what holds the button while a server runs: {run}"
    );
    // geyser is not one of the buttons a running server holds: it only writes plugins/, which the
    // server reads at start, so the line has to say it can be added now and when it takes effect.
    assert!(
        run.contains("geyser can be added now"),
        "a running server must not mute geyser: {run}"
    );
    assert!(
        run.contains("next start"),
        "it has to say when geyser takes effect: {run}"
    );
    // ...and only on a Paper server, because that is the only kind geyser installs into.
    let vanilla_run = super::srv_hint(st(true, true, true, "vanilla", "1.21.8", "", ""));
    assert!(
        !vanilla_run.contains("geyser can be added"),
        "a vanilla server cannot take geyser, running or not: {vanilla_run}"
    );

    let eula = super::srv_hint(st(false, false, true, "paper", "1.21.8", "", ""));
    assert!(eula.contains("EULA") && eula.contains("set up"), "{eula}");

    let ready = super::srv_hint(st(false, true, false, "paper", "1.21.8", "", ""));
    assert!(ready.contains("press set up"), "{ready}");

    let kind = super::srv_hint(st(false, true, true, "vanilla", "1.21.8", "", ""));
    assert_eq!(kind, "geyser is for Paper servers; this one is vanilla.");

    // The one state with nothing muted says nothing.
    assert_eq!(
        super::srv_hint(st(false, true, true, "paper", "1.21.8", "", "")),
        ""
    );

    // set up checks the version before it checks the EULA, so an empty field is the first gate a
    // person meets there, and a line sending them to set up would only raise a toast.
    let nover = super::srv_hint(st(false, false, false, "paper", "", "", ""));
    assert!(nover.contains("needs a Minecraft version"), "{nover}");
    assert!(
        !nover.contains("press set up"),
        "set up would only raise a toast with an empty version: {nover}"
    );
    assert!(
        !nover.contains("newest"),
        "newest is muted with no cached list, so it cannot be offered: {nover}"
    );

    // With a cached list an empty field means somebody cleared it, so newest is a real way to fill
    // it and the line names the version it would use.
    let newest = super::srv_hint(st(false, false, false, "paper", "  ", "26.4.1", ""));
    assert!(newest.contains("press newest to use 26.4.1"), "{newest}");

    // A name that already has a server on another version is a replacement, not a new server, and
    // the line has to say what that costs: the world stays and the older version cannot open it
    // again. It also has to name both versions and both ways out.
    let replace = super::srv_hint(st(false, true, true, "paper", "26.4.1", "26.4.1", "1.21.8"));
    assert!(
        replace.contains("would replace the local server"),
        "{replace}"
    );
    assert!(
        replace.contains("1.21.8") && replace.contains("26.4.1"),
        "{replace}"
    );
    assert!(replace.contains("cannot open it again"), "{replace}");
    assert!(
        replace.contains("another name") || replace.contains("change the name"),
        "{replace}"
    );
    // The same version is a repair, not a replacement: nothing to warn about.
    let repair = super::srv_hint(st(false, true, true, "paper", "1.21.8", "1.21.8", "1.21.8"));
    assert!(!repair.contains("would replace"), "{repair}");

    // Every state that mutes a button has a line: a muted button with no line is the dead end.
    for &(running, eula, ready, kind) in &[
        (true, false, false, "paper"),
        (true, true, true, "paper"),
        (false, false, false, "paper"),
        (false, true, false, "paper"),
        (false, true, true, "vanilla"),
    ] {
        assert!(
            !super::srv_hint(st(running, eula, ready, kind, "1.21.8", "", "")).is_empty(),
            "a muted button with no line: {running} {eula} {ready} {kind}"
        );
    }
}

// A line under a button row is an instruction, and an instruction to do something already done is
// the defect that cost two releases in one day: "type a version" beside a filled field, then
// "press newest" about the version the page had just filled in itself. This walks every state the
// page can be in and holds each line to the state it appears in: if the line names a step, the
// state that makes that step necessary has to be the state on screen.
#[test]
fn a_hint_only_names_a_step_that_is_still_missing() {
    for &running in &[false, true] {
        for &eula in &[false, true] {
            for &ready in &[false, true] {
                for kind in ["paper", "vanilla"] {
                    for version in ["", "1.21.8"] {
                        for newest in ["", "26.4.1"] {
                            for existing in ["", "1.21.8"] {
                                let line = super::srv_hint(st(
                                    running, eula, ready, kind, version, newest, existing,
                                ));
                                let at = format!(
                                    "running={running} eula={eula} ready={ready} kind={kind} \
                                     version={version:?} newest={newest:?} existing={existing:?}: {line}"
                                );
                                // Asking for a version is only necessary while the field is empty.
                                if line.contains("needs a Minecraft version") {
                                    assert!(
                                        version.is_empty(),
                                        "it asks for a version the field already holds: {at}"
                                    );
                                }
                                // newest can only fill an empty field, and only from a cached list,
                                // and it has to name the version it would put there.
                                if line.contains("press newest") {
                                    assert!(
                                        version.is_empty(),
                                        "newest offered for a field that already holds a version: {at}"
                                    );
                                    assert!(
                                        !newest.is_empty(),
                                        "newest offered with nothing to pick from: {at}"
                                    );
                                    assert!(
                                        line.contains(newest),
                                        "it must name the version newest would use: {at}"
                                    );
                                }
                                // A replacement warning is only necessary when there is a server on
                                // another version, and it has to carry the part that cannot be undone.
                                if line.contains("would replace") {
                                    assert!(
                                        !running && eula && !version.is_empty(),
                                        "a replacement warned about in a state that cannot replace: {at}"
                                    );
                                    assert!(
                                        !existing.is_empty() && existing != version,
                                        "a replacement warned about with nothing to replace: {at}"
                                    );
                                    assert!(
                                        line.contains("cannot open it again"),
                                        "it must say the world cannot go back: {at}"
                                    );
                                }
                                // set up checks the version first and is muted while a server runs,
                                // so no line may send a person to it in either of those states.
                                if line.contains("press set up") {
                                    assert!(!running, "set up is muted while a server runs: {at}");
                                    assert!(
                                        !version.is_empty(),
                                        "set up would only raise a toast here: {at}"
                                    );
                                }
                                if line.contains("tick accept") {
                                    assert!(!eula, "it asks for a tick already there: {at}");
                                }
                                if line.contains("press stop") {
                                    assert!(running, "it says stop with nothing running: {at}");
                                }
                                if line.contains("geyser can be added now") {
                                    assert!(
                                        running && ready && kind == "paper",
                                        "geyser offered in a state that cannot take it: {at}"
                                    );
                                }
                                if line.contains("geyser is for Paper") {
                                    assert!(
                                        kind != "paper"
                                            && !running
                                            && ready
                                            && eula
                                            && !version.is_empty(),
                                        "the kind line in a state it does not describe: {at}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// The line and the buttons under it are one control surface. A muted button has to be the one the
// line names, and the line may not name a step whose button is already live. 0.1.98 fixed the line
// and left set up pressable with an empty version, so the page said "needs a version" above a
// button that raised a toast: the same fault, one element to the right.
#[test]
fn every_button_agrees_with_the_line_under_it() {
    for &running in &[false, true] {
        for &eula in &[false, true] {
            for &ready in &[false, true] {
                for kind in ["paper", "vanilla"] {
                    for version in ["", "1.21.8"] {
                        for newest in ["", "26.4.1"] {
                            for existing in ["", "1.21.8"] {
                                let line = super::srv_hint(st(
                                    running, eula, ready, kind, version, newest, existing,
                                ));
                                let set_up = super::srv_set_up_enabled(st(
                                    running, eula, false, "paper", version, "", existing,
                                ));
                                let geyser = super::srv_geyser_enabled(ready, kind);
                                let start = super::srv_start_enabled(running, ready);
                                let at = format!(
                                    "running={running} eula={eula} ready={ready} kind={kind} \
                                     version={version:?} newest={newest:?} existing={existing:?}: {line}"
                                );

                                // set up is live only when it has everything it checks.
                                assert_eq!(
                                    set_up,
                                    !running
                                        && eula
                                        && !version.trim().is_empty()
                                        && (existing.trim().is_empty()
                                            || existing.trim() == version.trim()),
                                    "set up is live in a state it cannot act in: {at}"
                                );
                                // ...and while it is muted, the line has to name what is missing.
                                if !set_up && !running {
                                    if version.trim().is_empty() {
                                        assert!(
                                            line.contains("needs a Minecraft version"),
                                            "set up is muted and the line does not say why: {at}"
                                        );
                                    } else if !existing.trim().is_empty()
                                        && existing.trim() != version.trim()
                                    {
                                        assert!(
                                            line.contains("would replace"),
                                            "set up is muted on a replacement the line does not name: {at}"
                                        );
                                    } else {
                                        assert!(
                                            line.contains("EULA"),
                                            "set up is muted on the EULA and the line does not say so: {at}"
                                        );
                                    }
                                }
                                if set_up {
                                    assert!(
                                        !line.contains("needs a Minecraft version")
                                            && !line.contains("tick accept")
                                            && !line.contains("would replace"),
                                        "the line asks for what is already there: {at}"
                                    );
                                }
                                if running {
                                    assert!(!set_up, "set up is live while a server runs: {at}");
                                    assert!(
                                        line.contains("set up is muted"),
                                        "the line does not say set up is muted: {at}"
                                    );
                                    assert!(start, "start has to be live as stop: {at}");
                                }
                                if !running && !ready {
                                    assert!(
                                        !start && !geyser,
                                        "start or geyser live with no server: {at}"
                                    );
                                    if !version.trim().is_empty() {
                                        assert!(
                                            line.contains("press set up"),
                                            "the line does not name set up as the way to a server: {at}"
                                        );
                                    }
                                }
                                // geyser is explained only when nothing more urgent holds the page: a
                                // line names the gate a person meets first, so with set up muted on
                                // the version, the EULA or a replacement, the kind of server waits
                                // its turn.
                                if !running && ready && !geyser && set_up {
                                    assert!(
                                        line.contains("geyser is for Paper"),
                                        "geyser is muted and the line does not say why: {at}"
                                    );
                                }
                                if geyser {
                                    assert!(
                                        !line.contains("geyser is for Paper"),
                                        "the line explains a mute that is not there: {at}"
                                    );
                                }
                                // A state with every button live says nothing at all.
                                if set_up && geyser && start && !running {
                                    assert_eq!(
                                        line, "",
                                        "nothing is muted, so there is nothing to say: {at}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// Cancelling an install has to say what happened to what it was building, and it must never
// decide that from a difference between two directory listings: an instance somebody made while
// the install ran would be in that difference. Only the id the importer itself printed may be
// removed, and without it nothing is.
#[test]
fn cancelling_an_install_says_what_it_did_to_the_instance() {
    let d = tempfile::tempdir().unwrap();
    let layout = Layout::new(d.path().join("data"));
    let started = std::time::Instant::now();
    let mut i = super::Install {
        id: 1,
        state: "installing".into(),
        name: "cobblemon".into(),
        pid: 1,
        started,
        before: Default::default(),
        creates_instance: true,
        owned: None,
        detail: "12 of 40 files".into(),
        spec: None,
    };

    // The importer never named a folder and nothing appeared in the list: nothing is removed, and
    // the line says nothing was left rather than sending someone to delete a folder that is not
    // there.
    let no_owner = super::cancel_import_note(&i, &layout, "8 s");
    assert!(
        no_owner.contains("nothing was left behind") && no_owner.contains("12 of 40 files"),
        "it has to say where it stopped and that nothing was left: {no_owner}"
    );

    // Something did appear while the import ran and the importer never named it: it is not the
    // app's to delete, so it stays, and the line points at the list instead of at a folder the app
    // cannot prove it owns.
    let mine = layout.instances().join("made-while-it-ran");
    std::fs::create_dir_all(&mine).unwrap();
    let unknown = super::cancel_import_note(&i, &layout, "8 s");
    assert!(
        unknown.contains("may be unfinished") && unknown.contains("instance list"),
        "an unnamed folder is left alone and named as a maybe: {unknown}"
    );
    assert!(
        mine.exists(),
        "a folder the app cannot name is never removed, whoever made it"
    );
    std::fs::remove_dir_all(&mine).unwrap();

    // A named instance that had not been written yet: say so, do not claim a removal.
    i.owned = Some("cobblemon-official".into());
    let nothing = super::cancel_import_note(&i, &layout, "8 s");
    assert!(
        nothing.contains("nothing had been written"),
        "an empty folder is not a removed instance: {nothing}"
    );

    // A named instance that is there is the one that gets removed, and the line says it.
    let dir = layout.instances().join("cobblemon-official");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("server.jar"), b"half").unwrap();
    let removed = super::cancel_import_note(&i, &layout, "8 s");
    assert!(
        removed.contains("was removed"),
        "the instance the importer named has to go: {removed}"
    );
    assert!(
        !dir.exists(),
        "the folder is still there after the note said it went"
    );

    // An import into an instance that already existed keeps it, whatever it wrote.
    let mut keep = i.clone();
    keep.creates_instance = false;
    keep.name = "Survival".into();
    let kept = super::cancel_import_note(&keep, &layout, "8 s");
    assert!(
        kept.contains("Survival") && kept.contains("still there"),
        "an existing instance is never the app's to delete: {kept}"
    );
}

// A version that needs a newer Java than the machine has is offered as "newest" today, and the
// only sign of trouble is a status line after it has failed. The page has to say it where the
// version is chosen, and it has to say when it cannot know rather than implying all is well.
#[test]
fn the_server_page_names_the_java_a_version_needs() {
    let short = super::srv_java_note("26.4", Some(25), Some(21));
    assert!(short.contains("Java 25"), "{short}");
    assert!(short.contains("Java 21"), "{short}");
    assert!(short.contains("fetches"), "{short}");

    // Fine: the page stays quiet.
    assert_eq!(super::srv_java_note("1.21.8", Some(21), Some(21)), "");
    assert_eq!(super::srv_java_note("1.16.5", Some(8), Some(21)), "");

    // The installed Java could not be read: say so, do not imply the version will run.
    let unknown = super::srv_java_note("26.4", Some(25), None);
    assert!(unknown.contains("could not read"), "{unknown}");
    assert!(unknown.contains("unknown"), "{unknown}");

    // The requirement could not be established: say that too.
    let unclear = super::srv_java_note("27.0", None, Some(21));
    assert!(unclear.contains("cannot tell"), "{unclear}");
    assert!(unclear.contains("newest Java here"), "{unclear}");
    let both = super::srv_java_note("24w14a", None, None);
    assert!(
        both.contains("cannot tell") && both.contains("could not read"),
        "{both}"
    );

    // Nothing chosen yet, nothing said.
    assert_eq!(super::srv_java_note("  ", Some(25), Some(21)), "");
}

// The child says which Java it started on. The page used that to keep showing "starting it fetches
// Adoptium Temurin 25 once" while the server was already running on that fetched Java.
#[test]
fn the_start_line_names_the_java_the_server_runs_on() {
    let (major, path) = super::java_from_start_line(
        "starting with Java 25 (/data/tmp/w5/java/temurin-25/bin/java)",
    )
    .expect("a start line");
    assert_eq!(major, 25);
    assert!(path.ends_with("temurin-25/bin/java"), "{path}");
    assert_eq!(
        super::java_from_start_line("no Java 25 on this machine, fetching"),
        None
    );
    assert_eq!(super::java_from_start_line("starting with Java"), None);
    assert_eq!(super::java_from_start_line(""), None);
}

// The palette listed the pages in an order the rail does not use, and never offered the server
// page at all. With nothing typed it is the way around the app, so it has to be the rail's order,
// and every rail page has to be in it.
#[test]
fn the_palette_follows_the_rail_and_reaches_every_page() {
    let dir = std::env::temp_dir().join("kokomc-palette-test");
    let _ = std::fs::create_dir_all(&dir);
    let layout = kokomc_core::layout::Layout::new(dir);
    let pages = super::palette_entries(&layout, "");
    assert_eq!(
        pages,
        vec![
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
    );

    // Typed: what starts with the words comes before what merely contains them.
    let typed = super::palette_entries(&layout, "go to s");
    assert_eq!(typed.first().map(String::as_str), Some("go to server"));
    assert!(typed.contains(&"go to settings".to_string()), "{typed:?}");
}

// Delete from the palette keeps the instance page's rule: the first press only arms it, and the
// palette asks in its own list rather than opening another page for the confirmation.
fn the_palette_deletes_on_the_second_press_only() {
    let (_d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    assert_eq!(w.get_instances().row_count(), 1);

    w.invoke_palette_query("delete surv".into());
    let first: Vec<String> = w
        .get_palette_items()
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(first, vec!["delete Survival"]);
    w.invoke_palette_run(0);

    // One press: the instance is still there and the palette is asking.
    assert_eq!(
        w.get_instances().row_count(),
        1,
        "one press must not delete"
    );
    assert!(w.get_pal_open(), "the palette asks in place");
    let ask: Vec<String> = w
        .get_palette_items()
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(ask, vec!["sure: delete Survival"]);

    // The page's rule is that the second press comes at least 700ms later.
    std::thread::sleep(std::time::Duration::from_millis(750));
    w.invoke_palette_run(0);
    assert_eq!(w.get_instances().row_count(), 0, "the second press deletes");
}

// A request waiting behind a game is not doing nothing: its files are being fetched beside the
// game, and the row has to say which of the two it is. "queued" beside a fetch in flight would
// be the same lie as "ran 3 s" beside a game that never started.
fn a_waiting_row_says_whether_it_is_fetching_or_waiting() {
    let idle = super::queue_row_words(0, None);
    assert_eq!(idle.0, "queued");
    assert_eq!(idle.1, "next");
    let third = super::queue_row_words(2, None);
    assert_eq!(third.0, "queued");
    assert_eq!(
        third.1, "3 in line",
        "where it stands in the line, counted from one"
    );
    let fetching = super::Preparing {
        id: "a".into(),
        pid: 1,
        ready: false,
        detail: "3843/3948 files, 827.2 MB of 917.7 MB · assets".into(),
    };
    let row = super::queue_row_words(0, Some(&fetching));
    assert_eq!(
        row.0, "fetching",
        "a fetch in flight is not a row that is only queued"
    );
    assert_eq!(row.1, "3843/3948 files, 827.2 MB of 917.7 MB · assets");
    let bare = super::Preparing {
        id: "a".into(),
        pid: 1,
        ready: false,
        detail: String::new(),
    };
    assert_eq!(
        super::queue_row_words(0, Some(&bare)).1,
        "getting its files ready",
        "before the first line there is still something to say"
    );
    let ready = super::Preparing {
        id: "a".into(),
        pid: 1,
        ready: true,
        detail: "stale line".into(),
    };
    let row = super::queue_row_words(0, Some(&ready));
    assert_eq!(row.0, "ready");
    assert_eq!(
        row.1, "starts when the game stops",
        "a fetched row says what it is waiting for, not what it finished doing"
    );
}

// When a game ends the slot goes to the head of the line: at once if its files are fetched,
// after its own fetch if that is still running, and never to something that is not the head.
fn the_slot_goes_to_the_head_of_the_line() {
    let q = vec!["a".to_string(), "b".to_string()];
    assert_eq!(
        super::after_game_ends(&q, None),
        super::Next::Start("a".to_string()),
        "nothing fetching: the head starts now"
    );
    let fetching = super::Preparing {
        id: "a".into(),
        pid: 1,
        ready: false,
        detail: String::new(),
    };
    assert_eq!(
        super::after_game_ends(&q, Some(&fetching)),
        super::Next::WaitForFiles("a".to_string()),
        "a head still fetching starts when its fetch is done, not before"
    );
    let ready = super::Preparing {
        id: "a".into(),
        pid: 1,
        ready: true,
        detail: String::new(),
    };
    assert_eq!(
        super::after_game_ends(&q, Some(&ready)),
        super::Next::Start("a".to_string())
    );
    let other = super::Preparing {
        id: "b".into(),
        pid: 1,
        ready: true,
        detail: String::new(),
    };
    assert_eq!(
        super::after_game_ends(&q, Some(&other)),
        super::Next::Start("a".to_string()),
        "a fetch for something else does not take the slot from the head"
    );
    assert_eq!(super::after_game_ends(&[], None), super::Next::Nothing);
}

// A launch cancelled while it was still fetching said "ran 3 s" beside a game that never started.
fn a_cancelled_fetch_does_not_read_as_play_time() {
    assert_eq!(
        super::end_note(true, true, false, "", "3 s"),
        "stopped after 3 s"
    );
    assert_eq!(
        super::end_note(true, true, true, "", "42 s"),
        "ran 42 s",
        "stopped after the game was up is time played"
    );
    assert_eq!(
        super::end_note(true, false, true, "", "1 min 16 s"),
        "ran 1 min 16 s",
        "a game that ended by itself keeps the plain word"
    );
    let crashed = super::end_note(false, false, false, "note: one\nerror: no java here", "2 s");
    assert!(crashed.contains("no java here"), "{crashed}");
}

// Play on the game that is already running must not queue a second copy of it. The old path put
// it in the line, and a second copy of the same game would have started when the first stopped.
fn play_on_the_running_game_says_so() {
    let (_d, w) = window();
    w.invoke_add_offline("Steve".into());
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    let id = w.get_instances().row_data(0).unwrap().id.to_string();
    w.set_running_id(id.clone().into());
    w.invoke_play(id.clone().into());
    assert_eq!(
        w.get_queue_rows().row_count(),
        0,
        "the running game is not a request to start a second copy of itself"
    );
    assert_eq!(
        w.get_toast_text().as_str(),
        format!("{id} is already running"),
        "and it says why nothing happened"
    );
    assert_eq!(w.get_running_id().as_str(), id.as_str());
}

// A row that runs out of width gives up words before numbers, and never a button. The counts go to
// the shortest form that is still true; "files" and "of" are the words that go.
fn the_counts_get_short_before_a_button_does() {
    assert_eq!(
        super::compact_counts("3938/3948 files, 878.1 MB of 917.7 MB"),
        "3938/3948 · 878/917 MB"
    );
    assert_eq!(
        super::compact_counts("13/3948 files, 3.6 MB of 917.7 MB"),
        "13/3948 · 3/917 MB"
    );
    assert_eq!(
        super::compact_counts("3948/3948 files, 917.7 MB of 917.7 MB"),
        "3948/3948 · 917/917 MB"
    );
    // Nothing to shorten keeps what it has, and a form it does not recognise is left alone rather
    // than mangled into something that is not true.
    assert_eq!(
        super::compact_counts("starting the game"),
        "starting the game"
    );
    assert_eq!(super::compact_counts("12 files"), "12");
    // A launch line says "downloaded" in front of the counts, and a row has no room for the word.
    assert_eq!(
        super::compact_counts("downloaded 3941/3948 files, 882.6 MB of 917.7 MB"),
        "3941/3948 · 882/917 MB"
    );
    // The widest real case: a total over a gigabyte, with a decimal on both sides.
    assert_eq!(
        super::compact_counts("1234/3948 files, 1024.3 MB of 1301.9 MB"),
        "1234/3948 · 1024/1301 MB"
    );
}

// An activity row names the instance rather than "launch <id>": at 760 the word "launch" cost seven
// characters of a name that was already down to six. An id with no instance behind it still has to
// name something, and the id is all there is.
fn an_activity_row_falls_back_to_the_id_it_cannot_name() {
    let dir = tempfile::tempdir().unwrap();
    let layout = Layout::new(dir.path().join("data"));
    assert_eq!(super::row_name(&layout, "ghost"), "ghost");
}

/// A child that inherited SIGINT as ignored is still stopped. Cancel used to send only SIGINT, so a
/// process whose parent masked it kept downloading while the app said "stopped" and removed the
/// folder it was still writing into.
#[cfg(unix)]
#[test]
fn stopping_a_child_that_ignores_sigint_still_stops_it() {
    use std::time::{Duration, Instant};
    let mut child = std::process::Command::new("sh")
        .arg("-c")
        .arg("trap '' INT; exec sleep 60")
        .spawn()
        .expect("spawn a child that ignores SIGINT");
    let pid = child.id();
    std::thread::sleep(Duration::from_millis(300));
    let t0 = Instant::now();
    assert!(
        super::stop_process(pid),
        "stop_process reported the child still running"
    );
    assert!(
        super::process_gone(pid),
        "the child was still there after stop_process"
    );
    assert!(
        t0.elapsed() < Duration::from_secs(6),
        "stopping took {:?}",
        t0.elapsed()
    );
    // Reap it so the test leaves nothing behind.
    let _ = child.wait();
}

// A failed import must not vanish. The sentence already exists in `import_end_message`; it used to
// be thrown away with the row, so a failed install left nothing on the page and a half-built folder
// in the list. Cleanup after a failure is gated on ownership: only the folder the importer itself
// named may go, and an instance that was there before it - or the destination of an add-to-existing
// job - is never cleanup's business.
fn a_failed_import_keeps_its_row_and_removes_only_its_own_folder() {
    let (d, w) = window();
    let layout = Layout::new(d.path().join("data"));
    w.invoke_create_instance("Keeper".into(), "1.21.1".into(), "vanilla".into());
    let keeper = (0..w.get_instances().row_count())
        .filter_map(|i| w.get_instances().row_data(i))
        .find(|r| r.name == "Keeper")
        .map(|r| r.id.to_string())
        .expect("the keeper instance");
    let keeper_dir = layout.instances().join(&keeper);
    assert!(keeper_dir.exists(), "the fixture instance is on disk");

    let owned = layout.instances().join("broken-1");
    std::fs::create_dir_all(owned.join("minecraft").join("mods")).unwrap();
    std::fs::write(owned.join("instance.cfg"), "name = broken-1\n").unwrap();
    std::fs::write(
        owned.join("minecraft").join("mods").join("big.jar.part"),
        b"half",
    )
    .unwrap();

    let mut before = std::collections::BTreeSet::new();
    before.insert(keeper.clone());
    let install = Install {
        id: 7,
        state: "installing".to_string(),
        name: "broken-1".to_string(),
        pid: 0,
        started: std::time::Instant::now(),
        before: before.clone(),
        creates_instance: true,
        owned: Some("broken-1".to_string()),
        detail: "1.0 of 12.6 MB".to_string(),
        spec: None,
    };

    let note = failed_import_note(&install, &layout, "http 404 for mods/big.jar");
    assert!(
        note.starts_with("http 404"),
        "the sentence starts at the reason, not at the state word the row already shows: {note}"
    );
    assert!(!owned.exists(), "the folder it named was removed");
    assert!(
        keeper_dir.exists(),
        "an instance it did not create was left alone"
    );

    let add = Install {
        id: 8,
        state: "installing".to_string(),
        name: "Keeper".to_string(),
        pid: 0,
        started: std::time::Instant::now(),
        before,
        creates_instance: false,
        owned: None,
        detail: String::new(),
        spec: None,
    };
    let note = failed_import_note(&add, &layout, "the download stopped");
    assert!(
        keeper_dir.exists(),
        "an add-to-existing job keeps its destination"
    );
    assert!(
        note.contains("is still there"),
        "the sentence says the instance stays: {note}"
    );
    let kept = note
        .find("a half-downloaded file is kept")
        .unwrap_or(usize::MAX);
    let stays = note.find("is still there").unwrap_or(usize::MAX);
    assert!(
        kept < stays,
        "the kept-file clause comes before the instance clause, so a narrow column still shows it: {note}"
    );

    let installs: Installs = std::sync::Arc::new(std::sync::Mutex::new(vec![install]));
    imp_fail(&w, &installs, &layout, 7, &note);
    let rows = w.get_imp_rows();
    assert_eq!(rows.row_count(), 1, "a failed import keeps its row");
    let row = rows.row_data(0).unwrap();
    assert_eq!(row.state.as_str(), "failed");
    assert!(
        !row.detail.as_str().starts_with("failed"),
        "the state column already says failed, so the sentence does not repeat it: {}",
        row.detail
    );
    assert!(
        row.detail.as_str().contains("the download stopped"),
        "the row carries the reason: {}",
        row.detail
    );
    assert!(
        row.detail
            .as_str()
            .contains("a half-downloaded file is kept"),
        "the clause about the kept file is in the row, after the reason: {}",
        row.detail
    );
    assert!(
        row.detail.as_str().contains("so a retry resumes it"),
        "the sentence says what the kept file is for, and the button carries the rest: {}",
        row.detail
    );
    assert_eq!(
        row.action.as_str(),
        "dismiss",
        "a failed row's button dismisses the row, because nothing is running to cancel"
    );
}

// The play button with nothing signed in used to show the command line's own error, so the window
// asked a person to type `kokomc login` or `kokomc account add-offline NAME`. The window has both
// paths on the accounts page; its dialog says so, and names no command. The input is the sentence
// the command line actually prints, taken from launchcmd so the test cannot drift from it.
#[test]
fn the_no_account_dialog_speaks_window_not_shell() {
    let note = window_launch_note(crate::launchcmd::NO_ACCOUNT_NOTE);
    assert!(note.contains("accounts page"), "{note}");
    assert!(note.contains("local profile"), "{note}");
    for word in ["kokomc", "add-offline", "login`"] {
        assert!(
            !note.contains(word),
            "the window must not ask anyone to type a command, found {word:?} in {note:?}"
        );
    }
    // The same sentence with the proxy parenthetical the command line adds when a proxy is set.
    let with_proxy = format!(
        "{} {}",
        crate::launchcmd::NO_ACCOUNT_NOTE,
        crate::launchcmd::proxy_hint("http://127.0.0.1:8801")
    );
    let note = window_launch_note(&with_proxy);
    assert!(note.contains("http://127.0.0.1:8801"), "{note}");
    assert!(
        !note.contains("check it or clear it"),
        "the window has no field for the proxy, so it must not send anyone to a page that cannot change it: {note}"
    );
    // Any other launch error is left exactly as it came: only this one is the window's to reword.
    let other = "no Bedrock game files yet: open the bedrock page and pick a game folder";
    assert_eq!(window_launch_note(other), other);
}

// A pack's name is long and the list's version cell is narrow. A pack-imported instance read
// "1.21.4 - queued..." (the pack was called "queuedemo8-a"), which looks like a state and hid the
// loader the cell exists to show. The card keeps the pack name; the cell says the loader.
#[test]
fn the_list_cell_says_the_loader_not_the_pack_name() {
    use kokomc_core::instance::{Loader, LoaderKind};
    let d = tempfile::tempdir().unwrap();
    let mut cfg = InstanceConfig::new("packed", "1.21.4", Loader::default());
    cfg.loader.kind = LoaderKind::Fabric;
    cfg.loader.version = "0.20.1".into();
    let inst = Instance::create(d.path(), cfg).unwrap();
    std::fs::create_dir_all(inst.meta_dir()).unwrap();
    std::fs::write(
        inst.meta_dir().join("pack.json"),
        r#"{"format":"modrinth","name":"queuedemo8-a","version":"1.0.0","files":{}}"#,
    )
    .unwrap();
    let inst = Instance::load(&inst.dir).unwrap();
    let row = instance_row(&inst);
    assert_eq!(
        row.version_cell.as_str(),
        "1.21.4 \u{00b7} Fabric",
        "the list's cell carries the loader"
    );
    assert_eq!(
        row.loader.as_str(),
        "queuedemo8-a",
        "the card still says which pack made the instance"
    );
}

// The version box's suggestion list used to grow the sheet, which moved "create" down 59 pixels
// while the list was open: a person who typed a version and then clicked where the button had been
// hit the sheet's background and nothing happened at all. The list is drawn over the sheet now, so
// the button holds its place. The click itself is driven against the released binary rather than
// here, because "create" only comes live once a name has been typed into the sheet's box and the
// headless harness has no way to type into it.
fn the_version_list_does_not_move_the_create_button() {
    let (_d, w) = window();
    w.set_first_run(false);
    w.set_new_open(true);
    advance(100);
    let create = || {
        ElementHandle::find_by_accessible_label(&w, "create")
            .next()
            .expect("the sheet's create button")
    };
    let before = (create().absolute_position(), create().size());
    show_hits(&w, &version_fixture(), "1.21.1", 1);
    advance(100);
    assert_eq!(
        w.get_ver_hits().row_count(),
        4,
        "the version list did not open, so this proves nothing"
    );
    let after = (create().absolute_position(), create().size());
    assert_eq!(
        before.0.y, after.0.y,
        "the create button moved from y={} to y={} when the version list opened",
        before.0.y, after.0.y
    );
    assert_eq!(
        before.0.x, after.0.x,
        "the create button moved sideways when the version list opened"
    );
    assert_eq!(
        before.1.height, after.1.height,
        "the create button changed size when the version list opened"
    );
    // And the list still fits inside the sheet it floats over, which is what the growth was for.
    assert!(
        after.0.y + after.1.height <= 700.0,
        "the sheet's buttons fell outside the window"
    );
}

// An exact match is the only row that can be what was typed: typing "1.21.1" used to list 1.21.11
// and 1.21.10 above it, so the row a person meant was third and Enter took a version they did not
// type.
#[test]
fn an_exact_version_is_the_first_suggestion() {
    let m = version_fixture();
    let hits = version_hits(&m, "1.21.1", HIT_LIMIT);
    assert_eq!(
        hits.first().map(|(id, _)| id.as_str()),
        Some("1.21.1"),
        "the exact match is not first: {hits:?}"
    );
    // The prefix matches are still offered, after it.
    assert!(
        hits.iter().any(|(id, _)| id == "1.21.11"),
        "a prefix match disappeared: {hits:?}"
    );
}

/// The version list in the shape the service returns it: newest first, so 1.21.11 sits above
/// 1.21.1 in the file and an exact match has to be lifted over it.
fn version_fixture() -> kokomc_core::meta::mojang::Manifest {
    use kokomc_core::meta::mojang::{Latest, Manifest, ManifestEntry, VersionKind};
    let e = |id: &str, kind: VersionKind| ManifestEntry {
        id: id.to_string(),
        kind,
        url: String::new(),
        sha1: String::new(),
        release_time: String::new(),
    };
    Manifest {
        latest: Latest {
            release: "1.21.11".into(),
            snapshot: "1.21.11".into(),
        },
        versions: vec![
            e("1.21.11", VersionKind::Release),
            e("1.21.10", VersionKind::Release),
            e("1.21.1", VersionKind::Release),
            e("1.21.11-rc3", VersionKind::Snapshot),
            e("1.20.6", VersionKind::Release),
        ],
    }
}

// The download-only control fetches an instance's files and stops, so a person on a slow line does
// not have to watch a launch that opens the game at the end of it. The line under the header is the
// child's own progress and it ends by saying what happened. The child here prints what the real one
// prints (launchcmd's download_line: "downloaded 3/4 files, 12.0 of 20.0 MB | mods/sodium.jar") so
// the test reads the same shape the app does.
fn the_download_button_reports_what_the_child_said() {
    let (_d, w) = window();
    let layout =
        Layout::new(std::env::temp_dir().join(format!("kokomc-dl-{}", std::process::id())));
    let job: Rc<std::cell::RefCell<Option<DlJob>>> = Rc::new(std::cell::RefCell::new(None));
    let mut cmd = std::process::Command::new("/bin/sh");
    cmd.arg("-c").arg(
        "printf 'downloaded 3/4 files, 12.0 of 20.0 MB | mods/sodium.jar\\n' >&2; sleep 0.5; exit 0",
    );
    start_download(&w, &layout, "demo", job.clone(), cmd);
    assert!(
        w.get_d_dl_running(),
        "the button must say a fetch is running as soon as it starts"
    );
    let mut seen_progress = false;
    for _ in 0..60 {
        advance(300);
        std::thread::sleep(std::time::Duration::from_millis(20));
        if w.get_d_dl().as_str()
            == crate::gui::progress_detail(
                "downloaded 3/4 files, 12.0 of 20.0 MB | mods/sodium.jar",
            )
        {
            seen_progress = true;
        }
        if w.get_d_dl().as_str().starts_with("files ready") {
            break;
        }
    }
    assert!(
        seen_progress,
        "the child's progress line never reached the page: {:?}",
        w.get_d_dl()
    );
    assert_eq!(w.get_d_dl().as_str(), "files ready: demo");
    assert!(
        !w.get_d_dl_running(),
        "the button must come back once the fetch is done"
    );
    assert!(
        job.borrow().is_none(),
        "the finished job must be let go, or a second press would try to stop nothing"
    );

    // A child that fails says why, in the same line, and does not claim the files are ready.
    let mut cmd = std::process::Command::new("/bin/sh");
    cmd.arg("-c")
        .arg("printf 'error: no internet\\n' >&2; exit 1");
    start_download(&w, &layout, "demo2", job.clone(), cmd);
    for _ in 0..60 {
        advance(300);
        std::thread::sleep(std::time::Duration::from_millis(20));
        if w.get_d_dl().as_str().contains("did not finish") {
            break;
        }
    }
    assert_eq!(
        w.get_d_dl().as_str(),
        "the download for demo2 did not finish: no internet"
    );
    assert!(!w.get_d_dl_running());
}

#[test]
fn a_world_that_goes_away_behind_the_page_leaves_the_tab_and_the_count() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    super::create_instance(&layout, "Probe", "1.21.1", "vanilla").unwrap();
    let inst = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .next()
        .unwrap();
    let id = inst.id.clone();
    let saves = inst.game_dir().join("saves");
    for name in ["Alpha", "Beta"] {
        std::fs::create_dir_all(saves.join(name)).unwrap();
        std::fs::write(saves.join(name).join("level.dat"), b"x").unwrap();
    }
    w.invoke_open_instance(id.as_str().into());
    w.set_page(4);
    w.set_tab(2);
    advance(100);
    assert_eq!(w.get_d_worlds().row_count(), 2);

    // A world the game wrote during a session, or a folder deleted in a file manager, changes
    // nothing on the page until it is rebuilt: the tab kept the deleted world and the overview
    // kept the count it had before. The page compares the folders on disk with the rows it drew.
    std::fs::remove_dir_all(saves.join("Alpha")).unwrap();
    advance(2500);
    assert_eq!(w.get_d_worlds().row_count(), 1);
    assert_eq!(w.get_d_worlds().row_data(0).unwrap().a.as_str(), "Beta");
    assert_eq!(overview_row(&w, "worlds").as_str(), "1");

    // The played time is drawn from the config when the page opens, so the session that just
    // ended left the page saying "never". It is refreshed on the same pass.
    let mut again = Instance::load(&layout.instances().join(&id)).unwrap();
    again.config.play_time_secs = 3600;
    again.save().unwrap();
    advance(2500);
    assert_eq!(overview_row(&w, "played").as_str(), "1 h");
    assert!(w.get_d_info().as_str().contains("played 1 h"));
}

fn overview_row(w: &AppWindow, key: &str) -> String {
    (0..w.get_d_overview().row_count())
        .filter_map(|i| w.get_d_overview().row_data(i))
        .find(|r| r.a.as_str() == key)
        .map(|r| r.b.to_string())
        .unwrap_or_default()
}

#[test]
fn a_screenshot_that_lands_behind_the_page_shows_up() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    super::create_instance(&layout, "Probe", "1.21.1", "vanilla").unwrap();
    let inst = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .next()
        .unwrap();
    let id = inst.id.clone();
    let folder = inst.game_dir().join("screenshots");
    std::fs::create_dir_all(&folder).unwrap();
    w.invoke_open_instance(id.as_str().into());
    w.set_page(4);
    w.set_tab(4);
    advance(100);
    assert_eq!(w.get_d_shots().row_count(), 0);

    // A screenshot the game took during a session lands in the folder while the page is open. The
    // tab kept saying "no screenshots yet" until the page was rebuilt.
    image::RgbImage::from_pixel(8, 8, image::Rgb([40, 90, 160]))
        .save(folder.join("2026-12-30_18.40.00.png"))
        .unwrap();
    advance(2500);
    assert_eq!(w.get_d_shots().row_count(), 1);
}

#[test]
fn a_log_that_lands_behind_the_page_is_drawn() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    super::create_instance(&layout, "Probe", "1.21.1", "vanilla").unwrap();
    let inst = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .next()
        .unwrap();
    let id = inst.id.clone();
    let folder = inst.game_dir().join("logs");
    std::fs::create_dir_all(&folder).unwrap();
    w.invoke_open_instance(id.as_str().into());
    w.set_page(4);
    w.set_tab(3);
    advance(100);
    assert_eq!(w.get_d_log().as_str(), "");

    // The first launch writes the log while the page is open. The tab kept saying "no log yet"
    // and the share button stayed disabled.
    std::fs::write(
        folder.join("latest.log"),
        "[18:40:00] [main/INFO]: Setting user\n",
    )
    .unwrap();
    advance(2500);
    assert!(w.get_d_log().as_str().contains("Setting user"));
}

#[test]
fn a_mod_that_lands_behind_the_page_shows_up() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    super::create_instance(&layout, "Probe", "1.21.1", "vanilla").unwrap();
    let inst = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .next()
        .unwrap();
    let id = inst.id.clone();
    let folder = inst.mods_dir();
    std::fs::create_dir_all(&folder).unwrap();
    w.invoke_open_instance(id.as_str().into());
    w.set_page(4);
    w.set_tab(1);
    advance(100);
    assert_eq!(w.get_d_mods().row_count(), 0);

    // A jar dropped into the folder by hand, or by another tool, while the tab is open.
    std::fs::write(folder.join("probe.jar"), b"not really a jar").unwrap();
    advance(2500);
    assert_eq!(w.get_d_mods().row_count(), 1);
}

#[test]
fn a_runtime_that_goes_away_behind_the_page_leaves_the_list() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    let runtime = layout.java().join("temurin-21");
    std::fs::create_dir_all(runtime.join("bin")).unwrap();
    w.set_page(5);
    // The window drew its java list before this runtime existed, so the pass has to run once.
    advance(2500);
    assert_eq!(w.get_javas().row_count(), 1);

    // The command line can remove a runtime while the page is open.
    std::fs::remove_dir_all(&runtime).unwrap();
    advance(2500);
    assert_eq!(w.get_javas().row_count(), 0);
}

#[test]
fn a_launch_from_elsewhere_reaches_the_activity_page() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    super::create_instance(&layout, "Probe", "1.21.1", "vanilla").unwrap();
    let inst = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .next()
        .unwrap();
    w.set_page(7);
    // The page's own refresh runs when it is entered; let it finish before the test changes
    // anything, or the change is picked up by the entry refresh and proves nothing.
    advance(3000);
    assert_eq!(w.get_recent().row_count(), 0);

    // A launch through the command line writes the play time; the page kept its empty list.
    let mut again = Instance::load(&layout.instances().join(&inst.id)).unwrap();
    again.config.last_played = 1_893_456_000;
    again.save().unwrap();
    advance(2500);
    assert_eq!(w.get_recent().row_count(), 1);
}

#[test]
fn an_account_added_behind_the_page_shows_up() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    w.set_page(1);
    // The page's own entry work has to settle first, or its refresh picks up the change instead.
    advance(3000);
    assert_eq!(w.get_accounts().row_count(), 0);

    // `kokomc account add-offline` writes this file while the window is open. Nothing else in the
    // window ever re-read it: the page stayed empty until the app was restarted.
    std::fs::write(
        layout.accounts_file(),
        r#"{"accounts":[{"uuid":"3f0ca0c89f163b8792fbb626b9a1bb99","name":"Probe","kind":"offline"}],"active":"3f0ca0c89f163b8792fbb626b9a1bb99"}"#,
    )
    .unwrap();
    advance(2500);
    assert_eq!(w.get_accounts().row_count(), 1);
}

#[test]
fn a_server_set_up_behind_the_page_shows_up() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    w.set_page(8);
    advance(3000);
    assert_eq!(w.get_srv_list().row_count(), 0);

    // `kokomc local-server setup` puts a server.jar there while the page is open.
    let s = layout.root().join("servers").join("beta");
    std::fs::create_dir_all(&s).unwrap();
    std::fs::write(s.join("server.jar"), b"x").unwrap();
    advance(2500);
    assert_eq!(w.get_srv_list().row_count(), 1);
}

#[test]
fn the_delete_note_counts_a_world_that_lands_while_it_is_armed() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    super::create_instance(&layout, "Probe", "1.21.1", "vanilla").unwrap();
    let inst = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .next()
        .unwrap();
    let id = inst.id.clone();
    let saves = inst.game_dir().join("saves");
    std::fs::create_dir_all(saves.join("Alpha")).unwrap();
    std::fs::write(saves.join("Alpha").join("level.dat"), b"x").unwrap();
    w.invoke_open_instance(id.as_str().into());
    w.set_page(4);
    w.set_tab(0);
    advance(100);
    w.invoke_delete_instance();
    advance(100);
    assert!(w.get_d_del_confirm());
    assert!(w.get_d_del_note().as_str().contains("1 world"));

    // A world lands while the button is armed: the note is the number a person reads before an
    // action that cannot be undone, so it has to be counted again.
    std::fs::create_dir_all(saves.join("Beta")).unwrap();
    std::fs::write(saves.join("Beta").join("level.dat"), b"x").unwrap();
    advance(2500);
    assert!(w.get_d_del_note().as_str().contains("2 worlds"));
}

// The settings page promises "offline mode (no network at all)". On 0.1.146 the only caller of
// allows_network in the tree was the command line's mod commands, so the window asked nowhere:
// check now went to GitHub with offline mode on and answered "up to date". Every path that can
// reach out asks net_refusal at the moment it is pressed, and every refusal names the setting.
#[test]
fn offline_mode_refuses_every_purpose_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let layout = Layout::new(dir.path().join("data"));
    std::fs::create_dir_all(layout.root()).unwrap();
    let purposes = [
        kokomc_core::settings::NetPurpose::UpdateCheck,
        kokomc_core::settings::NetPurpose::VersionManifest,
        kokomc_core::settings::NetPurpose::ModApis,
        kokomc_core::settings::NetPurpose::SignIn,
        kokomc_core::settings::NetPurpose::JavaRuntime,
        kokomc_core::settings::NetPurpose::ServerFiles,
        kokomc_core::settings::NetPurpose::GameFiles,
        kokomc_core::settings::NetPurpose::ServerQuery,
    ];
    for purpose in purposes {
        assert!(
            super::net_refusal(&layout, purpose).is_none(),
            "nothing is refused while offline mode is off: {purpose:?}"
        );
    }
    // Read at the press, not at the draw: writing the file is enough, no window is rebuilt.
    std::fs::write(layout.settings_file(), "offline_mode = true\n").unwrap();
    for purpose in purposes {
        let why = super::net_refusal(&layout, purpose).expect("refused in offline mode");
        assert!(why.contains("offline mode is on"), "{why}");
        assert!(
            !why.contains("error sending") && !why.contains("failed"),
            "a refusal names the setting rather than passing on a network error: {why}"
        );
    }
}

// The server page's guard used to be a list of verb strings, and the list named "start" while the
// start job passes "run": the guard was there and the job it guarded went past it. The job is a
// type now, so a new one cannot be added without saying whether it downloads.
#[test]
fn every_server_job_says_whether_it_downloads() {
    for job in [
        super::SrvJob::Setup,
        super::SrvJob::Geyser,
        super::SrvJob::Start,
    ] {
        assert_eq!(
            job.purpose(),
            kokomc_core::settings::NetPurpose::ServerFiles,
            "{job:?} downloads, so it must be classified"
        );
    }
    // The start job runs `local-server run`, which is why a list of verbs naming "start" never
    // matched it.
    assert_eq!(super::SrvJob::Start.arg(), "run");
    assert_eq!(super::SrvJob::Setup.arg(), "setup");
    assert_eq!(super::SrvJob::Geyser.arg(), "geyser");
}

// The delete slot is drawn from the moment the page opens, so it holds a sentence about what the
// button does before the question is asked. An empty reserved slot kept the layout still and was a
// gap, which is its own defect.
#[test]
fn the_delete_slot_says_what_the_button_does_before_it_arms() {
    let plain = super::del_note_plain("held", 2, 1, 0);
    assert!(
        plain.starts_with("the button deletes held and everything in it: 2 worlds, 1 mod."),
        "{plain}"
    );
    assert!(plain.contains("There is no backup of it."), "{plain}");
    assert!(
        !plain.contains("cannot be undone"),
        "that reason belongs to the armed sentence: {plain}"
    );
    let plain = super::del_note_plain("held", 0, 0, 3);
    assert!(
        plain.contains("3 backups of it stay on the backups page."),
        "{plain}"
    );
    // The armed sentence keeps the reason, and both cut a long name the same way.
    let armed = super::del_note("a name that is far too long for one line", 0, 0, 0);
    assert!(armed.contains("..."), "{armed}");
    assert!(armed.contains("so this cannot be undone."), "{armed}");
    assert!(
        super::del_note_plain("a name that is far too long for one line", 0, 0, 0).contains("...")
    );
}

// The delete sentence counts backups as well as worlds and mods, and a backup can be written from
// this very page. It was rebuilt only when the question armed, so the page could say "There is no
// backup of it" under a line reporting the backup it had just written.
#[test]
fn the_delete_sentence_follows_the_backups_on_disk() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    super::create_instance(&layout, "Probe", "1.21.1", "vanilla").unwrap();
    let inst = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .next()
        .unwrap();
    let id = inst.id.clone();
    w.invoke_open_instance(id.as_str().into());
    w.set_page(4);
    w.set_tab(0);
    advance(100);
    assert!(
        w.get_d_del_plain()
            .as_str()
            .contains("There is no backup of it."),
        "{}",
        w.get_d_del_plain()
    );

    let zip = layout
        .root()
        .join("backups")
        .join(format!("instance-{id}-1.zip"));
    std::fs::create_dir_all(layout.root().join("backups")).unwrap();
    std::fs::write(&zip, b"x").unwrap();
    advance(2500);
    let plain = w.get_d_del_plain().to_string();
    assert!(
        plain.contains("One backup of it stays on the backups page."),
        "{plain}"
    );
    assert!(!plain.contains("There is no backup of it"), "{plain}");

    // Deleting it on the backups page takes the fact away again.
    std::fs::remove_file(&zip).unwrap();
    advance(2500);
    assert!(
        w.get_d_del_plain()
            .as_str()
            .contains("There is no backup of it."),
        "{}",
        w.get_d_del_plain()
    );
}

// The facts grid is written whole when the instance page opens, and the mods row in it is a count
// from the folder. The mods tab under it follows the folder, so deleting a mod left the two
// disagreeing on the same screen.
#[test]
fn the_mods_count_in_the_facts_grid_follows_the_folder() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    super::create_instance(&layout, "Probe", "1.21.1", "vanilla").unwrap();
    let inst = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .next()
        .unwrap();
    let id = inst.id.clone();
    let mods = inst.mods_dir();
    std::fs::create_dir_all(&mods).unwrap();
    std::fs::write(mods.join("sodium.jar"), b"x").unwrap();
    std::fs::write(mods.join("lithium.jar"), b"x").unwrap();
    w.invoke_open_instance(id.as_str().into());
    w.set_page(4);
    w.set_tab(0);
    advance(100);
    assert_eq!(super::overview_value(&w, "mods").as_deref(), Some("2"));

    std::fs::remove_file(mods.join("lithium.jar")).unwrap();
    advance(2500);
    assert_eq!(
        super::overview_value(&w, "mods").as_deref(),
        Some("1"),
        "the grid must count what the mods tab counts"
    );
}

// The logs tab's empty state is a claim about whether a launch has happened. "It appears after the
// first launch" was printed for an instance whose last launch had already failed before the game
// wrote anything - the activity page beside it said "crashed at 14:27" while this tab said the
// launch had not happened yet.
#[test]
fn an_empty_log_tab_does_not_claim_the_launch_never_happened() {
    use kokomc_core::layout::Layout;
    let d = tempfile::tempdir().expect("scratch");
    let layout = Layout::new(d.path().join("data"));
    // Nothing has launched: the old sentence is the true one.
    assert_eq!(
        super::log_empty_note(&layout, "held"),
        "no log yet. It appears after the first launch."
    );
    // A launch that ended before writing a log: the tab says that instead.
    kokomc_core::lastlaunch::LastLaunch::record(layout.root(), "held", "crashed", "14:27");
    assert_eq!(
        super::log_empty_note(&layout, "held"),
        "no log from the last launch: it ended before the game wrote one."
    );
    // Another instance's launch says nothing about this one.
    kokomc_core::lastlaunch::LastLaunch::record(layout.root(), "other", "crashed", "14:27");
    assert_eq!(
        super::log_empty_note(&layout, "held"),
        "no log yet. It appears after the first launch."
    );
}

// A backup's file name is a timestamp in seconds because the list sorts on it, and a person
// reading "instance-held-1798709469.zip" learns nothing about when the backup was made. The row
// shows the file's own time and the name without the stamp.
#[test]
fn a_backup_row_reads_as_a_date_not_a_stamp() {
    use chrono::FixedOffset;
    // The zone is an argument, so these answers are pinned here and not on whatever clock the test
    // machine happens to have. 1_798_709_469 is 2026-12-31T09:31:09Z.
    let utc = FixedOffset::east_opt(0).expect("utc");
    let plus1 = FixedOffset::east_opt(3_600).expect("+1");
    let minus5 = FixedOffset::west_opt(5 * 3_600).expect("-5");
    assert_eq!(super::stamp_text_in(0, &utc), "1970-01-01 00:00");
    assert_eq!(
        super::stamp_text_in(1_798_709_469, &utc),
        "2026-12-31 09:31"
    );
    assert_eq!(
        super::stamp_text_in(1_798_709_469, &plus1),
        "2026-12-31 10:31"
    );
    assert_eq!(
        super::stamp_text_in(1_798_709_469, &minus5),
        "2026-12-31 04:31"
    );
    // 1_798_677_000 is 2026-12-31T00:30:00Z: five hours behind is still the evening before, and
    // the row must say the day the person was living in.
    assert_eq!(
        super::stamp_text_in(1_798_677_000, &minus5),
        "2026-12-30 19:30"
    );
    // The production entry point reads the machine's own clock, whatever that is.
    assert_eq!(super::stamp_text(0).len(), "1970-01-01 00:00".len());
    assert_eq!(super::clock_in(1_798_709_469, &plus1), "10:31");
    assert_eq!(super::clock_in(1_798_709_469, &utc), "09:31");
    assert_eq!(super::backup_label("instance-held-1798709469.zip"), "held");
    assert_eq!(super::backup_label("settings-1798709469.zip"), "settings");
}

// The restore button on a backups row hands back the row's own file field, not its label. 0.1.152
// handed back the label, so every restore on the page answered "that backup is no longer there".
// This presses the real button rather than calling the handler: the handler was never the broken
// part, so a test that called it would have passed on the broken build.
#[test]
fn the_restore_button_on_a_backup_row_restores_that_backup() {
    let (dir, w) = window();
    let layout = Layout::new(dir.path().join("data"));
    super::create_instance(&layout, "Probe", "1.21.1", "vanilla").unwrap();
    let inst = Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .next()
        .unwrap();
    let zip = kokomc_core::backup::backup_instance(&layout, &inst).unwrap();
    assert!(zip.is_file(), "a real backup to restore");
    let rows = super::backup_rows(&layout);
    assert_eq!(rows.len(), 1);
    // The label leads with what the row is, then names it and dates it. The row carries no file
    // name at all: restore takes the row number and looks the backup up in the list the same
    // refresh built, so no key is ever assembled from names.
    assert!(
        rows[0].a.as_str().starts_with("instance - "),
        "{}",
        rows[0].a
    );
    assert!(rows[0].a.as_str().contains("\u{00b7}"), "{}", rows[0].a);
    assert!(rows[0].file.as_str().is_empty(), "{}", rows[0].file);

    // The settings page, where the list lives; its rows are only built while it is shown.
    w.set_page(2);
    w.set_backup_rows(ModelRc::from(Rc::new(VecModel::from(rows))));
    advance(100);
    let button: Vec<_> = ElementQuery::from_root(&w)
        .match_descendants()
        .match_accessible_role(i_slint_backend_testing::AccessibleRole::Button)
        .find_all()
        .into_iter()
        .filter(|e| e.accessible_label().as_deref() == Some("restore"))
        .collect();
    // The query walks the whole tree and a row's button can be reported more than once; what
    // matters is that the button is there and that pressing it finds the backup.
    assert!(!button.is_empty(), "the row has a restore button");
    button[0].invoke_accessible_default_action();
    advance(100);
    let shown = labels(&w);
    assert!(
        !shown
            .iter()
            .any(|l| l.contains("that backup is no longer there")),
        "the row's own file must find the backup: {shown:?}"
    );
}

/// A copy a restore kept is a row that says what it is. Measured on 0.1.163: restoring a world from
/// the settings page left the copy beside the world, and the worlds tab showed two rows with the
/// same name - the live world and a snapshot - with a play button on each. One of them will never be
/// played, so the row has to say which it is and the play button has to go.
#[test]
fn the_row_a_restore_kept_says_it_is_a_copy() {
    let copy = super::java_world_row(kokomc_core::worlds::World {
        name: "My Real World".into(),
        folder: "Good World.before-restore-1798763224".into(),
        path: std::path::PathBuf::from("/nowhere"),
        size_bytes: 59,
        modified: 1798763224,
        kept_at: Some(1798763224),
    });
    assert_eq!(
        copy.a.as_str(),
        "My Real World",
        "the row keeps the world name"
    );
    assert!(
        copy.b.as_str().starts_with("safety copy, kept "),
        "the second line says what the row is: {:?}",
        copy.b
    );
    assert_eq!(
        copy.file.as_str(),
        "Good World.before-restore-1798763224",
        "the action still takes the folder"
    );

    let live = super::java_world_row(kokomc_core::worlds::World {
        name: "My Real World".into(),
        folder: "Good World".into(),
        path: std::path::PathBuf::from("/nowhere"),
        size_bytes: 59,
        modified: 1798763224,
        kept_at: None,
    });
    assert!(
        live.b.as_str().is_empty(),
        "a live world carries no second line: {:?}",
        live.b
    );
}

/// The active account's row drew a disabled button reading "active" - a state drawn as an action.
/// Measured on 0.1.172: beside the account in use sat a greyed button that says the account is in
/// use, which reads as something to press rather than as a fact.
#[test]
fn removing_the_account_in_use_says_which_account_launches_now() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(
        data.join("accounts.json"),
        r#"{"accounts":[{"uuid":"3f0ca0c89f163b8792fbb626b9a1bb99","name":"hamdi","kind":"offline"},{"uuid":"4b1cb1d9a0f2","name":"guest","kind":"offline"}],"active":"3f0ca0c89f163b8792fbb626b9a1bb99"}"#,
    )
    .unwrap();
    let w = build_in(data);
    // the window asks twice before it removes anything, and it will not take the second press
    // inside 700 ms of the first
    w.invoke_remove_account("3f0ca0c89f163b8792fbb626b9a1bb99".into());
    assert_eq!(
        w.get_toast_text().as_str(),
        "",
        "the first press only arms the removal"
    );
    std::thread::sleep(std::time::Duration::from_millis(760));
    w.invoke_remove_account("3f0ca0c89f163b8792fbb626b9a1bb99".into());
    advance(100);
    assert_eq!(
        w.get_toast_text().as_str(),
        "removed the account hamdi; guest is the account that launches now",
        "the window says where the launch moved, the way the terminal does"
    );
    let names: Vec<String> = w
        .get_accounts()
        .iter()
        .map(|r| r.name.to_string())
        .collect();
    assert_eq!(
        names,
        vec!["guest".to_string()],
        "the removed account is gone"
    );
}

#[test]
fn the_active_account_is_a_label_and_the_others_are_buttons() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(
        data.join("accounts.json"),
        r#"{"accounts":[{"uuid":"3f0ca0c89f163b8792fbb626b9a1bb99","name":"hamdi","kind":"offline"},{"uuid":"4b1cb1d9a0f2","name":"guest","kind":"offline"}],"active":"3f0ca0c89f163b8792fbb626b9a1bb99"}"#,
    )
    .unwrap();
    let w = build_in(data);
    w.set_page(1);
    advance(100);
    let ls = labels(&w);
    assert!(
        ls.iter().any(|l| l == "in use"),
        "the row in use says so in words: {ls:?}"
    );
    assert!(
        !ls.iter().any(|l| l == "active"),
        "a state is not a button: {ls:?}"
    );
    assert!(
        ls.iter().any(|l| l == "use"),
        "the other row still offers use: {ls:?}"
    );
}

/// The footer names the account's kind from the moment the window opens. Measured on 0.1.158: a
/// fresh window said "account: hamdi", and only a later redraw - pressing play - made it "account:
/// hamdi (local)". Two paths set that one line, the startup path from the raw name and the refresh
/// path through footer_account_name(), so the same session showed two answers.
#[test]
fn the_footer_names_the_kind_before_anything_is_pressed() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    // An account that exists before the window is built, which is every launch after the first.
    std::fs::write(
        data.join("accounts.json"),
        r#"{"accounts":[{"uuid":"3f0ca0c89f163b8792fbb626b9a1bb99","name":"hamdi","kind":"offline"}],"active":"3f0ca0c89f163b8792fbb626b9a1bb99"}"#,
    )
    .unwrap();
    let w = build_in(data);
    let at_start = w.get_home_account().to_string();
    // The refresh path: creating an instance redraws the instance list and the footer with it.
    w.invoke_create_instance("Survival".into(), "1.21.1".into(), "vanilla".into());
    let after = w.get_home_account().to_string();
    assert_eq!(
        at_start, "hamdi (local)",
        "a fresh window named the account without its kind"
    );
    assert_eq!(
        after, at_start,
        "the footer changed its words when it was redrawn"
    );
}

/// No sentence on any page calls a profile offline. The window renamed it to local in 0.1.158 and
/// two sentences kept the old word: the accounts page's subtitle ("Offline profiles are
/// first-class") and the empty instance list ("Offline accounts work without a Microsoft login").
/// This walks the text the pages actually carry, not the source, so a sentence added later is
/// caught by the same test.
#[test]
fn no_page_calls_a_profile_offline() {
    let (_d, w) = window();
    w.set_first_run(false);
    w.invoke_add_offline("Steve".into());
    for page in 0..9 {
        w.set_page(page);
        advance(50);
        for e in ElementQuery::from_root(&w).match_descendants().find_all() {
            let Some(label) = e.accessible_label() else {
                continue;
            };
            let low = label.to_lowercase();
            assert!(
                !low.contains("offline profile") && !low.contains("offline account"),
                "page {page} calls a profile offline: {label}"
            );
        }
    }
}

/// The check above can only catch words the accessible tree exposes, so this one proves the walk
/// reaches the pages: every page carries text, and the accounts page carries the word the rename
/// introduced. Without it a page whose sentences became invisible to the walk would pass by
/// saying nothing.
#[test]
fn the_text_walk_sees_the_pages() {
    let (_d, w) = window();
    w.set_first_run(false);
    w.invoke_add_offline("Steve".into());
    for page in 0..9 {
        w.set_page(page);
        advance(50);
        let mut labels: Vec<String> = ElementQuery::from_root(&w)
            .match_descendants()
            .find_all()
            .into_iter()
            .filter_map(|e| e.accessible_label())
            .map(|l| l.to_string())
            .collect();
        labels.sort();
        labels.dedup();
        assert!(
            !labels.is_empty(),
            "page {page} exposed no text to the walk"
        );
        if page == 1 {
            assert!(
                labels.iter().any(|l| l.contains("local name")),
                "the accounts page's own words were not reachable: {labels:?}"
            );
        }
    }
}
