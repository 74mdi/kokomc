//! Edit an instance's `servers.dat` (the multiplayer list). Unknown fields are kept.

use crate::{
    instance::Instance,
    nbt::{self, Tag},
    CoreError,
};
use std::fs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub ip: String,
}

fn path(inst: &Instance) -> std::path::PathBuf {
    inst.game_dir().join("servers.dat")
}

fn load(inst: &Instance) -> Result<Tag, CoreError> {
    match fs::read(path(inst)) {
        Ok(b) => Ok(nbt::parse(&b)?.1),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Tag::Compound(vec![(
            "servers".into(),
            Tag::List(10, vec![]),
        )])),
        Err(e) => Err(e.into()),
    }
}

fn items(root: &mut Tag) -> &mut Vec<Tag> {
    if root
        .get("servers")
        .is_none_or(|t| !matches!(t, Tag::List(..)))
    {
        root.set("servers", Tag::List(10, vec![]));
    }
    let Tag::Compound(v) = root else {
        unreachable!()
    };
    match v.iter_mut().find(|(k, _)| k == "servers") {
        Some((_, Tag::List(_, l))) => l,
        _ => unreachable!(),
    }
}

fn save(inst: &Instance, root: &Tag) -> Result<(), CoreError> {
    let p = path(inst);
    if p.is_file() {
        // Keep one copy of the file the game wrote, before the first change.
        let bak = p.with_extension("dat_old");
        if !bak.exists() {
            fs::copy(&p, bak)?;
        }
    }
    fs::create_dir_all(inst.game_dir())?;
    let tmp = p.with_extension("dat.tmp");
    fs::write(&tmp, nbt::write("", root))?;
    fs::rename(tmp, p)?;
    Ok(())
}

pub fn list(inst: &Instance) -> Result<Vec<Entry>, CoreError> {
    let mut root = load(inst)?;
    Ok(items(&mut root)
        .iter()
        .map(|t| Entry {
            name: t
                .get("name")
                .and_then(Tag::as_str)
                .unwrap_or("")
                .to_string(),
            ip: t.get("ip").and_then(Tag::as_str).unwrap_or("").to_string(),
        })
        .collect())
}

pub fn add(inst: &Instance, name: &str, ip: &str) -> Result<(), CoreError> {
    if name.is_empty() || ip.is_empty() {
        return Err(CoreError::Invalid(
            "a server needs a name and an address".into(),
        ));
    }
    let mut root = load(inst)?;
    let l = items(&mut root);
    if l.iter()
        .any(|t| t.get("ip").and_then(Tag::as_str) == Some(ip))
    {
        return Err(CoreError::Invalid(format!("{ip} is already in the list")));
    }
    l.push(Tag::Compound(vec![
        ("name".into(), Tag::String(name.into())),
        ("ip".into(), Tag::String(ip.into())),
    ]));
    save(inst, &root)
}

/// Remove by 1-based position or exact name.
pub fn remove(inst: &Instance, which: &str) -> Result<Entry, CoreError> {
    let mut root = load(inst)?;
    let l = items(&mut root);
    let idx = match which.parse::<usize>() {
        Ok(n) if n >= 1 && n <= l.len() => n - 1,
        _ => l
            .iter()
            .position(|t| t.get("name").and_then(Tag::as_str) == Some(which))
            .ok_or_else(|| CoreError::NotFound(format!("server {which}")))?,
    };
    let t = l.remove(idx);
    let e = Entry {
        name: t.get("name").and_then(Tag::as_str).unwrap_or("").into(),
        ip: t.get("ip").and_then(Tag::as_str).unwrap_or("").into(),
    };
    save(inst, &root)?;
    Ok(e)
}

/// Move a server to a 1-based position.
pub fn move_to(inst: &Instance, from: usize, to: usize) -> Result<(), CoreError> {
    let mut root = load(inst)?;
    let l = items(&mut root);
    if from < 1 || from > l.len() || to < 1 || to > l.len() {
        return Err(CoreError::Invalid(format!(
            "positions run 1 to {}",
            l.len()
        )));
    }
    let t = l.remove(from - 1);
    l.insert(to - 1, t);
    save(inst, &root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceConfig, Loader, LoaderKind};

    #[test]
    fn add_move_remove_and_keep_unknown_fields() {
        let t = tempfile::tempdir().unwrap();
        let i = Instance::create(
            t.path(),
            InstanceConfig::new(
                "s",
                "1.21.4",
                Loader {
                    kind: LoaderKind::Vanilla,
                    version: String::new(),
                },
            ),
        )
        .unwrap();
        // A file the game wrote, with a field we do not manage.
        let game = Tag::Compound(vec![(
            "servers".into(),
            Tag::List(
                10,
                vec![Tag::Compound(vec![
                    ("name".into(), Tag::String("Home".into())),
                    ("ip".into(), Tag::String("a.example".into())),
                    ("acceptTextures".into(), Tag::Byte(1)),
                ])],
            ),
        )]);
        fs::create_dir_all(i.game_dir()).unwrap();
        fs::write(path(&i), nbt::write("", &game)).unwrap();
        add(&i, "Two", "b.example:25566").unwrap();
        assert!(add(&i, "Dup", "b.example:25566").is_err());
        move_to(&i, 2, 1).unwrap();
        let l = list(&i).unwrap();
        assert_eq!(l[0].name, "Two");
        let kept = nbt::parse(&fs::read(path(&i)).unwrap()).unwrap().1;
        assert!(format!("{kept:?}").contains("acceptTextures"));
        assert!(path(&i).with_extension("dat_old").is_file());
        assert_eq!(remove(&i, "Home").unwrap().ip, "a.example");
        assert_eq!(list(&i).unwrap().len(), 1);
        assert!(remove(&i, "9").is_err());
    }
}
