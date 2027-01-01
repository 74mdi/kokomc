//! CLI subcommand handlers split out of main.rs (accounts, instances, bedrock, skins, local server).

use crate::cli::*;
use kokomc_core::settings::NetPurpose;

pub(crate) fn kind_name(k: kokomc_core::accounts::AccountKind) -> &'static str {
    match k {
        kokomc_core::accounts::AccountKind::Microsoft => "microsoft",
        kokomc_core::accounts::AccountKind::Offline => "offline",
    }
}

/// The word a person reads for an account kind. The stored kind stays `offline`: it is the value
/// the accounts file holds and the value this command's JSON reports, and a file already written
/// with it must keep loading. Only the words a person reads say local, so that "offline" keeps its
/// one job in every sentence, the network mode.
pub(crate) fn kind_label(k: kokomc_core::accounts::AccountKind) -> &'static str {
    match k {
        kokomc_core::accounts::AccountKind::Microsoft => "microsoft",
        kokomc_core::accounts::AccountKind::Offline => "local",
    }
}

pub(crate) fn account_json(r: &AccountRecord, active: &str) -> serde_json::Value {
    serde_json::json!({
        "name": r.name,
        "uuid": r.uuid,
        "kind": kind_name(r.kind),
        "active": r.uuid == active,
    })
}

const ONLINE_NOTE: &str = "online-mode servers and Realms need a Microsoft account";

pub(crate) fn account_cmd(
    layout: &Layout,
    cmd: AccountCmd,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = layout.accounts_file();
    let mut a = Accounts::load(&file)?;
    match cmd {
        AccountCmd::List { json } => {
            if json {
                let rows: Vec<_> = a
                    .accounts
                    .iter()
                    .map(|r| account_json(r, &a.active))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else if a.accounts.is_empty() {
                println!("no accounts yet. `kokomc account add-offline NAME` works with no sign-in and no network");
            } else {
                for r in &a.accounts {
                    println!(
                        "{} {} ({}){}",
                        r.uuid,
                        r.name,
                        kind_label(r.kind),
                        if r.uuid == a.active { "  (active)" } else { "" }
                    );
                }
            }
        }
        AccountCmd::AddOffline { name, json } => {
            let rec = a.add_offline(&name)?;
            a.save(&file)?;
            if json {
                let mut v = account_json(&rec, &a.active);
                v["note"] = ONLINE_NOTE.into();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!(
                    "added local profile {} ({}), now active",
                    rec.name, rec.uuid
                );
                println!("note: {ONLINE_NOTE}");
            }
        }
        AccountCmd::Use { who, json } => {
            let uuid = a.find(&who)?.uuid.clone();
            a.set_active(&uuid);
            a.save(&file)?;
            let rec = a.find(&uuid)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&account_json(rec, &a.active))?
                );
            } else {
                println!("now using {} ({})", rec.name, kind_name(rec.kind));
            }
        }
        AccountCmd::Rename {
            who,
            new_name,
            json,
        } => {
            let rec = a.rename_offline(&who, &new_name)?;
            a.save(&file)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&account_json(&rec, &a.active))?
                );
            } else {
                println!("renamed to {} ({})", rec.name, rec.uuid);
            }
        }
        AccountCmd::Remove { who, json } => {
            let rec = a.find(&who)?.clone();
            let removed = tokio::task::block_in_place(|| a.remove(&rec.uuid, &Keychain))?;
            a.save(&file)?;
            if json {
                let launches_now = match &removed {
                    kokomc_core::accounts::Removed::NowActive(name) => Some(name.clone()),
                    _ => None,
                };
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "removed": account_json(&rec, &a.active),
                        "launches_now": launches_now,
                        "accounts_left": a.accounts.len(),
                    }))?
                );
            } else {
                // the switch sentence comes from the core, so both writers say the same thing;
                // the way back from an empty list is this surface's own command.
                let tail = match removed.launches_now() {
                    Some(t) => format!("; {t}"),
                    None if removed.left_nothing() => {
                        "; no account is left, so run `kokomc account add-offline NAME` before launching"
                            .to_string()
                    }
                    None => String::new(),
                };
                println!("removed {} ({}){}", rec.name, kind_name(rec.kind), tail);
            }
        }
    }
    Ok(())
}

pub(crate) fn instance_json(i: &Instance) -> serde_json::Value {
    let c = &i.config;
    // The pack this instance came from, so a script can tell two pack instances apart without
    // reading the pack record file itself.
    let pack = kokomc_core::modpack::load_state(i);
    let pack_name = pack
        .as_ref()
        .map(|p| p.name.trim().to_string())
        .filter(|n| !n.is_empty());
    let pack_version = pack
        .as_ref()
        .map(|p| p.version.trim().to_string())
        .filter(|v| !v.is_empty());
    serde_json::json!({
        "id": i.id,
        "name": c.name,
        "edition": if i.is_bedrock() { "bedrock" } else { "java" },
        "minecraft": c.mc_version,
        "loader": c.loader.kind.label(),
        "loader_version": c.loader.version,
        "group": c.group,
        "pack": pack_name,
        "pack_version": pack_version,
        "icon": c.icon,
        "notes": c.notes,
        "java": c.java_path,
        "min_mem_mb": c.min_mem_mb,
        "max_mem_mb": c.max_mem_mb,
        "width": c.width,
        "height": c.height,
        "jvm_args": c.jvm_args,
        "wrapper": c.wrapper,
        "pre_launch": c.pre_launch,
        "post_exit": c.post_exit,
        "env": c.env,
        "tools": c.tools,
        "force_x11": c.force_x11,
        "system_glfw": c.system_glfw,
        "system_openal": c.system_openal,
        "bedrock_game": c.bedrock_game,
        "bedrock_isolated": c.bedrock_isolated,
        "bedrock_gpu": c.bedrock_gpu,
        "bedrock_no_audio": c.bedrock_no_audio,
        "bedrock_gles": c.bedrock_gles,
        "bedrock_texture_patch": c.bedrock_texture_patch,
        "bedrock_free_only": c.bedrock_free_only,
        "bedrock_v8_flags": c.bedrock_v8_flags,
        "bedrock_mods": c.bedrock_mods,
        "bedrock_extra_args": c.bedrock_extra_args,
        "bedrock_software_gl": c.bedrock_software_gl,
        "bedrock_mesa_gl": c.bedrock_mesa_gl,
        "bedrock_driver_vsync": c.bedrock_driver_vsync,
        "bedrock_game_options": c.bedrock_game_options,
        "created": c.created,
        "last_played": c.last_played,
        "play_time_secs": c.play_time_secs,
    })
}

/// A zero from the command line means "unset", like the options page.
pub(crate) fn nz(n: u32) -> Option<u32> {
    (n != 0).then_some(n)
}

pub(crate) fn bedrock_pack_cmd(
    layout: &Layout,
    cmd: BedrockPackCmd,
) -> Result<(), Box<dyn std::error::Error>> {
    use kokomc_core::bedrock_packs as bp;
    let bedrock = |name: &str| -> Result<Instance, Box<dyn std::error::Error>> {
        let i = find(layout, name)?;
        if !i.is_bedrock() {
            return Err("that is a Java instance".into());
        }
        Ok(i)
    };
    match cmd {
        BedrockPackCmd::List { instance, json } => {
            let l = bp::scan(&bedrock(&instance)?);
            if json {
                let v: Vec<_> = l
                    .iter()
                    .map(|p| serde_json::json!({"name": p.name, "kind": p.kind, "uuid": p.uuid, "version": p.version, "dir": p.dir, "dependencies": p.deps}))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else if l.is_empty() {
                println!("no packs installed");
            } else {
                for p in l {
                    println!("{:<9} {:<30} {}", p.kind, p.name, p.uuid);
                }
            }
        }
        BedrockPackCmd::Install { instance, file } => {
            let done = bp::install(&bedrock(&instance)?, &file)?;
            for p in &done.packs {
                println!("installed {} pack \"{}\" ({})", p.kind, p.name, p.uuid);
            }
            if !done.failed.is_empty() {
                for (name, why) in &done.failed {
                    println!("could not install \"{name}\": {why}");
                }
                return Err("some packs were not installed".into());
            }
        }
        BedrockPackCmd::Enable {
            instance,
            world,
            pack,
        } => {
            bp::set_enabled(&bedrock(&instance)?, &world, &pack, true)?;
            println!("enabled");
        }
        BedrockPackCmd::Disable {
            instance,
            world,
            pack,
        } => {
            bp::set_enabled(&bedrock(&instance)?, &world, &pack, false)?;
            println!("disabled");
        }
        BedrockPackCmd::Check { instance, json } => {
            let l = bp::check(&bedrock(&instance)?);
            if json {
                println!("{}", serde_json::to_string_pretty(&l)?);
            } else if l.is_empty() {
                println!("no problems found");
            } else {
                for x in &l {
                    println!("- {x}");
                }
            }
            if !l.is_empty() {
                std::process::exit(1);
            }
        }
    }
    Ok(())
}

pub(crate) fn bedrock_world_cmd(
    layout: &Layout,
    cmd: BedrockWorldCmd,
) -> Result<(), Box<dyn std::error::Error>> {
    use kokomc_core::bedrock_worlds as bw;
    let bedrock = |name: &str| -> Result<Instance, Box<dyn std::error::Error>> {
        let i = find(layout, name)?;
        if !i.is_bedrock() {
            return Err("that is a Java instance; use `kokomc worlds`".into());
        }
        Ok(i)
    };
    match cmd {
        BedrockWorldCmd::List { instance, json } => {
            let l = bw::list(&bedrock(&instance)?);
            if json {
                let v: Vec<_> = l
                    .iter()
                    .map(|w| serde_json::json!({"folder": w.folder, "name": w.name, "size_bytes": w.size_bytes, "last_played": w.last_played}))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else if l.is_empty() {
                println!("no worlds yet");
            } else {
                for w in l {
                    println!(
                        "{:<24} {:>8} KiB  {}",
                        w.folder,
                        w.size_bytes / 1024,
                        w.name
                    );
                }
            }
        }
        BedrockWorldCmd::Backup { instance, world } => {
            println!("{}", bw::backup(&bedrock(&instance)?, &world)?.display());
        }
        BedrockWorldCmd::Export {
            instance,
            world,
            out,
        } => {
            bw::export(&bedrock(&instance)?, &world, &out)?;
            println!("{}", out.display());
        }
        BedrockWorldCmd::Import { instance, file } => {
            println!("imported as {}", bw::import(&bedrock(&instance)?, &file)?);
        }
        BedrockWorldCmd::Duplicate { instance, world } => {
            println!("copied to {}", bw::duplicate(&bedrock(&instance)?, &world)?);
        }
        BedrockWorldCmd::Rename {
            instance,
            world,
            name,
        } => {
            bw::rename(&bedrock(&instance)?, &world, &name)?;
            println!("renamed");
        }
        BedrockWorldCmd::Delete {
            instance,
            world,
            yes,
        } => {
            if !yes {
                return Err(
                    "deleting a world cannot be undone; back it up, then pass --yes".into(),
                );
            }
            bw::delete(&bedrock(&instance)?, &world)?;
            println!("deleted {world}");
        }
    }
    Ok(())
}

pub(crate) fn instance_cmd(
    layout: &Layout,
    cmd: InstanceCmd,
) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        InstanceCmd::List {
            group,
            search,
            json,
        } => {
            let q = search.map(|s| s.to_lowercase());
            let rows: Vec<Instance> = Instance::list(&layout.instances())
                .into_iter()
                .flatten()
                .filter(|i| {
                    group
                        .as_ref()
                        .is_none_or(|g| i.config.group.eq_ignore_ascii_case(g))
                })
                .filter(|i| {
                    q.as_ref().is_none_or(|q| {
                        [&i.config.name, &i.config.notes, &i.config.group, &i.id]
                            .iter()
                            .any(|f| f.to_lowercase().contains(q.as_str()))
                    })
                })
                .collect();
            if json {
                let v: Vec<_> = rows.iter().map(instance_json).collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for i in &rows {
                    println!(
                        "{:<24} {:<10} {:<12} {}",
                        i.id,
                        if i.is_bedrock() {
                            "bedrock"
                        } else {
                            i.config.mc_version.as_str()
                        },
                        i.config.group,
                        i.config.name
                    );
                }
            }
        }
        InstanceCmd::Show {
            instance,
            json,
            raw,
        } => {
            let i = find(layout, &instance)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&instance_json(&i))?);
            } else if raw {
                if let serde_json::Value::Object(m) = instance_json(&i) {
                    for (k, v) in m {
                        println!("{k:<16} {v}");
                    }
                }
            } else {
                for line in show_summary(&instance_json(&i), i.is_bedrock()) {
                    println!("{line}");
                }
            }
        }
        InstanceCmd::Duplicate { instance, new_name } => {
            let src = find(layout, &instance)?;
            let copy = src.duplicate(&layout.instances(), &new_name)?;
            println!(
                "duplicated {} as {} ({})",
                src.config.name, copy.config.name, copy.id
            );
        }
        InstanceCmd::Rename { instance, new_name } => {
            let mut i = find(layout, &instance)?;
            i.rename(&new_name)?;
            println!(
                "renamed to {} (folder id {} unchanged)",
                i.config.name, i.id
            );
        }
        InstanceCmd::Delete { instance, yes } => {
            let i = find(layout, &instance)?;
            if !yes {
                return Err(format!(
                    "this deletes {} and its worlds and mods. Run again with --yes",
                    i.config.name
                )
                .into());
            }
            let name = i.config.name.clone();
            i.delete()?;
            println!("deleted {name}");
        }
        InstanceCmd::Set {
            instance,
            group,
            notes,
            icon,
            java,
            min_mem,
            max_mem,
            width,
            height,
            jvm_args,
            wrapper,
            pre_launch,
            post_exit,
            env,
            bedrock_gpu,
            bedrock_no_audio,
            bedrock_gles,
            bedrock_texture_patch,
            bedrock_free_only,
            bedrock_v8_flags,
            bedrock_mods,
            bedrock_extra_args,
            bedrock_software_gl,
            bedrock_mesa_gl,
            bedrock_driver_vsync,
            json,
        } => {
            let mut i = find(layout, &instance)?;
            let c = &mut i.config;
            let onoff = |v: &str| match v {
                "on" | "true" => Ok(true),
                "off" | "false" => Ok(false),
                _ => Err("this option takes on or off"),
            };
            if let Some(v) = bedrock_gpu {
                if !["", "offload", "nvidia"].contains(&v.as_str()) {
                    return Err("--bedrock-gpu takes offload, nvidia, or empty".into());
                }
                c.bedrock_gpu = v;
            }
            if let Some(v) = bedrock_no_audio {
                c.bedrock_no_audio = onoff(&v)?;
            }
            if let Some(v) = bedrock_gles {
                c.bedrock_gles = onoff(&v)?;
            }
            if let Some(v) = bedrock_texture_patch {
                c.bedrock_texture_patch = onoff(&v)?;
            }
            if let Some(v) = bedrock_free_only {
                c.bedrock_free_only = onoff(&v)?;
            }
            if let Some(v) = bedrock_software_gl {
                c.bedrock_software_gl = onoff(&v)?;
            }
            if let Some(v) = bedrock_v8_flags {
                c.bedrock_v8_flags = v;
            }
            if let Some(v) = bedrock_mods {
                c.bedrock_mods = v
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            if let Some(v) = bedrock_extra_args {
                c.bedrock_extra_args = v;
            }
            if let Some(v) = bedrock_mesa_gl {
                if !v.is_empty() && kokomc_core::bedrock_options::mesa_glsl_version(&v).is_none() {
                    return Err("--bedrock-mesa-gl takes a version like 4.6, or empty".into());
                }
                c.bedrock_mesa_gl = v;
            }
            if let Some(v) = bedrock_driver_vsync {
                if !["", "on", "off"].contains(&v.as_str()) {
                    return Err("--bedrock-driver-vsync takes on, off or empty".into());
                }
                c.bedrock_driver_vsync = v;
            }
            if let Some(v) = group {
                c.group = v;
            }
            if let Some(v) = notes {
                c.notes = v;
            }
            if let Some(v) = icon {
                c.icon = v;
            }
            if let Some(v) = java {
                c.java_path = v;
            }
            if let Some(v) = min_mem {
                c.min_mem_mb = nz(v);
            }
            if let Some(v) = max_mem {
                c.max_mem_mb = nz(v);
            }
            if let Some(v) = width {
                c.width = nz(v);
            }
            if let Some(v) = height {
                c.height = nz(v);
            }
            if let Some(v) = jvm_args {
                c.jvm_args = kokomc_core::launcher::split_args(&v);
            }
            if let Some(v) = wrapper {
                c.wrapper = v;
            }
            if let Some(v) = pre_launch {
                c.pre_launch = v;
            }
            if let Some(v) = post_exit {
                c.post_exit = v;
            }
            for kv in env {
                let (k, v) = kv.split_once('=').ok_or("--env takes KEY=VALUE")?;
                if k.is_empty() || k.contains(char::is_whitespace) {
                    return Err("an environment variable name has no spaces".into());
                }
                if v.is_empty() {
                    c.env.remove(k);
                } else {
                    c.env.insert(k.to_string(), v.to_string());
                }
            }
            i.save()?;
            if json {
                println!("{}", serde_json::to_string_pretty(&instance_json(&i))?);
            } else {
                println!("saved {}", i.config.name);
            }
        }
        InstanceCmd::Shortcut { instance, out } => {
            let i = find(layout, &instance)?;
            let exe = std::env::current_exe()?;
            let icon = i.icon_path().map(|p| p.display().to_string());
            let text = kokomc_core::shortcut::desktop_entry(
                &i,
                &exe.display().to_string(),
                icon.as_deref(),
            );
            let path = match out {
                Some(p) => p,
                None => {
                    let home = std::env::var_os("HOME")
                        .ok_or("no HOME to find the applications folder")?;
                    let dir = PathBuf::from(home).join(".local/share/applications");
                    std::fs::create_dir_all(&dir)?;
                    dir.join(format!("kokomc-{}.desktop", i.id))
                }
            };
            std::fs::write(&path, text)?;
            println!("{}", path.display());
        }
    }
    Ok(())
}

/// Enable or disable one mod, matched by exact file name or by mod id. An id that matches
/// several jars is refused instead of guessing.
pub(crate) fn toggle_mod(
    layout: &Layout,
    instance: &str,
    which: &str,
    enable: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let inst = find(layout, instance)?;
    let list = kokomc_core::mods::list(&inst.mods_dir());
    let w = which.to_lowercase();
    let by_file: Vec<_> = list
        .iter()
        .filter(|m| {
            let f = m.file_name.to_lowercase();
            f == w || f.strip_suffix(".disabled") == Some(w.as_str())
        })
        .collect();
    let hits = if by_file.is_empty() {
        list.iter()
            .filter(|m| !m.meta.id.is_empty() && m.meta.id.eq_ignore_ascii_case(which))
            .collect()
    } else {
        by_file
    };
    match hits.as_slice() {
        [] => Err(format!("no mod matches {which}. See: kokomc mods list {instance}").into()),
        [m] => {
            let to = kokomc_core::mods::set_enabled(m, enable)?;
            println!(
                "{} {}",
                if enable { "enabled" } else { "disabled" },
                to.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            );
            Ok(())
        }
        many => Err(format!(
            "{which} matches {} jars ({}). Use the exact file name",
            many.len(),
            many.iter()
                .map(|m| m.file_name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )
        .into()),
    }
}

pub(crate) async fn skin_cmd(
    layout: &Layout,
    settings: &Settings,
    cmd: SkinCmd,
) -> Result<(), Box<dyn std::error::Error>> {
    use kokomc_core::skins::{SkinApi, Variant};
    let accounts = Accounts::load(&layout.accounts_file())?;
    match accounts.active_account() {
        Some(a) if a.kind == kokomc_core::accounts::AccountKind::Microsoft => {}
        Some(_) => {
            return Err("skins belong to a Microsoft account. The active profile is local, so there is nothing to change. Sign in with `kokomc login` and pick that account with `kokomc account use`.".into())
        }
        None => return Err("no account yet. Sign in with `kokomc login`, or add a local profile with `kokomc account add-offline NAME`".into()),
    }
    let acct = kokomc_core::service::launch_account(layout, settings, &Keychain).await?;
    let api = SkinApi::new(downloader(settings)?);
    match cmd {
        SkinCmd::Show { json } => {
            let p = api.profile(&acct.access_token).await?;
            if json {
                let skin = p
                    .active_skin()
                    .map(|s| serde_json::json!({"id": s.id, "variant": s.variant, "url": s.url}));
                let capes: Vec<_> = p.capes.iter().map(|c| serde_json::json!({"id": c.id, "alias": c.alias, "active": c.state == "ACTIVE"})).collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"name": p.name, "skin": skin, "capes": capes})
                    )?
                );
            } else {
                println!("{}", p.name);
                match p.active_skin() {
                    Some(s) => println!("skin   {} ({})", s.variant.to_lowercase(), s.url),
                    None => println!("skin   none"),
                }
                for c in &p.capes {
                    println!(
                        "cape   {} {} {}",
                        c.id,
                        c.alias,
                        if c.state == "ACTIVE" { "(worn)" } else { "" }
                    );
                }
            }
        }
        SkinCmd::Set { png, variant } => {
            let v = Variant::parse(&variant).ok_or("--variant is classic or slim")?;
            let bytes = std::fs::read(&png)?;
            api.set_skin_png(&acct.access_token, v, &bytes).await?;
            println!("skin uploaded");
        }
        SkinCmd::Cape { id, none } => {
            if none {
                api.hide_cape(&acct.access_token).await?;
                println!("cape removed");
            } else {
                let id = id.ok_or("give a cape id, or --none")?;
                api.set_cape(&acct.access_token, &id).await?;
                println!("cape changed");
            }
        }
    }
    Ok(())
}

pub(crate) async fn local_server(
    layout: &Layout,
    settings: &Settings,
    cmd: LocalServerCmd,
) -> R<()> {
    use kokomc_core::localserver as ls;
    let root = layout.root().join("servers");
    let dir_of = |n: &str| -> R<PathBuf> {
        if n.is_empty() || n.contains(['/', '\\']) || n.starts_with('.') {
            return Err("server name must be a plain folder name".into());
        }
        Ok(root.join(n))
    };
    match cmd {
        LocalServerCmd::Setup {
            name,
            kind,
            mc,
            accept_eula,
            replace,
        } => {
            let kind = ls::Kind::parse(&kind).ok_or("kind is vanilla, paper or fabric")?;
            let dir = dir_of(&name)?;
            // set up writes into an existing server's folder, so on another version it replaces that
            // server in place. The rule lives here, not only in the page's muted button: a script or
            // any other caller gets the same refusal.
            if let Some(why) = ls::replace_refusal(&name, &ls::read_mc(&dir), &mc, replace) {
                return Err(why.into());
            }
            let d = downloader(settings)?;
            let jar = ls::resolve(&d, &ls::Endpoints::default(), kind, &mc).await?;
            ls::install(&d, &dir, &jar).await?;
            ls::write_mc(&dir, &mc)?;
            ls::write_kind(&dir, kind)?;
            if accept_eula {
                ls::accept_eula(&dir)?;
            }
            println!("server ready in {}", dir.display());
            if !accept_eula {
                println!("Before it can start, read https://aka.ms/MinecraftEULA and re-run setup with --accept-eula if you agree.");
            }
        }
        LocalServerCmd::Geyser { name } => {
            let dir = dir_of(&name)?;
            if !dir.join("server.jar").is_file() {
                return Err(format!("no server {name}: set up a Paper server first").into());
            }
            let d = downloader(settings)?;
            let plugins = dir.join("plugins");
            std::fs::create_dir_all(&plugins)?;
            for (project, platform, file) in [
                ("geyser", "spigot", "Geyser-Spigot.jar"),
                ("floodgate", "spigot", "floodgate-spigot.jar"),
            ] {
                let jar =
                    kokomc_core::geyser::resolve(&d, kokomc_core::geyser::API, project, platform)
                        .await?;
                let mut job = kokomc_core::download::Job::new(
                    &jar.url,
                    plugins.join(file),
                    NetPurpose::ServerFiles,
                );
                if let Some(h) = &jar.sha256 {
                    job.hash = Some(kokomc_core::download::Hash::Sha256(h.clone()));
                }
                d.run(vec![job], None).await?;
                println!("installed {file}");
            }
            println!("{}", kokomc_core::geyser::NOTES);
        }
        LocalServerCmd::Run { name, memory } => {
            let dir = dir_of(&name)?;
            if !dir.join("server.jar").is_file() {
                return Err(format!(
                    "no server {name}: run `kokomc local-server setup {name} --mc VERSION`"
                )
                .into());
            }
            if !ls::eula_accepted(&dir) {
                return Err("the Minecraft EULA is not accepted for this server. Read https://aka.ms/MinecraftEULA, then run setup again with --accept-eula".into());
            }
            let mc = ls::read_mc(&dir);
            let need = ls::server_java_major(mc.trim());
            let installs = kokomc_core::java::detect(layout).await;
            let java = match need {
                Some(need) => match kokomc_core::java::pick(&installs, need) {
                    Some(j) => j.clone(),
                    None => {
                        // Ask the rules before announcing anything: an announcement followed by a
                        // refusal reads as two answers to one press, and the person has to work out
                        // which to believe. When it refuses, the refusal is the only thing said.
                        let dl = downloader(settings)?;
                        if !dl.permits(NetPurpose::JavaRuntime) {
                            return Err(dl.refusal(NetPurpose::JavaRuntime).into());
                        }
                        // Name the download and its address before it starts, so it is never a
                        // surprise and the file can be found again.
                        println!(
                            "no Java {need} on this machine, fetching Adoptium Temurin {need} once, into {}",
                            layout.java().display()
                        );
                        kokomc_core::java::install_managed(
                            layout,
                            &dl,
                            kokomc_core::java::ADOPTIUM_API,
                            need,
                        )
                        .await?
                    }
                },
                // A snapshot, or a version past the mapping: run it on the newest Java here rather
                // than guessing a number, and let the server's own message be the judge.
                None => installs.last().cloned().ok_or_else(|| {
                    format!(
                        "cannot tell which Java Minecraft {mc} needs, and there is no Java on this machine to try"
                    )
                })?,
            };
            println!(
                "starting with Java {} ({})",
                java.major,
                java.path.display()
            );
            let mut child =
                kokomc_core::platform::with_no_window(std::process::Command::new(&java.path))
                    .args(ls::run_args(memory))
                    .current_dir(&dir)
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()?;
            // The server's own words matter more than its exit code: a jar that refuses to run says
            // why on one of these two pipes, and "exit status: 1" on its own hides it.
            let errs = child.stderr.take().map(|e| {
                std::thread::spawn(move || {
                    use std::io::BufRead;
                    let mut tail = String::new();
                    for line in std::io::BufReader::new(e).lines().map_while(Result::ok) {
                        println!("{line}");
                        if !line.trim().is_empty() {
                            tail = line;
                        }
                    }
                    tail
                })
            });
            let mut last = String::new();
            if let Some(out) = child.stdout.take() {
                use std::io::BufRead;
                for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                    println!("{line}");
                    if !line.trim().is_empty() {
                        last = line;
                    }
                }
            }
            let status = child.wait()?;
            if let Some(handle) = errs {
                if let Ok(tail) = handle.join() {
                    if !tail.trim().is_empty() {
                        last = tail;
                    }
                }
            }
            if let Some(msg) = ls::exit_message(status.success(), &status.to_string(), &last) {
                return Err(msg.into());
            }
            println!("server stopped ({status})");
        }
        LocalServerCmd::List => {
            for e in ls::list(&root) {
                println!(
                    "{}\t{}\t{}",
                    e.name,
                    if e.mc.is_empty() { "-" } else { e.mc.as_str() },
                    ls::kind_label(e.kind)
                );
            }
        }
    }
    Ok(())
}

fn roff(s: &str) -> String {
    let mut o = s.replace('\\', "\\\\").replace('-', "\\-");
    if o.starts_with('.') || o.starts_with('\'') {
        o.insert_str(0, "\\&");
    }
    o
}

/// A manual page in roff, built from the clap command tree (no extra dependency).
pub(crate) fn man_page(cmd: &clap::Command) -> String {
    let mut o = String::new();
    o.push_str(&format!(
        ".TH KOKOMC 1 \"\" \"kokomc {}\"\n",
        env!("CARGO_PKG_VERSION")
    ));
    o.push_str(".SH NAME\nkokomc \\- a small Minecraft launcher with a Slint window and a full command line\n");
    o.push_str(".SH SYNOPSIS\n.B kokomc\n[\\fIOPTIONS\\fR] [\\fICOMMAND\\fR]\n");
    o.push_str(".SH DESCRIPTION\nRun without a command to open the window. Every feature also has a command; most take \\fB\\-\\-json\\fR.\n");
    o.push_str(".SH COMMANDS\n");
    for sub in cmd.get_subcommands() {
        o.push_str(&format!(".TP\n.B {}\n", roff(sub.get_name())));
        if let Some(a) = sub.get_about() {
            o.push_str(&format!("{}\n", roff(&a.to_string())));
        }
    }
    o.push_str(".SH FILES\nData lives in the folder shown by \\fBkokomc doctor\\fR. A file named \\fBkokomc\\-portable\\fR next to the program keeps everything beside it.\n");
    o
}

#[cfg(test)]
mod man_tests {
    use super::*;

    #[test]
    fn man_page_lists_commands_and_escapes() {
        let page = man_page(&<Cli as clap::CommandFactory>::command());
        assert!(page.starts_with(".TH KOKOMC 1"));
        assert!(page.contains(".B launch\n"));
        assert!(page.contains(".B doctor\n"));
        assert_eq!(roff("a-b"), "a\\-b");
        assert!(roff(".x").starts_with("\\&"));
    }
}

#[cfg(test)]
mod word_tests {
    use super::*;

    fn all_help(cmd: &mut clap::Command) -> String {
        let mut out = cmd.render_long_help().to_string();
        for sub in cmd.get_subcommands_mut() {
            out.push_str(&all_help(sub));
        }
        out
    }

    #[test]
    fn a_profile_is_local_in_a_sentence_and_offline_only_as_an_identifier() {
        use kokomc_core::accounts::AccountKind;
        assert_eq!(kind_label(AccountKind::Offline), "local");
        assert_eq!(kind_label(AccountKind::Microsoft), "microsoft");
        // The identity a file and a script carry does not move.
        assert_eq!(kind_name(AccountKind::Offline), "offline");
        assert_eq!(kind_name(AccountKind::Microsoft), "microsoft");
    }

    #[test]
    fn no_help_line_calls_a_profile_offline() {
        let mut cmd = <Cli as clap::CommandFactory>::command();
        let help = all_help(&mut cmd);
        assert!(
            help.contains("Add a local profile"),
            "the help lost its word"
        );
        assert!(help.contains("add-offline"), "the command name moved");
        // Case-folded: the sentence that survived the first sweep was "Offline profiles and
        // Microsoft accounts", with a capital O, and both the sweep and this test looked for the
        // lowercase words.
        let help = help.to_lowercase();
        for retired in ["offline profile", "offline account", "offline name"] {
            assert!(
                !help.contains(retired),
                "a profile is still called {retired} somewhere in the help"
            );
        }
    }
}

/// The keys instance show leads with, in order. The record holds about forty fields because the
/// launcher has to remember them, but a person asking about one instance came for a handful: on
/// 0.1.168 the answer was forty raw lines with the whole bedrock block in front of a Java instance,
/// which reads as a debug dump. The rest stays behind --raw, and --json is unchanged, so nothing is
/// hidden from a script.
fn summary_keys(bedrock: bool) -> &'static [&'static str] {
    if bedrock {
        &["name", "id", "edition", "game", "group", "notes"]
    } else {
        &[
            "name",
            "id",
            "edition",
            "minecraft",
            "loader",
            "memory",
            "java",
            "group",
            "notes",
        ]
    }
}

/// The summary lines, built from the same record --json prints. A bedrock key never reaches a Java
/// instance because the key list is chosen by edition, not filtered afterwards.
fn show_summary(v: &serde_json::Value, bedrock: bool) -> Vec<String> {
    let mut out = Vec::new();
    for k in summary_keys(bedrock) {
        let text = match *k {
            "loader" => {
                let kind = v["loader"].as_str().unwrap_or("");
                let ver = v["loader_version"].as_str().unwrap_or("");
                format!("{kind} {ver}").trim().to_string()
            }
            "game" => {
                let g = v["bedrock_game"].as_str().unwrap_or("");
                if g.is_empty() {
                    "not chosen yet".to_string()
                } else {
                    g.to_string()
                }
            }
            "memory" => format!("{} to {} MB", v["min_mem_mb"], v["max_mem_mb"]),
            "java" => {
                let j = v["java"].as_str().unwrap_or("");
                if j.is_empty() {
                    "auto (managed or system)".to_string()
                } else {
                    j.to_string()
                }
            }
            "group" | "notes" => {
                let s = v[k].as_str().unwrap_or("");
                if s.is_empty() {
                    continue;
                }
                s.to_string()
            }
            _ => v[k]
                .as_str()
                .map(|s| s.to_string())
                .unwrap_or_else(|| v[k].to_string()),
        };
        out.push(format!("{k:<10} {text}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::show_summary;

    fn java_record() -> serde_json::Value {
        serde_json::json!({
            "name": "inlist", "id": "inlist", "edition": "java", "minecraft": "1.21.4",
            "loader": "vanilla", "loader_version": "", "min_mem_mb": 512, "max_mem_mb": 4096,
            "java": "", "group": "", "notes": "", "bedrock_game": "/nowhere/game.apk"
        })
    }

    #[test]
    fn a_java_summary_leads_with_what_a_person_came_for() {
        let text = show_summary(&java_record(), false).join(
            "
",
        );
        assert!(text.contains("minecraft  1.21.4"), "{text}");
        assert!(text.contains("loader     vanilla"), "{text}");
        assert!(text.contains("memory     512 to 4096 MB"), "{text}");
        assert!(
            text.contains("java       auto (managed or system)"),
            "{text}"
        );
        assert!(
            !text.contains("bedrock"),
            "no bedrock key on a Java instance: {text}"
        );
        assert!(
            !text.contains("notes"),
            "an empty note is not a line: {text}"
        );
    }

    #[test]
    fn a_bedrock_summary_names_the_game_and_no_java() {
        let mut v = java_record();
        v["edition"] = serde_json::json!("bedrock");
        v["bedrock_game"] = serde_json::json!("1.21.0");
        let text = show_summary(&v, true).join(
            "
",
        );
        assert!(text.contains("game       1.21.0"), "{text}");
        assert!(!text.contains("minecraft"), "{text}");
        assert!(
            !text.contains("java"),
            "no java line on a Bedrock instance: {text}"
        );
    }
}
