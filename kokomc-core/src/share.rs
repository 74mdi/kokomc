//! Opt-in log sharing. Nothing here runs unless the user asks for it, the text is redacted
//! first, and the CLI shows exactly what would be sent before it sends anything.

use crate::download::Downloader;
use crate::CoreError;

pub const ENDPOINT: &str = "https://api.mclo.gs/1/log";
/// mclo.gs accepts at most 10 MiB or 25k lines; stay well under both.
pub const MAX_BYTES: usize = 5 * 1024 * 1024;

fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '=' | '+' | '/')
}

/// Remove what should not leave the machine: home folder and user name in paths, access
/// tokens, JWTs, e-mail addresses and public IPv4 addresses. Returns the text and how many
/// things were replaced.
pub fn redact(text: &str, home: Option<&str>, user: Option<&str>) -> (String, usize) {
    let mut n = 0;
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let mut l = line.to_string();
        if let Some(h) = home.filter(|h| h.len() > 1) {
            let c = l.matches(h).count();
            if c > 0 {
                l = l.replace(h, "~");
                n += c;
            }
        }
        if let Some(u) = user.filter(|u| u.len() > 2) {
            for pat in [format!("/{u}/"), format!("\\{u}\\"), format!("Users/{u}")] {
                let c = l.matches(&pat).count();
                if c > 0 {
                    let rep = pat.replace(u, "user");
                    l = l.replace(&pat, &rep);
                    n += c;
                }
            }
        }
        // Word by word for tokens, mails and addresses.
        let mut words: Vec<String> = Vec::new();
        let mut prev_secret_flag = false;
        for w in l.split(' ') {
            let mut w = w.to_string();
            if prev_secret_flag && !w.is_empty() {
                w = "<redacted>".into();
                n += 1;
            } else if w.starts_with("eyJ") && w.len() > 40 && w.chars().all(is_token_char) {
                w = "<redacted-token>".into();
                n += 1;
            } else if w.contains('@') && w.contains('.') && w.len() > 5 && !w.starts_with('@') {
                let at = w.find('@').unwrap_or(0);
                let local_ok = w[..at]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c));
                if local_ok && at > 0 {
                    w = "<email>".into();
                    n += 1;
                }
            } else if let Some(ip) = ipv4_public(&w) {
                w = w.replace(&ip, "<ip>");
                n += 1;
            }
            prev_secret_flag = matches!(
                w.as_str(),
                "--accessToken" | "--xuid" | "--clientId" | "--uuid" | "--session"
            );
            words.push(w);
        }
        out.push_str(&words.join(" "));
        out.push('\n');
    }
    (out, n)
}

fn ipv4_public(w: &str) -> Option<String> {
    let t: String = w
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let parts: Vec<&str> = t.split('.').collect();
    if parts.len() != 4 || parts.iter().any(|p| p.is_empty() || p.len() > 3) {
        return None;
    }
    let o: Vec<u16> = parts.iter().filter_map(|p| p.parse().ok()).collect();
    if o.len() != 4 || o.iter().any(|x| *x > 255) {
        return None;
    }
    let private = o[0] == 10
        || o[0] == 127
        || o[0] == 0
        || (o[0] == 192 && o[1] == 168)
        || (o[0] == 172 && (16..32).contains(&o[1]));
    // Version strings such as 1.20.1.5 also look like this, but four-part numbers are rare in
    // logs; being cautious here only costs a replaced number.
    (!private).then_some(t)
}

fn form_encode(s: &str) -> String {
    let mut o = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                o.push(b as char)
            }
            _ => o.push_str(&format!("%{b:02X}")),
        }
    }
    o
}

/// Upload to mclo.gs. Returns the public URL. Only call after the user has confirmed.
pub async fn upload(d: &Downloader, endpoint: &str, text: &str) -> Result<String, CoreError> {
    if text.len() > MAX_BYTES {
        return Err(CoreError::Invalid(
            "log too large to share; use --tail".into(),
        ));
    }
    let r = d
        .client()
        .post(endpoint)
        .header("content-type", "application/x-www-form-urlencoded")
        .body(format!("content={}", form_encode(text)))
        .send()
        .await
        .map_err(|e| CoreError::Invalid(format!("upload failed: {e}")))?;
    let body = r
        .text()
        .await
        .map_err(|e| CoreError::Invalid(format!("upload failed: {e}")))?;
    let v: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| CoreError::Invalid(format!("bad reply: {e}")))?;
    if v["success"] == true {
        v["url"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| CoreError::Invalid("reply had no url".into()))
    } else {
        Err(CoreError::Invalid(format!(
            "the log host refused it: {}",
            v["error"].as_str().unwrap_or("unknown error")
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_tokens_mails_and_ips_are_removed() {
        let jwt = format!("eyJ{}", "a".repeat(60));
        let text = format!(
            "[12:00] java at /home/alice/.local/share/koko/x\n--username Bob --accessToken {jwt} --uuid abc123\nmail alice@example.com from 203.0.113.9 and 192.168.1.5 and 127.0.0.1\nC:\\Users\\alice\\AppData ok"
        );
        let (out, n) = redact(&text, Some("/home/alice"), Some("alice"));
        assert!(!out.contains("alice"), "{out}");
        assert!(!out.contains(&jwt));
        assert!(!out.contains("203.0.113.9"));
        assert!(out.contains("192.168.1.5"), "private addresses stay");
        assert!(out.contains("127.0.0.1"));
        assert!(out.contains("~/.local/share/koko/x"));
        assert!(out.contains("--username Bob"));
        assert!(n >= 6, "{n}");
    }

    #[test]
    fn form_encoding_escapes_everything_unsafe() {
        assert_eq!(form_encode("a b&c=d\né"), "a%20b%26c%3Dd%0A%C3%A9");
    }

    #[test]
    fn plain_logs_pass_through() {
        let (out, n) = redact(
            "[Render thread/INFO]: Setting user: Alex\n",
            Some("/home/x"),
            None,
        );
        assert_eq!(out, "[Render thread/INFO]: Setting user: Alex\n");
        assert_eq!(n, 0);
    }
}
