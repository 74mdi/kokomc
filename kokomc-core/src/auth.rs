//! Microsoft sign-in with the device code flow, then Xbox Live, XSTS and Minecraft services.
//!
//! This is the only account path in kokomc Launcher. It needs an Azure app (client) id, see
//! docs/microsoft-login.md. Nothing here has been run against the real Microsoft servers.

use crate::download::Downloader;
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("no Microsoft client id is set, see docs/microsoft-login.md")]
    NoClientId,
    #[error("network: {0}")]
    Network(String),
    #[error("the sign-in code expired, start again")]
    Expired,
    #[error("sign-in was declined")]
    Declined,
    #[error("this Microsoft account has no Xbox profile, sign in at xbox.com once and try again")]
    NoXbox,
    #[error("Xbox Live is not available in this account's country")]
    XboxCountry,
    #[error("this is a child account, an adult must add it to a Microsoft family first")]
    ChildAccount,
    #[error("Xbox sign-in failed with code {0}")]
    Xsts(u64),
    #[error("this account does not own Minecraft: Java Edition")]
    NoGame,
    #[error("Minecraft services refused the login, the app id may not be approved yet, see docs/microsoft-login.md ({0})")]
    McRefused(String),
    #[error("unexpected reply: {0}")]
    Bad(String),
}

#[derive(Debug, Clone)]
pub struct AuthEndpoints {
    pub device_code: String,
    pub token: String,
    pub xbl: String,
    pub xsts: String,
    pub mc_login: String,
    pub mc_profile: String,
    pub mc_entitlements: String,
}

impl Default for AuthEndpoints {
    fn default() -> AuthEndpoints {
        AuthEndpoints {
            device_code: "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode"
                .into(),
            token: "https://login.microsoftonline.com/consumers/oauth2/v2.0/token".into(),
            xbl: "https://user.auth.xboxlive.com/user/authenticate".into(),
            xsts: "https://xsts.auth.xboxlive.com/xsts/authorize".into(),
            mc_login: "https://api.minecraftservices.com/authentication/login_with_xbox".into(),
            mc_profile: "https://api.minecraftservices.com/minecraft/profile".into(),
            mc_entitlements: "https://api.minecraftservices.com/entitlements/mcstore".into(),
        }
    }
}

#[derive(Clone)]
pub struct Auth {
    pub client_id: String,
    pub endpoints: AuthEndpoints,
    pub dl: Downloader,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceCode {
    pub user_code: String,
    pub device_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    #[serde(default = "five")]
    pub interval: u64,
}

fn five() -> u64 {
    5
}

#[derive(Debug, Clone)]
pub struct MsTokens {
    pub access_token: String,
    pub refresh_token: String,
}

#[derive(Debug, Clone)]
pub struct Session {
    pub access_token: String,
    pub expires_in: u64,
    pub uuid: String,
    pub name: String,
    pub xuid: String,
}

#[derive(Debug, Deserialize)]
struct TokenReply {
    #[serde(default)]
    access_token: String,
    #[serde(default)]
    refresh_token: String,
    #[serde(default)]
    error: String,
}

#[derive(Debug, Deserialize)]
struct XblReply {
    #[serde(rename = "Token")]
    token: String,
    #[serde(rename = "DisplayClaims")]
    claims: Claims,
}

#[derive(Debug, Deserialize)]
struct Claims {
    xui: Vec<Xui>,
}

#[derive(Debug, Deserialize)]
struct Xui {
    uhs: String,
    #[serde(default)]
    xid: String,
}

#[derive(Debug, Deserialize)]
struct McLogin {
    access_token: String,
    #[serde(default)]
    expires_in: u64,
}

#[derive(Debug, Deserialize)]
struct Entitlements {
    #[serde(default)]
    items: Vec<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct Profile {
    id: String,
    name: String,
}

const SCOPE: &str = "XboxLive.signin offline_access";

fn net(e: impl std::fmt::Display) -> AuthError {
    AuthError::Network(e.to_string())
}

/// Dashed UUID from the 32 hex characters Mojang returns.
pub fn dash_uuid(id: &str) -> String {
    if id.len() == 32 && id.is_ascii() {
        format!(
            "{}-{}-{}-{}-{}",
            &id[..8],
            &id[8..12],
            &id[12..16],
            &id[16..20],
            &id[20..]
        )
    } else {
        id.to_string()
    }
}

pub fn xsts_error(code: u64) -> AuthError {
    match code {
        2148916233 => AuthError::NoXbox,
        2148916235 => AuthError::XboxCountry,
        2148916236..=2148916238 => AuthError::ChildAccount,
        c => AuthError::Xsts(c),
    }
}

impl Auth {
    pub fn new(client_id: &str, dl: Downloader) -> Result<Auth, AuthError> {
        if client_id.trim().is_empty() {
            return Err(AuthError::NoClientId);
        }
        Ok(Auth {
            client_id: client_id.trim().to_string(),
            endpoints: AuthEndpoints::default(),
            dl,
        })
    }

    async fn post_form(&self, url: &str, form: &[(&str, &str)]) -> Result<String, AuthError> {
        let body = form
            .iter()
            .map(|(k, v)| format!("{}={}", urlenc(k), urlenc(v)))
            .collect::<Vec<_>>()
            .join("&");
        let r = self
            .dl
            .client()
            .post(url)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await
            .map_err(net)?;
        r.text().await.map_err(net)
    }

    async fn post_json(
        &self,
        url: &str,
        body: serde_json::Value,
    ) -> Result<(u16, String), AuthError> {
        let r = self
            .dl
            .client()
            .post(url)
            .header("content-type", "application/json")
            .header("accept", "application/json")
            .body(body.to_string())
            .send()
            .await
            .map_err(net)?;
        let status = r.status().as_u16();
        Ok((status, r.text().await.map_err(net)?))
    }

    pub async fn start_device(&self) -> Result<DeviceCode, AuthError> {
        let text = self
            .post_form(
                &self.endpoints.device_code,
                &[("client_id", &self.client_id), ("scope", SCOPE)],
            )
            .await?;
        serde_json::from_str(&text).map_err(|_| AuthError::Bad(short(&text)))
    }

    /// Wait for the user to finish in the browser. Polls at the interval Microsoft gave.
    pub async fn finish_device(&self, code: &DeviceCode) -> Result<MsTokens, AuthError> {
        let mut interval = code.interval.max(1);
        let deadline = std::time::Instant::now() + Duration::from_secs(code.expires_in);
        loop {
            tokio::time::sleep(Duration::from_secs(interval)).await;
            if std::time::Instant::now() > deadline {
                return Err(AuthError::Expired);
            }
            let text = self
                .post_form(
                    &self.endpoints.token,
                    &[
                        ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                        ("client_id", &self.client_id),
                        ("device_code", &code.device_code),
                    ],
                )
                .await?;
            let r: TokenReply =
                serde_json::from_str(&text).map_err(|_| AuthError::Bad(short(&text)))?;
            match r.error.as_str() {
                "" => {
                    return Ok(MsTokens {
                        access_token: r.access_token,
                        refresh_token: r.refresh_token,
                    })
                }
                "authorization_pending" => {}
                "slow_down" => interval += 5,
                "expired_token" => return Err(AuthError::Expired),
                "authorization_declined" | "access_denied" => return Err(AuthError::Declined),
                other => return Err(AuthError::Bad(other.to_string())),
            }
        }
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<MsTokens, AuthError> {
        let text = self
            .post_form(
                &self.endpoints.token,
                &[
                    ("grant_type", "refresh_token"),
                    ("client_id", &self.client_id),
                    ("refresh_token", refresh_token),
                    ("scope", SCOPE),
                ],
            )
            .await?;
        let r: TokenReply =
            serde_json::from_str(&text).map_err(|_| AuthError::Bad(short(&text)))?;
        if !r.error.is_empty() {
            return Err(AuthError::Bad(r.error));
        }
        // A refresh may not return a new refresh token. Keep the old one then.
        let refresh_token = if r.refresh_token.is_empty() {
            refresh_token.to_string()
        } else {
            r.refresh_token
        };
        Ok(MsTokens {
            access_token: r.access_token,
            refresh_token,
        })
    }

    /// Microsoft token to a Minecraft session: Xbox Live, XSTS, Minecraft services, ownership check, profile.
    pub async fn minecraft_session(&self, ms_access: &str) -> Result<Session, AuthError> {
        let (st, text) = self
            .post_json(
                &self.endpoints.xbl,
                json!({"Properties":{"AuthMethod":"RPS","SiteName":"user.auth.xboxlive.com","RpsTicket":format!("d={ms_access}")},"RelyingParty":"http://auth.xboxlive.com","TokenType":"JWT"}),
            )
            .await?;
        if st >= 400 {
            return Err(AuthError::Bad(format!("xbox live {st}")));
        }
        let xbl: XblReply =
            serde_json::from_str(&text).map_err(|_| AuthError::Bad(short(&text)))?;

        let (st, text) = self
            .post_json(&self.endpoints.xsts, json!({"Properties":{"SandboxId":"RETAIL","UserTokens":[xbl.token]},"RelyingParty":"rp://api.minecraftservices.com/","TokenType":"JWT"}))
            .await?;
        if st == 401 {
            let code = serde_json::from_str::<serde_json::Value>(&text)
                .ok()
                .and_then(|v| v.get("XErr").and_then(|x| x.as_u64()))
                .unwrap_or(0);
            return Err(xsts_error(code));
        }
        if st >= 400 {
            return Err(AuthError::Bad(format!("xsts {st}")));
        }
        let xsts: XblReply =
            serde_json::from_str(&text).map_err(|_| AuthError::Bad(short(&text)))?;
        let xui = xsts
            .claims
            .xui
            .first()
            .ok_or_else(|| AuthError::Bad("no user hash".into()))?;

        let (st, text) = self
            .post_json(
                &self.endpoints.mc_login,
                json!({"identityToken": format!("XBL3.0 x={};{}", xui.uhs, xsts.token)}),
            )
            .await?;
        if st >= 400 {
            return Err(AuthError::McRefused(format!("http {st}")));
        }
        let login: McLogin =
            serde_json::from_str(&text).map_err(|_| AuthError::Bad(short(&text)))?;

        let owns = self
            .get_json(&self.endpoints.mc_entitlements, &login.access_token)
            .await?;
        let ent: Entitlements =
            serde_json::from_str(&owns.1).map_err(|_| AuthError::Bad(short(&owns.1)))?;
        let (st, text) = self
            .get_json(&self.endpoints.mc_profile, &login.access_token)
            .await?;
        if st == 404 || (ent.items.is_empty() && st >= 400) {
            return Err(AuthError::NoGame);
        }
        if st >= 400 {
            return Err(AuthError::Bad(format!("profile {st}")));
        }
        let p: Profile = serde_json::from_str(&text).map_err(|_| AuthError::Bad(short(&text)))?;
        Ok(Session {
            access_token: login.access_token,
            expires_in: login.expires_in,
            uuid: dash_uuid(&p.id),
            name: p.name,
            xuid: xui.xid.clone(),
        })
    }

    async fn get_json(&self, url: &str, bearer: &str) -> Result<(u16, String), AuthError> {
        let r = self
            .dl
            .client()
            .get(url)
            .header("authorization", format!("Bearer {bearer}"))
            .send()
            .await
            .map_err(net)?;
        let st = r.status().as_u16();
        Ok((st, r.text().await.map_err(net)?))
    }
}

use crate::util::urlenc;

fn short(s: &str) -> String {
    s.chars().take(120).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_dashes() {
        assert_eq!(
            dash_uuid("069a79f444e94726a5befca90e38aaf5"),
            "069a79f4-44e9-4726-a5be-fca90e38aaf5"
        );
        assert_eq!(dash_uuid("short"), "short");
    }

    #[test]
    fn form_encoding() {
        assert_eq!(
            urlenc("XboxLive.signin offline_access"),
            "XboxLive.signin%20offline_access"
        );
        assert_eq!(
            urlenc("urn:ietf:params:oauth:grant-type:device_code"),
            "urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Adevice_code"
        );
    }

    #[test]
    fn xsts_codes_have_plain_messages() {
        assert!(matches!(xsts_error(2148916233), AuthError::NoXbox));
        assert!(matches!(xsts_error(2148916238), AuthError::ChildAccount));
        assert!(matches!(xsts_error(2148916235), AuthError::XboxCountry));
        assert!(matches!(xsts_error(7), AuthError::Xsts(7)));
    }

    #[test]
    fn needs_a_client_id() {
        let dl = Downloader::new(1, "t", crate::settings::NetRules::all()).unwrap();
        assert!(matches!(Auth::new("  ", dl), Err(AuthError::NoClientId)));
    }
}
