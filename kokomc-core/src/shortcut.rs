//! Desktop shortcuts that start one instance.

use crate::instance::Instance;

/// Quote one argument for a desktop-entry Exec line.
fn exec_quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out.replace('%', "%%")
}

/// Text of a freedesktop `.desktop` file that runs `kokomc launch <instance>`.
pub fn desktop_entry(inst: &Instance, koko_path: &str, icon: Option<&str>) -> String {
    // Newlines would start a new key, so a name can never carry one.
    let name: String = inst
        .config
        .name
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    let mut s = String::from("[Desktop Entry]\nType=Application\n");
    s.push_str(&format!("Name={name} (kokomc)\n"));
    s.push_str(&format!(
        "Exec={} launch {}\n",
        exec_quote(koko_path),
        exec_quote(&inst.id)
    ));
    s.push_str("Terminal=false\nCategories=Game;\n");
    if let Some(i) = icon {
        s.push_str(&format!("Icon={i}\n"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceConfig, Loader};
    use std::path::PathBuf;

    fn inst(name: &str, id: &str) -> Instance {
        Instance {
            id: id.into(),
            dir: PathBuf::from("/x"),
            config: InstanceConfig::new(name, "1.21.4", Loader::default()),
        }
    }

    #[test]
    fn entry_launches_by_id_and_keeps_one_line_per_key() {
        let e = desktop_entry(
            &inst("My\nExec=evil", "my-exec-evil"),
            "/usr/bin/koko",
            None,
        );
        assert!(e.contains("Exec=\"/usr/bin/koko\" launch \"my-exec-evil\"\n"));
        assert_eq!(e.matches("\nExec=").count(), 1, "{e}");
    }

    #[test]
    fn dangerous_characters_are_escaped() {
        let e = desktop_entry(&inst("a", "a$(x)\"b"), "/k", Some("/i.png"));
        assert!(e.contains("\"a\\$(x)\\\"b\""));
        assert!(e.contains("Icon=/i.png"));
    }
}
