//! `mods` subcommand and Modrinth add flow, split out of main.rs.

use crate::cli::*;
use crate::cmds::toggle_mod;

pub(crate) async fn mods(layout: &Layout, settings: &Settings, cmd: ModsCmd) -> R<()> {
    if !settings.allows_network(kokomc_core::settings::NetPurpose::ModApis)
        && !matches!(
            cmd,
            ModsCmd::List { .. }
                | ModsCmd::Enable { .. }
                | ModsCmd::Disable { .. }
                | ModsCmd::ExportList { .. }
        )
    {
        return Err(if settings.offline_mode {
            "offline mode is on, so the mod sites were not contacted".into()
        } else {
            "mod APIs are switched off in settings".into()
        });
    }
    match cmd {
        ModsCmd::Update { instance, apply } => {
            let inst = find(layout, &instance)?;
            let dl = downloader(settings)?;
            let mr = kokomc_core::modrinth::Modrinth::new(dl.clone());
            let ups = kokomc_core::modupdate::plan(&inst, &mr).await?;
            if ups.is_empty() {
                println!("everything is up to date");
            }
            for u in &ups {
                println!("{}  ->  {} ({})", u.old_name, u.new.filename, u.new_version);
            }
            if apply && !ups.is_empty() {
                let done = kokomc_core::modupdate::apply(&inst, &dl, &ups).await?;
                println!(
                    "updated {}. Undo with: kokomc mods undo {instance} (snapshot {})",
                    ups.len(),
                    done.snapshot.display()
                );
                if !done.left_behind.is_empty() {
                    println!(
                        "{} could not be removed and {} still in mods: {}. Two files for one mod is \
what stops the game from starting, so delete the old one by hand.",
                        done.left_behind.len(),
                        if done.left_behind.len() == 1 { "is" } else { "are" },
                        done.left_behind.join(", ")
                    );
                }
            } else if !ups.is_empty() {
                println!("dry run, nothing changed. Run again with --apply.");
            }
        }
        ModsCmd::Bisect { cmd } => {
            fn report(out: kokomc_core::bisect::Outcome) {
                match out {
                    kokomc_core::bisect::Outcome::Launched {
                        round,
                        suspects,
                        enabled,
                    } => println!(
                        "round {round}: {suspects} suspects, {enabled} enabled. Launch the game, then run `kokomc mods bisect good` or `bad`."
                    ),
                    kokomc_core::bisect::Outcome::Found(name) => println!(
                        "the culprit is {name}. Fix or remove it, then run `kokomc mods bisect stop`."
                    ),
                }
            }
            match cmd {
                BisectCmd::Start { instance } => report(kokomc_core::bisect::Bisect::start(
                    &find(layout, &instance)?,
                )?),
                BisectCmd::Good { instance } => report(kokomc_core::bisect::Bisect::good(&find(
                    layout, &instance,
                )?)?),
                BisectCmd::Bad { instance } => {
                    report(kokomc_core::bisect::Bisect::bad(&find(layout, &instance)?)?)
                }
                BisectCmd::Stop { instance } => {
                    kokomc_core::bisect::Bisect::stop(&find(layout, &instance)?)?;
                    println!("bisection stopped, all mods re-enabled");
                }
            }
        }
        ModsCmd::Undo { instance } => {
            let inst = find(layout, &instance)?;
            let Some(snap) = kokomc_core::modupdate::latest_snapshot(&inst) else {
                return Err("no snapshot to restore".into());
            };
            let n = kokomc_core::modupdate::restore(&inst, &snap)?;
            // The window shows this line as it is, and a path inside the launcher's own folder
            // tells a person nothing they can act on. The count is the part they can check.
            println!(
                "restored {} from the last snapshot",
                kokomc_core::util::count(n, "file", "files")
            );
        }
        ModsCmd::CfSearch { query, mc, loader } => {
            let cf = kokomc_core::curseforge::CurseForge::new(
                downloader(settings)?,
                &settings.curseforge_key(),
            )?;
            let kind = match loader {
                Some(l) => loader_kind(&l)?,
                None => LoaderKind::Vanilla,
            };
            for m in cf.search(&query, kind, mc.as_deref()).await? {
                println!(
                    "{:<10} {:<28} {:>10.0} downloads  {}",
                    m.id, m.name, m.download_count, m.summary
                );
            }
        }
        ModsCmd::CfAdd { instance, mod_id } => {
            let inst = find(layout, &instance)?;
            if inst.config.loader.kind == LoaderKind::Vanilla {
                return Err("this instance has no mod loader".into());
            }
            let dl = downloader(settings)?;
            let cf =
                kokomc_core::curseforge::CurseForge::new(dl.clone(), &settings.curseforge_key())?;
            let plan = cf
                .plan_install(
                    mod_id,
                    inst.config.loader.kind,
                    &inst.config.mc_version,
                    &Default::default(),
                )
                .await?;
            let jobs = plan
                .iter()
                .map(|p| kokomc_core::curseforge::job_for(p, &inst.mods_dir()))
                .collect();
            dl.run(jobs, Some(file_progress())).await?;
            for p in plan {
                println!(
                    "installed {}{}",
                    p.filename,
                    if p.is_dependency {
                        " (needed by it)"
                    } else {
                        ""
                    }
                );
            }
        }
        ModsCmd::Loadouts { instance, cmd } => {
            let inst = find(layout, &instance)?;
            match cmd {
                LoadoutCmd::Save { name } => {
                    let n = kokomc_core::loadouts::save(&inst, &name)?;
                    println!(
                        "saved loadout {name} ({})",
                        kokomc_core::util::count(n, "mod", "mods")
                    );
                }
                LoadoutCmd::Apply { name } => {
                    let done = kokomc_core::loadouts::apply(&inst, &name)?;
                    println!(
                        "applied loadout {name} ({} changed)",
                        kokomc_core::util::count(done.changed, "mod", "mods")
                    );
                    if !done.failed.is_empty() {
                        let names: Vec<&str> =
                            done.failed.iter().map(|(n, _)| n.as_str()).collect();
                        println!(
                            "{} could not be switched and {} as {}: {}. The folder is part loadout \
and part not.",
                            kokomc_core::util::count(done.failed.len(), "mod", "mods"),
                            if done.failed.len() == 1 { "is" } else { "are" },
                            if done.failed.len() == 1 { "it was" } else { "they were" },
                            names.join(", ")
                        );
                    }
                }
                LoadoutCmd::List => {
                    for name in kokomc_core::loadouts::list(&inst) {
                        println!("{name}");
                    }
                }
                LoadoutCmd::Delete { name } => {
                    if kokomc_core::loadouts::delete(&inst, &name)? {
                        println!("deleted loadout {name}");
                    } else {
                        return Err(format!("no loadout named {name}").into());
                    }
                }
            }
        }
        ModsCmd::List { instance, json } => {
            let inst = find(layout, &instance)?;
            let list = kokomc_core::mods::list(&inst.mods_dir());
            if json {
                let rows: Vec<_> = list
                    .iter()
                    .map(|m| serde_json::json!({"file": m.file_name, "enabled": m.enabled, "id": m.meta.id, "name": m.meta.name, "version": m.meta.version, "loader": m.meta.loader, "side": m.meta.side}))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&rows)?);
                return Ok(());
            }
            for m in &list {
                let side = match m.meta.side.as_str() {
                    "client" | "server" => format!(" ({})", m.meta.side),
                    _ => String::new(),
                };
                println!(
                    "{} {:<40} {:<24} {}{}",
                    if m.enabled { "on " } else { "off" },
                    m.file_name,
                    m.meta.id,
                    m.meta.version,
                    side
                );
            }
            for (id, files) in kokomc_core::mods::duplicates(&list) {
                eprintln!("duplicate mod {id}: {}", files.join(", "));
            }
        }
        ModsCmd::Enable { instance, which } => toggle_mod(layout, &instance, &which, true)?,
        ModsCmd::Disable { instance, which } => toggle_mod(layout, &instance, &which, false)?,
        ModsCmd::Verify { instance, json } => {
            let inst = find(layout, &instance)?;
            let list = kokomc_core::mods::list(&inst.mods_dir());
            let mut hashes = Vec::new();
            for m in &list {
                hashes.push(kokomc_core::modupdate::sha1_of(&m.path)?);
            }
            let mr = kokomc_core::modrinth::Modrinth::new(downloader(settings)?);
            let known = mr.identify(&hashes).await?;
            let rows: Vec<_> = list
                .iter()
                .zip(&hashes)
                .map(|(m, h)| match known.get(h) {
                    Some(v) => serde_json::json!({"file": m.file_name, "status": "published", "project": v.project_id, "version": v.version_number}),
                    None => serde_json::json!({"file": m.file_name, "status": "unknown"}),
                })
                .collect();
            if json {
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else {
                for r in &rows {
                    println!(
                        "{:<10} {}",
                        r["status"].as_str().unwrap_or(""),
                        r["file"].as_str().unwrap_or("")
                    );
                }
                let unknown = rows.iter().filter(|r| r["status"] == "unknown").count();
                println!(
                    "{} of {} jars match a file published on Modrinth",
                    rows.len() - unknown,
                    rows.len()
                );
            }
        }
        ModsCmd::ExportList { instance, json } => {
            let inst = find(layout, &instance)?;
            let list = kokomc_core::mods::list(&inst.mods_dir());
            let lines: Vec<String> = list
                .iter()
                .filter(|m| m.enabled)
                .map(|m| {
                    let name = if m.meta.name.is_empty() {
                        &m.meta.id
                    } else {
                        &m.meta.name
                    };
                    if m.meta.version.is_empty() {
                        format!("{name} ({})", m.file_name)
                    } else {
                        format!("{name} {} ({})", m.meta.version, m.file_name)
                    }
                })
                .collect();
            if json {
                println!("{}", serde_json::to_string_pretty(&lines)?);
            } else {
                for l in lines {
                    println!("{l}");
                }
            }
        }
        ModsCmd::Deps { instance, json } => {
            use kokomc_core::mods::DepIssue;
            let inst = find(layout, &instance)?;
            let list = kokomc_core::mods::list(&inst.mods_dir());
            let issues = kokomc_core::mods::deps_check(&list);
            if json {
                let rows: Vec<_> = issues
                    .iter()
                    .map(|i| match i {
                        DepIssue::Missing { by, id, range } => {
                            serde_json::json!({"kind": "missing", "by": by, "id": id, "range": range})
                        }
                        DepIssue::Conflict { by, id, file } => {
                            serde_json::json!({"kind": "conflict", "by": by, "id": id, "file": file})
                        }
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else if issues.is_empty() {
                println!("every declared dependency is satisfied");
            } else {
                for i in &issues {
                    match i {
                        DepIssue::Missing { by, id, range } => {
                            println!("missing  {by} needs {id} ({range}), which is not installed")
                        }
                        DepIssue::Conflict { by, id, file } => {
                            println!("conflict {by} cannot run with {id} ({file})")
                        }
                    }
                }
            }
        }
        ModsCmd::Search {
            query,
            mc,
            loader,
            kind,
            limit,
            offset,
            json,
        } => {
            if !["mod", "resourcepack", "shader", "modpack"].contains(&kind.as_str()) {
                return Err(
                    format!("unknown kind {kind}: mod, resourcepack, shader or modpack").into(),
                );
            }
            let m = kokomc_core::modrinth::Modrinth::new(downloader(settings)?);
            // Only mods filter by loader; other content has no loader builds.
            let lf = if kind == "mod" {
                loader.as_deref()
            } else {
                None
            };
            let limit = limit.clamp(1, 50);
            let r = m
                .search(&query, &kind, lf, mc.as_deref(), offset, limit)
                .await?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string(&r.hits).map_err(|e| e.to_string())?
                );
            } else {
                for h in r.hits {
                    println!(
                        "{:<24} {:<28} {:>10} downloads  {}",
                        h.slug, h.title, h.downloads, h.description
                    );
                }
            }
        }
        ModsCmd::FtbSearch { query } => {
            let dl = downloader(settings)?;
            let hits = kokomc_core::ftb::search(&dl, &query, 6).await?;
            println!(
                "{}",
                serde_json::to_string(&hits).map_err(|e| e.to_string())?
            );
        }
        ModsCmd::PackInstall { project } => {
            let dl = downloader(settings)?;
            let m = kokomc_core::modrinth::Modrinth::new(dl.clone());
            let p = m.plan_file(&project).await?;
            let tmp = std::env::temp_dir().join(format!("kokomc-pack-{}", p.version_id));
            std::fs::create_dir_all(&tmp)?;
            eprintln!("downloading {}", p.filename);
            dl.run(vec![p.job(&tmp)], None).await?;
            let inst = kokomc_core::mrpack::import(
                &tmp.join(&p.filename),
                &layout.instances(),
                &dl,
                Some(file_progress()),
            )
            .await?;
            println!(
                "imported as {} ({} {})",
                inst.id,
                inst.config.mc_version,
                inst.config.loader.kind.label()
            );
        }
        ModsCmd::Info { project, json } => {
            let m = kokomc_core::modrinth::Modrinth::new(downloader(settings)?);
            let p = m.project(&project).await?;
            if json {
                println!("{}", serde_json::to_string(&p).map_err(|e| e.to_string())?);
            } else {
                println!("{} - {}", p.title, p.description);
                println!("{} downloads, {} followers", p.downloads, p.followers);
                println!();
                println!("{}", p.body);
            }
        }
        ModsCmd::Add {
            instance,
            projects,
            kind,
        } => add_modrinth(layout, settings, &instance, &projects, &kind).await?,
    }
    Ok(())
}

pub(crate) async fn add_modrinth(
    layout: &Layout,
    settings: &Settings,
    instance: &str,
    projects: &[String],
    kind: &str,
) -> R<()> {
    let inst = find(layout, instance)?;
    // Mods need a loader and land in mods/. Resource packs and shaders need
    // no loader and land in their own game-dir folders.
    let (loader, target) = match kind {
        "mod" => (
            Some(match inst.config.loader.kind {
                LoaderKind::Vanilla => return Err("this instance has no mod loader".into()),
                k => k.modrinth_slug(),
            }),
            inst.mods_dir(),
        ),
        "resourcepack" => (None, inst.game_dir().join("resourcepacks")),
        "shader" => (None, inst.game_dir().join("shaderpacks")),
        other => {
            return Err(format!("unknown kind {other}: mod, resourcepack or shader").into());
        }
    };
    std::fs::create_dir_all(&target)?;
    let dl = downloader(settings)?;
    let m = kokomc_core::modrinth::Modrinth::new(dl.clone());
    let mut have: std::collections::BTreeSet<String> = Default::default();
    for project in projects {
        let plan = match &loader {
            Some(l) => {
                m.plan_install(project, l, &inst.config.mc_version, &have)
                    .await?
            }
            None => {
                m.plan_content(project, &inst.config.mc_version, &have)
                    .await?
            }
        };
        let mut jobs = Vec::new();
        let mut skipped = Vec::new();
        for p in &plan {
            if target.join(&p.filename).is_file() {
                skipped.push(p.filename.clone());
            } else {
                jobs.push(p.job(&target));
            }
        }
        dl.run(jobs, Some(file_progress())).await?;
        for p in &plan {
            have.insert(p.project_id.clone());
            if skipped.contains(&p.filename) {
                println!("already there {}", p.filename);
            } else {
                println!(
                    "installed {}{}",
                    p.filename,
                    if p.is_dependency {
                        " (required library)"
                    } else {
                        ""
                    }
                );
            }
        }
    }
    // Some mods only declare Fabric API in their jar, not on Modrinth. Read the installed jars
    // and fetch what they say they need, a few rounds deep. Mods only.
    let mod_loader = loader.clone().unwrap_or_default();
    for _ in 0..if loader.is_some() { 3 } else { 0 } {
        let local = kokomc_core::mods::list(&inst.mods_dir());
        let mut wanted: Vec<String> = Vec::new();
        for issue in kokomc_core::mods::deps_check(&local) {
            if let kokomc_core::mods::DepIssue::Missing { id, .. } = issue {
                let slug = match id.as_str() {
                    "fabric" | "fabric-api" | "fabric-api-base" => {
                        if loader.as_deref() == Some("quilt") {
                            "qsl".to_string()
                        } else {
                            "fabric-api".to_string()
                        }
                    }
                    other => other.to_string(),
                };
                if !wanted.contains(&slug) {
                    wanted.push(slug);
                }
            }
        }
        if wanted.is_empty() {
            break;
        }
        let mut got_any = false;
        for slug in wanted {
            let Ok(plan) = m
                .plan_install(&slug, &mod_loader, &inst.config.mc_version, &have)
                .await
            else {
                println!("still missing: {slug} (not found on Modrinth for this version)");
                continue;
            };
            let jobs: Vec<_> = plan
                .iter()
                .filter(|p| !inst.mods_dir().join(&p.filename).is_file())
                .map(|p| p.job(&inst.mods_dir()))
                .collect();
            got_any |= !jobs.is_empty();
            dl.run(jobs, Some(file_progress())).await?;
            for p in &plan {
                have.insert(p.project_id.clone());
                println!("installed {} (required by an installed mod)", p.filename);
            }
        }
        if !got_any {
            break;
        }
    }
    Ok(())
}
