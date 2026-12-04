//! Parse `kokomc://` links handed to the launcher by the desktop.

use crate::CoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Install a Modrinth project into an instance.
    InstallModrinth { instance: String, project: String },
}

/// Parse `kokomc://modrinth/<instance>/<project>`. Anything else is rejected.
pub fn parse(url: &str) -> Result<Action, CoreError> {
    let rest = url
        .strip_prefix("kokomc://")
        .ok_or_else(|| CoreError::Invalid(format!("not a kokomc link: {url}")))?;
    let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
    match parts.as_slice() {
        ["modrinth", instance, project] => Ok(Action::InstallModrinth {
            instance: (*instance).to_string(),
            project: (*project).to_string(),
        }),
        _ => Err(CoreError::Invalid(format!(
            "unsupported kokomc link: {url} (want kokomc://modrinth/<instance>/<project>)"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_modrinth_install_link() {
        assert_eq!(
            parse("kokomc://modrinth/mypack/sodium").unwrap(),
            Action::InstallModrinth {
                instance: "mypack".into(),
                project: "sodium".into(),
            }
        );
    }

    #[test]
    fn rejects_other_schemes_and_shapes() {
        assert!(parse("https://example.com").is_err());
        assert!(parse("kokomc://curseforge/x/y").is_err());
        assert!(parse("kokomc://modrinth/only-one").is_err());
    }
}
