//! Skin and cape manager for Microsoft accounts, through Mojang's own profile API.
//! Nothing here talks to a third-party skin server. Offline profiles have no skin to manage.

use crate::download::Downloader;
use crate::CoreError;
use serde::Deserialize;

pub const API: &str = "https://api.minecraftservices.com/minecraft/profile";

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Skin {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub variant: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Cape {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub alias: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub skins: Vec<Skin>,
    #[serde(default)]
    pub capes: Vec<Cape>,
}

impl Profile {
    pub fn active_skin(&self) -> Option<&Skin> {
        self.skins.iter().find(|s| s.state == "ACTIVE")
    }
    pub fn active_cape(&self) -> Option<&Cape> {
        self.capes.iter().find(|c| c.state == "ACTIVE")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Classic,
    Slim,
}

impl Variant {
    pub fn parse(s: &str) -> Option<Variant> {
        match s.to_ascii_lowercase().as_str() {
            "classic" | "wide" | "steve" => Some(Variant::Classic),
            "slim" | "alex" => Some(Variant::Slim),
            _ => None,
        }
    }
    fn api(self) -> &'static str {
        match self {
            Variant::Classic => "classic",
            Variant::Slim => "slim",
        }
    }
}

/// Check a skin file before sending it: a PNG that is 64x64, or 64x32 (the old layout).
pub fn check_png(bytes: &[u8]) -> Result<(u32, u32), CoreError> {
    const SIG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    if bytes.len() < 24 || &bytes[..8] != SIG || &bytes[12..16] != b"IHDR" {
        return Err(CoreError::Invalid("that file is not a PNG image".into()));
    }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if (w, h) != (64, 64) && (w, h) != (64, 32) {
        return Err(CoreError::Invalid(format!(
            "a skin is 64x64 (or old-style 64x32) pixels, this one is {w}x{h}"
        )));
    }
    Ok((w, h))
}

/// A multipart/form-data body with a `variant` field and a PNG `file` field.
pub fn multipart_body(boundary: &str, variant: Variant, png: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"variant\"\r\n\r\n{}\r\n",
            variant.api()
        )
        .as_bytes(),
    );
    b.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"skin.png\"\r\nContent-Type: image/png\r\n\r\n"
        )
        .as_bytes(),
    );
    b.extend_from_slice(png);
    b.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    b
}

/// Turn a response into its body text, or a plain error for a failed status.
macro_rules! reply {
    ($r:expr) => {{
        let r = $r;
        let status = r.status().as_u16();
        match r.text().await {
            Ok(text) => SkinApi::finish(status, text),
            Err(e) => Err(CoreError::Invalid(e.to_string())),
        }
    }};
}

pub struct SkinApi {
    dl: Downloader,
    pub base: String,
}

impl SkinApi {
    pub fn new(dl: Downloader) -> SkinApi {
        SkinApi {
            dl,
            base: API.to_string(),
        }
    }

    fn finish(status: u16, text: String) -> Result<String, CoreError> {
        if (200..300).contains(&status) {
            return Ok(text);
        }
        Err(CoreError::Invalid(match status {
            401 | 403 => "Minecraft refused the sign-in token. Sign in again.".to_string(),
            429 => "Minecraft is limiting skin changes. Wait a minute and try again.".to_string(),
            c => format!("Minecraft answered http {c}"),
        }))
    }

    pub async fn profile(&self, token: &str) -> Result<Profile, CoreError> {
        let r = self
            .dl
            .client()
            .get(&self.base)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        let text = reply!(r)?;
        serde_json::from_str(&text).map_err(|e| CoreError::Config(format!("profile reply: {e}")))
    }

    pub async fn set_skin_png(
        &self,
        token: &str,
        variant: Variant,
        png: &[u8],
    ) -> Result<(), CoreError> {
        check_png(png)?;
        let boundary = "----koko-skin-boundary";
        let r = self
            .dl
            .client()
            .post(format!("{}/skins", self.base))
            .bearer_auth(token)
            .header(
                "content-type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(multipart_body(boundary, variant, png))
            .send()
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        reply!(r).map(|_| ())
    }

    pub async fn set_cape(&self, token: &str, cape_id: &str) -> Result<(), CoreError> {
        let r = self
            .dl
            .client()
            .put(format!("{}/capes/active", self.base))
            .bearer_auth(token)
            .header("content-type", "application/json")
            .body(serde_json::json!({ "capeId": cape_id }).to_string())
            .send()
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        reply!(r).map(|_| ())
    }

    pub async fn hide_cape(&self, token: &str) -> Result<(), CoreError> {
        let r = self
            .dl
            .client()
            .delete(format!("{}/capes/active", self.base))
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
        reply!(r).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut v = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
        v.extend_from_slice(b"IHDR");
        v.extend_from_slice(&w.to_be_bytes());
        v.extend_from_slice(&h.to_be_bytes());
        v
    }

    #[test]
    fn only_skin_sized_pngs_pass() {
        assert_eq!(check_png(&png(64, 64)).unwrap(), (64, 64));
        assert!(check_png(&png(64, 32)).is_ok());
        let e = check_png(&png(128, 128)).unwrap_err().to_string();
        assert!(e.contains("128x128"), "{e}");
        assert!(check_png(b"GIF89a-not-a-png-at-all-here").is_err());
        assert!(check_png(&[]).is_err());
    }

    #[test]
    fn multipart_has_both_fields_and_closes() {
        let body = multipart_body("B", Variant::Slim, b"PNGDATA");
        let t = String::from_utf8_lossy(&body);
        assert!(t.contains("name=\"variant\"\r\n\r\nslim\r\n"));
        assert!(t.contains("name=\"file\"; filename=\"skin.png\""));
        assert!(t.contains("image/png\r\n\r\nPNGDATA\r\n--B--\r\n"));
    }

    #[test]
    fn variants_parse_by_either_name() {
        assert_eq!(Variant::parse("Alex"), Some(Variant::Slim));
        assert_eq!(Variant::parse("classic"), Some(Variant::Classic));
        assert_eq!(Variant::parse("x"), None);
    }

    #[test]
    fn profile_picks_the_active_skin_and_cape() {
        let p: Profile = serde_json::from_str(r#"{"id":"1","name":"N","skins":[{"id":"a","state":"INACTIVE"},{"id":"b","state":"ACTIVE","variant":"SLIM","url":"u"}],"capes":[{"id":"c","state":"ACTIVE","alias":"Migrator"}]}"#).unwrap();
        assert_eq!(p.active_skin().unwrap().id, "b");
        assert_eq!(p.active_cape().unwrap().alias, "Migrator");
    }
}
