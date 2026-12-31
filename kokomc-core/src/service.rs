//! Whole operations the CLI and the window both need, with errors turned into plain strings.

use crate::accounts::{AccountRecord, Accounts, SecretStore};
use crate::auth::{Auth, DeviceCode};
use crate::download::Downloader;
use crate::install::Installer;
use crate::instance::{Instance, InstanceConfig, Loader, LoaderKind};
use crate::launch::Account;
use crate::settings::Settings;
use crate::{launcher, Layout};

pub const USER_AGENT: &str = concat!(
    "koko-launcher/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/74mdi/koko-launcher)"
);

pub fn downloader(settings: &Settings) -> Result<Downloader, String> {
    Downloader::with_proxy(
        settings.download_concurrency,
        USER_AGENT,
        &settings.proxy,
        settings.net_rules(),
    )
    .map_err(|e| e.to_string())
}

/// Release versions, newest first. Falls back to the cached manifest when offline.
pub async fn release_versions(layout: &Layout, settings: &Settings) -> Result<Vec<String>, String> {
    let inst = Installer::new(layout.clone(), downloader(settings)?);
    let m = match inst.manifest().await {
        Ok(m) => m,
        Err(e) => inst.cached_manifest().ok_or_else(|| e.to_string())?,
    };
    Ok(m.versions
        .iter()
        .filter(|v| v.kind == crate::meta::VersionKind::Release)
        .map(|v| v.id.clone())
        .collect())
}

/// Create an instance, picking the newest stable loader version when the loader needs one.
pub async fn create_instance(
    layout: &Layout,
    settings: &Settings,
    name: &str,
    mc: &str,
    kind: LoaderKind,
) -> Result<Instance, String> {
    let inst = Installer::new(layout.clone(), downloader(settings)?);
    let version = if kind == LoaderKind::Vanilla {
        String::new()
    } else {
        inst.loader_versions(kind, mc)
            .await
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|(_, stable)| *stable)
            .map(|(v, _)| v)
            .ok_or_else(|| "no stable loader version for that Minecraft version".to_string())?
    };
    let mut cfg = InstanceConfig::new(name, mc, Loader { kind, version });
    cfg.min_mem_mb = Some(settings.default_min_mem_mb);
    cfg.max_mem_mb = Some(settings.default_max_mem_mb);
    cfg.jvm_args = launcher::preset_args(&settings.jvm_preset);
    Instance::create(&layout.instances(), cfg).map_err(|e| e.to_string())
}

pub async fn login_begin(settings: &Settings) -> Result<DeviceCode, String> {
    let auth =
        Auth::new(&settings.client_id(), downloader(settings)?).map_err(|e| e.to_string())?;
    auth.start_device().await.map_err(|e| e.to_string())
}

/// Wait for the user to finish the browser step, then store the account. Returns the player name.
pub async fn login_finish(
    layout: &Layout,
    settings: &Settings,
    code: &DeviceCode,
    store: &dyn SecretStore,
) -> Result<String, String> {
    let auth =
        Auth::new(&settings.client_id(), downloader(settings)?).map_err(|e| e.to_string())?;
    let tokens = auth.finish_device(code).await.map_err(|e| e.to_string())?;
    let session = auth
        .minecraft_session(&tokens.access_token)
        .await
        .map_err(|e| e.to_string())?;
    let mut accounts = Accounts::load(&layout.accounts_file()).map_err(|e| e.to_string())?;
    accounts
        .upsert(
            AccountRecord {
                uuid: session.uuid.clone(),
                name: session.name.clone(),
                kind: crate::accounts::AccountKind::Microsoft,
            },
            &tokens.refresh_token,
            store,
        )
        .map_err(|e| e.to_string())?;
    accounts
        .save(&layout.accounts_file())
        .map_err(|e| e.to_string())?;
    Ok(session.name)
}

/// A fresh game session for the active account, refreshing the stored sign-in.
pub async fn launch_account(
    layout: &Layout,
    settings: &Settings,
    store: &dyn SecretStore,
) -> Result<Account, String> {
    let accounts = Accounts::load(&layout.accounts_file()).map_err(|e| e.to_string())?;
    let rec = accounts
        .active_account()
        .ok_or("no account, sign in first")?
        .clone();
    if rec.kind == crate::accounts::AccountKind::Offline {
        // Developer testing account: the offline UUID Minecraft itself
        // would use, no token. Online-mode servers will refuse it.
        return Ok(Account {
            name: rec.name,
            uuid: rec.uuid,
            access_token: "0".to_string(),
            xuid: String::new(),
            client_id: String::new(),
        });
    }
    let refresh = accounts
        .refresh_token(&rec.uuid, store)
        .map_err(|e| e.to_string())?
        .ok_or("the saved sign-in is gone from the keychain, sign in again")?;
    let auth =
        Auth::new(&settings.client_id(), downloader(settings)?).map_err(|e| e.to_string())?;
    let tokens = auth.refresh(&refresh).await.map_err(|e| e.to_string())?;
    if tokens.refresh_token != refresh {
        store
            .set(
                &format!("refresh-token:{}", rec.uuid),
                &tokens.refresh_token,
            )
            .map_err(|e| e.to_string())?;
    }
    let session = auth
        .minecraft_session(&tokens.access_token)
        .await
        .map_err(|e| e.to_string())?;
    Ok(Account {
        name: session.name,
        uuid: session.uuid,
        access_token: session.access_token,
        xuid: session.xuid,
        client_id: settings.client_id(),
    })
}
