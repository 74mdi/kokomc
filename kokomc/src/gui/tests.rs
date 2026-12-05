//! Headless GUI tests on Slint's testing backend: every page renders, the main flow works
//! through the real callbacks and the real core, and every control has an accessible label.

use super::*;
use i_slint_backend_testing::{ElementHandle, ElementQuery};

fn window() -> (tempfile::TempDir, AppWindow) {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_integration_test_with_mock_time);
    let dir = tempfile::tempdir().unwrap();
    let w = build(Layout::new(dir.path().join("data"))).unwrap();
    w.window().set_size(slint::PhysicalSize::new(1024, 700));
    (dir, w)
}

fn first_run_shows_for_empty_data_dir() {
    let (_d, w) = window();
    assert!(w.get_first_run());
}

fn flow_offline_account_then_instance_then_palette() {
    let (_d, w) = window();
    w.invoke_add_offline("Steve".into());
    assert_eq!(w.get_accounts().row_count(), 1);
    w.invoke_create_instance("Survival".into(), "1.21.1".into());
    assert_eq!(w.get_instances().row_count(), 1);
    w.invoke_palette_query("surv".into());
    let items: Vec<String> = w.get_palette_items().iter().map(|s| s.to_string()).collect();
    assert_eq!(items, vec!["open Survival", "play Survival"]);
    w.invoke_palette_run(0);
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
    w.invoke_create_instance("Survival".into(), "1.21.1".into());
    let out = std::env::var("KOKOMC_SNAP_OUT").ok();
    for page in [0, 1, 2, 3, 4, 5, 6, 7] {
        w.set_page(page);
        w.set_splash(0.0);
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_secs(2));
        let snap = w.window().take_snapshot();
        let Ok(snap) = snap else {
            // The testing backend may not support pixels; the callback tests above still run.
            eprintln!("snapshot unsupported on this backend");
            return;
        };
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

fn image_bytes(b: &slint::SharedPixelBuffer<slint::Rgba8Pixel>) -> Vec<u8> {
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
    w.invoke_create_instance("Survival".into(), "1.21.1".into());
    for role in [
        i_slint_backend_testing::AccessibleRole::Button,
        i_slint_backend_testing::AccessibleRole::Tab,
        i_slint_backend_testing::AccessibleRole::Checkbox,
    ] {
        let found = ElementQuery::from_root(&w).match_descendants().match_accessible_role(role).find_all();
        for e in found {
            let l = e.accessible_label().unwrap_or_default();
            assert!(!l.is_empty(), "unlabelled {role:?}");
        }
    }
}

fn nav_click_changes_page() {
    let (_d, w) = window();
    w.set_first_run(false);
    let h = ElementHandle::find_by_accessible_label(&w, "java").next().unwrap();
    h.invoke_accessible_default_action();
    assert_eq!(w.get_page(), 5);
}

// Slint's platform and components are bound to one thread, so every check runs from this one test.
#[test]
fn gui_suite() {
    first_run_shows_for_empty_data_dir();
    flow_offline_account_then_instance_then_palette();
    settings_toggle_persists();
    every_page_renders_and_is_not_blank();
    every_button_and_tab_has_a_label();
    nav_click_changes_page();
}
