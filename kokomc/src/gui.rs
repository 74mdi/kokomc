//! The window. All layout and motion live in `ui/*.slint`; this file only feeds models
//! and turns callbacks into core calls.

use kokomc_core::accounts::{AccountKind, Accounts};
use kokomc_core::instance::{Instance, InstanceConfig, Loader};
use kokomc_core::settings::Settings;
use kokomc_core::Layout;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::rc::Rc;

slint::include_modules!();

fn played(secs: u64) -> String {
    let m = secs / 60;
    if m < 60 {
        format!("played {m} min")
    } else {
        format!("played {}h {:02}m", m / 60, m % 60)
    }
}

fn instance_rows(layout: &Layout) -> Vec<InstanceRow> {
    Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .map(|i| InstanceRow {
            id: i.id.clone().into(),
            name: i.config.name.clone().into(),
            mc: i.config.mc_version.clone().into(),
            loader: i.config.loader.kind.label().into(),
            played: played(i.config.play_time_secs).into(),
        })
        .collect()
}

fn account_rows(layout: &Layout) -> Vec<AccountRow> {
    let Ok(a) = Accounts::load(&layout.accounts_file()) else {
        return Vec::new();
    };
    a.accounts
        .iter()
        .map(|r| AccountRow {
            name: r.name.clone().into(),
            kind: match r.kind {
                AccountKind::Offline => "offline",
                AccountKind::Microsoft => "microsoft",
            }
            .into(),
            active: a.active == r.uuid,
        })
        .collect()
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

fn detail(w: &AppWindow, layout: &Layout, id: &str) {
    let Ok(i) = Instance::load(&layout.instances().join(id)) else {
        return toast(w, "could not open instance");
    };
    w.set_d_name(i.config.name.clone().into());
    w.set_d_info(format!("{}  {}  {}", i.config.mc_version, i.config.loader.kind.label(), played(i.config.play_time_secs)).into());
    let mods: Vec<Row> = kokomc_core::mods::list(&i.mods_dir())
        .into_iter()
        .map(|m| Row {
            a: if m.meta.name.is_empty() { m.file_name.clone().into() } else { m.meta.name.clone().into() },
            b: m.meta.version.clone().into(),
            c: if m.enabled { "on" } else { "off" }.into(),
        })
        .collect();
    w.set_d_mods(ModelRc::from(Rc::new(VecModel::from(mods))));
    let worlds: Vec<Row> = kokomc_core::worlds::list_worlds(&i)
        .into_iter()
        .map(|x| Row { a: x.folder.into(), b: SharedString::new(), c: format!("{} MB", x.size_bytes / 1_000_000).into() })
        .collect();
    w.set_d_worlds(ModelRc::from(Rc::new(VecModel::from(worlds))));
    let log = kokomc_core::logs::list_logs(&i)
        .first()
        .and_then(|l| kokomc_core::logs::read_log_tail(&l.path, 64_000, 200).ok())
        .unwrap_or_default();
    w.set_d_log(log.into());
}

fn java_rows(layout: &Layout) -> Vec<Row> {
    kokomc_core::java_manager::list_managed(layout)
        .into_iter()
        .map(|m| Row {
            a: m.id.into(),
            b: if m.used_by.is_empty() { "unused".to_string() } else { m.used_by.join(", ") }.into(),
            c: format!("{} MB", m.size_bytes / 1_000_000).into(),
        })
        .collect()
}

fn palette_entries(layout: &Layout, q: &str) -> Vec<String> {
    let mut all: Vec<String> = ["go to instances", "go to accounts", "go to java", "go to settings", "go to about", "new instance"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    for i in Instance::list(&layout.instances()).into_iter().flatten() {
        all.push(format!("open {}", i.config.name));
        all.push(format!("play {}", i.config.name));
    }
    let q = q.to_lowercase();
    all.into_iter().filter(|s| s.to_lowercase().contains(&q)).take(8).collect()
}

pub fn run(layout: Layout) -> Result<(), String> {
    let layout = Rc::new(layout);
    let settings = Settings::load(&layout.settings_file()).unwrap_or_default();
    let w = AppWindow::new().map_err(|e| e.to_string())?;
    w.set_version(env!("CARGO_PKG_VERSION").into());
    w.set_check_updates(settings.check_launcher_updates);
    w.set_auto_update(settings.auto_update_koko);
    w.set_reduce_motion(settings.reduce_motion);
    let inst = Rc::new(VecModel::from(instance_rows(&layout)));
    let accts = Rc::new(VecModel::from(account_rows(&layout)));
    w.set_instances(ModelRc::from(inst.clone()));
    w.set_accounts(ModelRc::from(accts.clone()));

    w.set_javas(ModelRc::from(Rc::new(VecModel::from(java_rows(&layout)))));
    let cur = Rc::new(std::cell::RefCell::new(String::new()));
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
        w.on_palette_query(move |q| {
            if let Some(w) = weak.upgrade() {
                let items: Vec<SharedString> = palette_entries(&layout, q.as_str()).into_iter().map(Into::into).collect();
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
            let Some(cmd) = shown.get(idx as usize).map(|s| s.to_string()) else { return };
            let _ = items;
            match cmd.as_str() {
                "go to instances" => w.set_page(0),
                "go to accounts" => w.set_page(1),
                "go to java" => w.set_page(5),
                "go to settings" => w.set_page(2),
                "go to about" => w.set_page(3),
                "new instance" => w.set_new_open(true),
                other => {
                    let (verb, name) = other.split_once(' ').unwrap_or(("", ""));
                    let found = Instance::list(&layout.instances()).into_iter().flatten().find(|i| i.config.name == name);
                    if let Some(i) = found {
                        if verb == "play" {
                            w.invoke_play(i.id.clone().into());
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
        let weak = w.as_weak();
        let layout = layout.clone();
        let inst = inst.clone();
        w.on_create_instance(move |name, mc| {
            let Some(w) = weak.upgrade() else { return };
            let cfg = InstanceConfig::new(name.as_str(), mc.as_str(), Loader::default());
            match Instance::create(&layout.instances(), cfg) {
                Ok(_) => {
                    inst.set_vec(instance_rows(&layout));
                    toast(&w, "instance created");
                }
                Err(e) => toast(&w, &format!("could not create: {e}")),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let accts = accts.clone();
        w.on_add_offline(move |name| {
            let Some(w) = weak.upgrade() else { return };
            let path = layout.accounts_file();
            let res = Accounts::load(&path).and_then(|mut a| {
                a.add_offline(name.as_str())?;
                a.save(&path)
            });
            match res {
                Ok(()) => {
                    accts.set_vec(account_rows(&layout));
                    toast(&w, "offline profile added");
                }
                Err(e) => toast(&w, &e.to_string()),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        let accts = accts.clone();
        w.on_use_account(move |name| {
            let Some(w) = weak.upgrade() else { return };
            let path = layout.accounts_file();
            let res = Accounts::load(&path).and_then(|mut a| {
                let uuid = a
                    .accounts
                    .iter()
                    .find(|r| r.name == name.as_str())
                    .map(|r| r.uuid.clone())
                    .unwrap_or_default();
                a.set_active(&uuid);
                a.save(&path)
            });
            match res {
                Ok(()) => accts.set_vec(account_rows(&layout)),
                Err(e) => toast(&w, &e.to_string()),
            }
        });
    }
    {
        let weak = w.as_weak();
        let layout = layout.clone();
        w.on_play(move |id| {
            let Some(w) = weak.upgrade() else { return };
            let exe = match std::env::current_exe() {
                Ok(e) => e,
                Err(e) => return toast(&w, &e.to_string()),
            };
            let child = std::process::Command::new(exe)
                .arg("--data-dir")
                .arg(layout.root())
                .arg("launch")
                .arg(id.as_str())
                .spawn();
            match child {
                Ok(mut c) => {
                    w.set_running_id(id.clone());
                    let weak = w.as_weak();
                    let (tx, rx) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        let _ = c.wait();
                        let _ = tx.send(());
                    });
                    let timer = Rc::new(slint::Timer::default());
                    let t2 = timer.clone();
                    timer.start(
                        slint::TimerMode::Repeated,
                        std::time::Duration::from_millis(500),
                        move || {
                            if rx.try_recv().is_ok() {
                                if let Some(w) = weak.upgrade() {
                                    w.set_running_id(SharedString::new());
                                }
                                t2.stop();
                            }
                        },
                    );
                    std::mem::forget(timer);
                }
                Err(e) => toast(&w, &format!("could not start: {e}")),
            }
        });
    }
    {
        let layout = layout.clone();
        w.on_setting_changed(move |key, value| {
            let path = layout.settings_file();
            let mut s = Settings::load(&path).unwrap_or_default();
            match key.as_str() {
                "check_launcher_updates" => s.check_launcher_updates = value,
                "auto_update_koko" => s.auto_update_koko = value,
                "reduce_motion" => s.reduce_motion = value,
                _ => return,
            }
            let _ = s.save(&path);
        });
    }
    {
        let weak = w.as_weak();
        w.on_check_update_now(move || {
            let Some(win) = weak.upgrade() else { return };
            win.set_update_text("checking...".into());
            let weak = weak.clone();
            std::thread::spawn(move || {
                let text = check_text();
                let _ = weak.upgrade_in_event_loop(move |w| w.set_update_text(text.into()));
            });
        });
    }
    w.run().map_err(|e| e.to_string())
}

fn check_text() -> String {
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return "could not start the check".into();
    };
    let dl = match kokomc_core::download::Downloader::new(1, "kokomc-gui") {
        Ok(d) => d,
        Err(e) => return e.to_string(),
    };
    match rt.block_on(kokomc_core::update::check(&dl, env!("CARGO_PKG_VERSION"))) {
        Ok(r) if r.newer => format!("new release {} available", r.tag),
        Ok(_) => "up to date".into(),
        Err(e) => e.to_string(),
    }
}
