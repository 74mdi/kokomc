//! Extracting native libraries from legacy `natives-*` jars.

use super::LaunchError;
use std::fs;
use std::io;
use std::path::Path;

/// Extract `jar` into `dest`, skipping directories and any entry that starts with an excluded prefix.
/// Entries that would land outside `dest` are skipped.
pub fn extract(jar: &Path, dest: &Path, exclude: &[String]) -> Result<usize, LaunchError> {
    fs::create_dir_all(dest)?;
    let file = fs::File::open(jar)?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| LaunchError::Zip(e.to_string()))?;
    let mut n = 0;
    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| LaunchError::Zip(e.to_string()))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map(|c| c.into_owned()).unwrap_or_default();
        if exclude.iter().any(|x| name.starts_with(x.as_str())) {
            continue;
        }
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let out = dest.join(rel);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut f = fs::File::create(&out)?;
        io::copy(&mut entry, &mut f)?;
        n += 1;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let f = fs::File::create(path).unwrap();
        let mut z = zip::ZipWriter::new(f);
        let opts = zip::write::SimpleFileOptions::default();
        for (name, data) in entries {
            z.start_file(*name, opts).unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn extracts_and_honours_excludes() {
        let d = tempfile::tempdir().unwrap();
        let jar = d.path().join("n.jar");
        make_zip(
            &jar,
            &[
                ("liblwjgl.so", b"elf"),
                ("META-INF/MANIFEST.MF", b"m"),
                ("sub/libx.so", b"x"),
            ],
        );
        let out = d.path().join("natives");
        let n = extract(&jar, &out, &["META-INF/".to_string()]).unwrap();
        assert_eq!(n, 2);
        assert_eq!(fs::read(out.join("liblwjgl.so")).unwrap(), b"elf");
        assert!(out.join("sub/libx.so").exists());
        assert!(!out.join("META-INF").exists());
    }

    #[test]
    fn path_traversal_entries_are_skipped() {
        let d = tempfile::tempdir().unwrap();
        let jar = d.path().join("evil.jar");
        make_zip(&jar, &[("../escape.so", b"bad"), ("ok.so", b"ok")]);
        let out = d.path().join("natives");
        let n = extract(&jar, &out, &[]).unwrap();
        assert_eq!(n, 1);
        assert!(!d.path().join("escape.so").exists());
    }
}
