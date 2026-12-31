use super::*;
use std::sync::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// A tiny HTTP/1.1 server: serves `files`, honours Range, 404 otherwise, counts hits.
async fn serve(files: Vec<(&'static str, Vec<u8>)>) -> (String, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    let log = Arc::new(Mutex::new(Vec::new()));
    let log2 = log.clone();
    tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = l.accept().await else {
                return;
            };
            let files = files.clone();
            let log = log2.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 8192];
                let n = s.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
                let range = req
                    .lines()
                    .find_map(|l| {
                        l.strip_prefix("range: ")
                            .or_else(|| l.strip_prefix("Range: "))
                    })
                    .and_then(|r| r.strip_prefix("bytes="))
                    .and_then(|r| r.strip_suffix('-'))
                    .and_then(|r| r.parse::<usize>().ok());
                log.lock().unwrap().push(format!(
                    "{path} {}",
                    range.map_or("full".into(), |r| format!("from {r}"))
                ));
                let body = files
                    .iter()
                    .find(|(p, _)| *p == path)
                    .map(|(_, b)| b.clone());
                let head = match (&body, range) {
                    (None, _) => "HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n".to_string(),
                    (Some(b), Some(r)) => format!(
                        "HTTP/1.1 206 Partial Content\r\ncontent-length: {}\r\ncontent-range: bytes {r}-{}/{}\r\nconnection: close\r\n\r\n",
                        b.len() - r,
                        b.len() - 1,
                        b.len()
                    ),
                    (Some(b), None) => format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", b.len()),
                };
                let _ = s.write_all(head.as_bytes()).await;
                if let Some(b) = body {
                    let _ = s.write_all(&b[range.unwrap_or(0)..]).await;
                }
            });
        }
    });
    (format!("http://{addr}"), log)
}

fn sha1_hex(b: &[u8]) -> String {
    hex::encode(Sha1::digest(b))
}

#[tokio::test]
async fn downloads_verifies_and_reports_progress() {
    let a = vec![7u8; 100_000];
    let b = b"hello".to_vec();
    let (base, _) = serve(vec![("/a", a.clone()), ("/b", b.clone())]).await;
    let dir = tempfile::tempdir().unwrap();
    let d = Downloader::new(4, "koko-test", crate::settings::NetRules::all()).unwrap();
    let last = Arc::new(Mutex::new(Progress::default()));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let l2 = last.clone();
    let s2 = seen.clone();
    let cb: OnProgress = Arc::new(move |p| {
        s2.lock().unwrap().push(p.clone());
        *l2.lock().unwrap() = p;
    });
    let jobs = vec![
        Job::new(
            format!("{base}/a"),
            dir.path().join("x/a.bin"),
            crate::settings::NetPurpose::GameFiles,
        )
        .sha1(sha1_hex(&a))
        .size(a.len() as u64),
        Job::new(
            format!("{base}/b"),
            dir.path().join("b.txt"),
            crate::settings::NetPurpose::GameFiles,
        )
        .sha1(sha1_hex(&b))
        .size(5),
    ];
    d.run(jobs, Some(cb)).await.unwrap();
    assert_eq!(std::fs::read(dir.path().join("x/a.bin")).unwrap(), a);
    let p = last.lock().unwrap().clone();
    assert_eq!((p.files_done, p.files_total, p.bytes_done), (2, 2, 100_005));
    // Every progress line says which file it is on, named by its folder and file.
    let all = seen.lock().unwrap();
    assert!(
        all.iter().any(|p| p.current == "x/a.bin"),
        "no line named x/a.bin: {:?}",
        all.iter().map(|p| &p.current).collect::<Vec<_>>()
    );
    // Each line names the file that just landed, so the last one names whichever finished last:
    // the two downloads run together and their order is the network's, not the list's. What has
    // to hold is that every name is a real file from this batch.
    assert!(
        p.current.ends_with("b.txt") || p.current == "x/a.bin",
        "last line named {:?}",
        p.current
    );
    let finished: Vec<&String> = all
        .iter()
        .filter(|p| p.files_done > 0)
        .map(|p| &p.current)
        .collect();
    assert!(
        finished.iter().any(|c| c.ends_with("b.txt")),
        "{finished:?}"
    );
    assert!(finished.iter().any(|c| *c == "x/a.bin"), "{finished:?}");
    // The line that opens the run reports the total before any file is in flight; every line
    // after that names the file it is on.
    assert_eq!(all[0].current, "");
    for p in all.iter().filter(|p| p.files_done > 0) {
        assert!(!p.current.is_empty(), "a line mid-run named no file");
    }
    assert!(!dir.path().join("b.txt.part").exists());
}

#[tokio::test]
async fn skips_files_that_already_verify() {
    let b = b"hello".to_vec();
    let (base, log) = serve(vec![("/b", b.clone())]).await;
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("b.txt"), &b).unwrap();
    let d = Downloader::new(2, "koko-test", crate::settings::NetRules::all()).unwrap();
    d.run(
        vec![Job::new(
            format!("{base}/b"),
            dir.path().join("b.txt"),
            crate::settings::NetPurpose::GameFiles,
        )
        .sha1(sha1_hex(&b))],
        None,
    )
    .await
    .unwrap();
    assert!(log.lock().unwrap().is_empty());
}

#[tokio::test]
async fn replaces_a_corrupt_existing_file() {
    let b = b"hello".to_vec();
    let (base, _) = serve(vec![("/b", b.clone())]).await;
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("b.txt"), b"nope!").unwrap();
    let d = Downloader::new(2, "koko-test", crate::settings::NetRules::all()).unwrap();
    d.run(
        vec![Job::new(
            format!("{base}/b"),
            dir.path().join("b.txt"),
            crate::settings::NetPurpose::GameFiles,
        )
        .sha1(sha1_hex(&b))],
        None,
    )
    .await
    .unwrap();
    assert_eq!(std::fs::read(dir.path().join("b.txt")).unwrap(), b);
}

#[tokio::test]
async fn resumes_from_a_part_file() {
    let data: Vec<u8> = (0..50_000u32).map(|i| (i % 251) as u8).collect();
    let (base, log) = serve(vec![("/d", data.clone())]).await;
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("d.bin.part"), &data[..20_000]).unwrap();
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all()).unwrap();
    d.run(
        vec![Job::new(
            format!("{base}/d"),
            dir.path().join("d.bin"),
            crate::settings::NetPurpose::GameFiles,
        )
        .sha1(sha1_hex(&data))],
        None,
    )
    .await
    .unwrap();
    assert_eq!(std::fs::read(dir.path().join("d.bin")).unwrap(), data);
    assert_eq!(log.lock().unwrap().as_slice(), ["/d from 20000"]);
}

#[tokio::test]
async fn falls_back_to_a_mirror_on_404() {
    let b = b"hello".to_vec();
    let (base, log) = serve(vec![("/mirror", b.clone())]).await;
    let dir = tempfile::tempdir().unwrap();
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all()).unwrap();
    let job = Job::new(
        format!("{base}/primary"),
        dir.path().join("b.txt"),
        crate::settings::NetPurpose::GameFiles,
    )
    .mirror(format!("{base}/mirror"))
    .sha1(sha1_hex(&b));
    d.run(vec![job], None).await.unwrap();
    assert_eq!(std::fs::read(dir.path().join("b.txt")).unwrap(), b);
    // A 404 is not retried on the same mirror.
    assert_eq!(
        log.lock()
            .unwrap()
            .iter()
            .filter(|l| l.starts_with("/primary"))
            .count(),
        1
    );
}

#[tokio::test]
async fn bad_checksum_fails_and_leaves_no_file() {
    let (base, _) = serve(vec![("/b", b"hello".to_vec())]).await;
    let dir = tempfile::tempdir().unwrap();
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all())
        .unwrap()
        .with_attempts(2);
    let job = Job::new(
        format!("{base}/b"),
        dir.path().join("b.txt"),
        crate::settings::NetPurpose::GameFiles,
    )
    .sha1("0".repeat(40));
    let err = d.run(vec![job], None).await.unwrap_err();
    assert!(matches!(err, DownloadError::Failed { .. }));
    assert!(!dir.path().join("b.txt").exists());
    assert!(!dir.path().join("b.txt.part").exists());
}

/// A wrong md5 has to say which file and both hashes, not just "mismatch": this is the sentence a
/// person sees when a mirror hands them a broken jar, and it was written but never seen until here.
#[tokio::test]
async fn a_wrong_md5_names_both_hashes() {
    let (base, log) = serve(vec![("/b", b"hello".to_vec())]).await;
    let dir = tempfile::tempdir().unwrap();
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all())
        .unwrap()
        .with_attempts(2);
    // md5 of "world", not of "hello": the file arrives, the hash does not match.
    let wrong = "7d793037a0760186574b0282f2f435e7";
    let job = Job::new(
        format!("{base}/b"),
        dir.path().join("b.txt"),
        crate::settings::NetPurpose::GameFiles,
    )
    .md5(wrong);
    let err = d.run(vec![job], None).await.unwrap_err();
    let msg = err.to_string();
    println!("the sentence a person sees: {msg}");
    assert!(msg.contains(wrong), "{msg}");
    // md5("hello"), computed by the code under test.
    assert!(msg.contains("5d41402abc4b2a76b9719d911017c592"), "{msg}");
    assert!(msg.contains("got"), "{msg}");
    // The file is tried twice (the retry) and then refused; nothing is left behind.
    assert_eq!(log.lock().unwrap().len(), 2, "{:?}", log.lock().unwrap());
    assert!(!dir.path().join("b.txt").exists());
}

/// A download that fails must name the file and the source once each. It used to read
/// "<dest>: <url>: <url>: http 404", and the row that shows it needed five lines for a sentence
/// with three facts in it. The source is the host now, not the link.
#[tokio::test]
async fn a_failed_download_names_the_file_and_the_source_once() {
    let (base, _) = serve(vec![("/here", b"hello".to_vec())]).await;
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("b.txt");
    let url = format!("{base}/gone");
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all())
        .unwrap()
        .with_attempts(1);
    let err = d
        .run(
            vec![Job::new(
                url.clone(),
                dest.clone(),
                crate::settings::NetPurpose::GameFiles,
            )],
            None,
        )
        .await
        .unwrap_err();
    let msg = err.to_string();
    println!("the sentence a person sees: {msg}");
    assert_eq!(
        msg.matches("127.0.0.1").count(),
        1,
        "the host is named once: {msg}"
    );
    assert!(
        !msg.contains("/gone"),
        "the path is not in the sentence: {msg}"
    );
    assert_eq!(
        msg.matches("b.txt").count(),
        1,
        "the file is named once: {msg}"
    );
}

/// A failure sentence goes on screen and into screenshots, so it must not print the download link:
/// a mirror can carry a signed token in its query, and a destination path can name the account.
/// The row shows the file name and the host; the token never appears.
#[tokio::test]
async fn a_failed_download_does_not_print_the_token() {
    let (base, _) = serve(vec![("/here", b"hello".to_vec())]).await;
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("b.txt");
    let url = format!("{base}/gone?token=deadbeef");
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all())
        .unwrap()
        .with_attempts(1);
    let err = d
        .run(
            vec![Job::new(
                url,
                dest.clone(),
                crate::settings::NetPurpose::GameFiles,
            )],
            None,
        )
        .await
        .unwrap_err();
    let msg = err.to_string();
    println!("the sentence a person sees: {msg}");
    assert!(
        !msg.contains("deadbeef"),
        "the token is not in the sentence: {msg}"
    );
    assert!(
        !msg.contains("token="),
        "the query is not in the sentence: {msg}"
    );
    assert!(
        !msg.contains(dir.path().to_str().unwrap()),
        "the folder is not in the sentence: {msg}"
    );
    assert!(msg.contains("b.txt"), "the file is named: {msg}");
    assert!(msg.contains("127.0.0.1"), "the host is named: {msg}");
}

/// A job that carries only a reported size still counts progress against it. A mod download knows
/// how big the file is from the catalogue, and that number is what the row shows; it is not the
/// number the file is verified against, so a wrong one cannot fail a good download.
#[tokio::test]
async fn a_reported_size_gives_progress_a_total() {
    let data: Vec<u8> = vec![9u8; 40_000];
    let (base, _) = serve(vec![("/m", data.clone())]).await;
    let dir = tempfile::tempdir().unwrap();
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all()).unwrap();

    let mut job = Job::new(
        format!("{base}/m"),
        dir.path().join("m.jar"),
        crate::settings::NetPurpose::GameFiles,
    )
    .sha1(sha1_hex(&data));
    job.progress_size = Some(40_000);
    let last = Arc::new(Mutex::new(Progress::default()));
    let l2 = last.clone();
    let cb: OnProgress = Arc::new(move |p| {
        *l2.lock().unwrap() = p;
    });
    d.run(vec![job], Some(cb)).await.unwrap();
    let seen = last.lock().unwrap().clone();
    assert!(seen.bytes_total_known, "the reported size is a real total");
    assert_eq!(seen.bytes_total, 40_000);

    // With neither a size to check nor one to report, there is no total to divide by, so the
    // count says nothing rather than showing a made-up one.
    let job = Job::new(
        format!("{base}/m"),
        dir.path().join("n.jar"),
        crate::settings::NetPurpose::GameFiles,
    )
    .sha1(sha1_hex(&data));
    let last = Arc::new(Mutex::new(Progress::default()));
    let l2 = last.clone();
    let cb: OnProgress = Arc::new(move |p| {
        *l2.lock().unwrap() = p;
    });
    d.run(vec![job], Some(cb)).await.unwrap();
    let seen = last.lock().unwrap().clone();
    assert!(
        !seen.bytes_total_known,
        "no size anywhere means no total, and no count"
    );
}

#[tokio::test]
async fn cancel_stops_the_run() {
    let (base, _) = serve(vec![("/b", b"hello".to_vec())]).await;
    let dir = tempfile::tempdir().unwrap();
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all()).unwrap();
    d.cancel_token().cancel();
    let err = d
        .run(
            vec![Job::new(
                format!("{base}/b"),
                dir.path().join("b.txt"),
                crate::settings::NetPurpose::GameFiles,
            )],
            None,
        )
        .await
        .unwrap_err();
    assert!(matches!(err, DownloadError::Cancelled));
}

#[tokio::test]
async fn verified_cache_survives_restart_and_notices_changed_files() {
    let b = b"hello".to_vec();
    let (base, log) = serve(vec![("/b", b.clone())]).await;
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("cache/verified.tsv");
    let dest = dir.path().join("b.txt");
    let job = || {
        Job::new(
            format!("{base}/b"),
            dest.clone(),
            crate::settings::NetPurpose::GameFiles,
        )
        .sha1(sha1_hex(&b))
    };

    let d = Downloader::new(2, "t", crate::settings::NetRules::all())
        .unwrap()
        .with_verified_cache(&cache);
    d.run(vec![job()], None).await.unwrap();
    assert!(cache.is_file());
    assert_eq!(log.lock().unwrap().len(), 1);

    // A fresh downloader reads the cache file and does not fetch again.
    let d = Downloader::new(2, "t", crate::settings::NetRules::all())
        .unwrap()
        .with_verified_cache(&cache);
    d.run(vec![job()], None).await.unwrap();
    assert_eq!(log.lock().unwrap().len(), 1);

    // Same size, different bytes, newer mtime: must be noticed and fetched again.
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(&dest, b"HELLO").unwrap();
    d.run(vec![job()], None).await.unwrap();
    assert_eq!(log.lock().unwrap().len(), 2);
    assert_eq!(std::fs::read(&dest).unwrap(), b);
}

#[tokio::test]
async fn shared_store_links_a_second_instance_without_downloading() {
    let b = vec![9u8; 5000];
    let (base, log) = serve(vec![("/lib", b.clone())]).await;
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store");
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all())
        .unwrap()
        .with_shared_store(&store);
    let job = |name: &str| {
        Job::new(
            format!("{base}/lib"),
            dir.path().join(name),
            crate::settings::NetPurpose::GameFiles,
        )
        .sha1(sha1_hex(&b))
    };
    d.run(vec![job("a/lib.jar")], None).await.unwrap();
    d.run(vec![job("b/lib.jar")], None).await.unwrap();
    assert_eq!(std::fs::read(dir.path().join("b/lib.jar")).unwrap(), b);
    assert_eq!(
        log.lock().unwrap().len(),
        1,
        "second copy must not hit the network"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let ino = |p: &str| std::fs::metadata(dir.path().join(p)).unwrap().ino();
        assert_eq!(
            ino("a/lib.jar"),
            ino("b/lib.jar"),
            "hard-linked, one copy on disk"
        );
    }
}

#[tokio::test]
async fn a_damaged_store_entry_is_not_used() {
    let b = vec![7u8; 3000];
    let (base, log) = serve(vec![("/lib", b.clone())]).await;
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store");
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all())
        .unwrap()
        .with_shared_store(&store);
    let h = sha1_hex(&b);
    let job = |name: &str| {
        Job::new(
            format!("{base}/lib"),
            dir.path().join(name),
            crate::settings::NetPurpose::GameFiles,
        )
        .sha1(h.clone())
    };
    d.run(vec![job("a.jar")], None).await.unwrap();
    // Break the store copy in place, as a stray write through a link would.
    let entry = store.join("sha1").join(&h[..2]).join(&h);
    std::fs::remove_file(dir.path().join("a.jar")).unwrap();
    std::fs::write(&entry, b"garbage").unwrap();
    d.run(vec![job("b.jar")], None).await.unwrap();
    assert_eq!(std::fs::read(dir.path().join("b.jar")).unwrap(), b);
    assert_eq!(log.lock().unwrap().len(), 2, "re-downloaded");
}

#[tokio::test]
async fn a_hostile_hash_cannot_escape_the_store() {
    let b = b"x".to_vec();
    let (base, _log) = serve(vec![("/f", b.clone())]).await;
    let dir = tempfile::tempdir().unwrap();
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all())
        .unwrap()
        .with_shared_store(&dir.path().join("store"));
    // Wrong hash with path tricks: the download fails on checksum, nothing is written outside.
    let job = Job::new(
        format!("{base}/f"),
        dir.path().join("o.bin"),
        crate::settings::NetPurpose::GameFiles,
    )
    .sha1("../../evil");
    assert!(d.run(vec![job], None).await.is_err());
    assert!(!dir.path().join("evil").exists());
}

#[tokio::test]
async fn a_failed_run_does_not_poison_the_next_one() {
    let (base, _) = serve(vec![("/ok", b"hello".to_vec())]).await;
    let dir = tempfile::tempdir().unwrap();
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all())
        .unwrap()
        .with_attempts(1);
    let bad = Job::new(
        format!("{base}/missing"),
        dir.path().join("a.txt"),
        crate::settings::NetPurpose::GameFiles,
    );
    assert!(d.run(vec![bad], None).await.is_err());
    d.run(
        vec![Job::new(
            format!("{base}/ok"),
            dir.path().join("b.txt"),
            crate::settings::NetPurpose::GameFiles,
        )],
        None,
    )
    .await
    .unwrap();
    assert_eq!(std::fs::read(dir.path().join("b.txt")).unwrap(), b"hello");
}

#[tokio::test]
async fn pause_holds_the_run_until_resumed() {
    let (base, _) = serve(vec![("/b", b"hello".to_vec())]).await;
    let dir = tempfile::tempdir().unwrap();
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all()).unwrap();
    let gate = d.pause_gate();
    gate.set(true);
    let dest = dir.path().join("b.txt");
    let job = Job::new(
        format!("{base}/b"),
        dest.clone(),
        crate::settings::NetPurpose::GameFiles,
    );
    let h = tokio::spawn(async move { d.run(vec![job], None).await });
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!dest.exists(), "nothing is written while paused");
    assert!(!h.is_finished());
    gate.set(false);
    h.await.unwrap().unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), b"hello");
}

#[tokio::test]
async fn cancel_works_while_paused() {
    let (base, _) = serve(vec![("/b", b"hello".to_vec())]).await;
    let dir = tempfile::tempdir().unwrap();
    let d = Downloader::new(1, "koko-test", crate::settings::NetRules::all()).unwrap();
    d.pause_gate().set(true);
    let tok = d.cancel_token();
    let job = Job::new(
        format!("{base}/b"),
        dir.path().join("b.txt"),
        crate::settings::NetPurpose::GameFiles,
    );
    let h = tokio::spawn(async move { d.run(vec![job], None).await });
    tokio::time::sleep(Duration::from_millis(100)).await;
    tok.cancel();
    assert!(matches!(
        h.await.unwrap().unwrap_err(),
        DownloadError::Cancelled
    ));
}

#[test]
fn duplicate_destinations_are_deduped() {
    // Version JSONs repeat libraries (1.13-1.16 lwjgl pairs); two jobs with
    // the same dest raced on the .part file and the second rename failed
    // with ENOENT (overnight QA OBS-1: transient "io: No such file or
    // directory" during prepare on 1.13 and 1.16.5).
    let j = |dest: &str| {
        super::Job::new(
            "https://example.invalid/x.jar",
            dest,
            crate::settings::NetPurpose::GameFiles,
        )
    };
    let out = super::dedup_jobs(vec![j("/a/x.jar"), j("/b/y.jar"), j("/a/x.jar")]);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].dest.to_str().unwrap(), "/a/x.jar");
    assert_eq!(out[1].dest.to_str().unwrap(), "/b/y.jar");
}

#[tokio::test]
async fn hash_wins_over_a_wrong_stated_size() {
    // A Modrinth pack index in the wild recorded fileSize off by one byte
    // while the served file hashed exactly right. The hash is the authority.
    let b = b"hello".to_vec();
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("f.jar");
    std::fs::write(&p, &b).unwrap();
    let hash = Hash::Sha1(sha1_hex(&b));
    assert!(verify_file(&p, Some(&hash), Some(b.len() as u64 + 1))
        .await
        .unwrap());
    // A real hash mismatch still fails, size regardless.
    std::fs::write(&p, b"hellp").unwrap();
    assert!(!verify_file(&p, Some(&hash), Some(b.len() as u64 + 1))
        .await
        .unwrap());
    // With no hash the size check still guards.
    assert!(!verify_file(&p, None, Some(b.len() as u64 + 1))
        .await
        .unwrap());
    assert!(verify_file(&p, None, Some(b.len() as u64)).await.unwrap());
}

#[test]
fn job_label_names_the_file_and_its_folder() {
    use std::path::Path;
    assert_eq!(
        job_label(Path::new("/a/b/indexes/5.json")),
        "indexes/5.json"
    );
    assert_eq!(job_label(Path::new("/a/b/5.json")), "b/5.json");
    assert_eq!(job_label(Path::new("5.json")), "5.json");
    // Nothing to name: the whole path is better than an empty label.
    assert_eq!(job_label(Path::new("/")), "/");
}

#[test]
fn a_hash_named_file_is_labelled_by_its_folder() {
    use std::path::Path;
    // A vanilla install is asset objects all the way through, and every one of them is a hash.
    assert_eq!(
        job_label(Path::new(
            "/d/assets/objects/5b/5b1675279bbc245fc6bbb705de8ea09fb3f32"
        )),
        "assets"
    );
    assert_eq!(
        job_label(Path::new("/d/mods/9f2c8a7b6d5e4f3a2b1c0d9e8f7a6b5c.jar")),
        "mods"
    );
    // A readable name in the same folders is still shown as a name.
    assert_eq!(
        job_label(Path::new(
            "/d/libraries/org/oshi/oshi-core/6.4.10/oshi-core-6.4.10.jar"
        )),
        "6.4.10/oshi-core-6.4.10.jar"
    );
    // Too long for the row: the folder says more than a clipped name would.
    assert_eq!(
        job_label(Path::new(
            "/d/libraries/netty/netty-transport-native-epoll-4.1.97.jar"
        )),
        "libraries"
    );
}

// The refusal lives where the socket is opened, so a caller that forgets to ask cannot download.
// Before this, every guard was at a button and the downloader itself would fetch with offline mode
// on: 0.1.147 and 0.1.148 both pulled 165 MB of Temurin that way.
#[tokio::test]
async fn offline_mode_refuses_a_job_and_names_the_setting() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("x/server.jar");
    let d = Downloader::new(2, "koko-test", crate::settings::NetRules::offline()).unwrap();
    let err = d
        .run(
            vec![Job::new(
                "http://127.0.0.1:9/never",
                &dest,
                crate::settings::NetPurpose::ServerFiles,
            )],
            None,
        )
        .await
        .unwrap_err();
    let text = err.to_string();
    assert!(text.contains("offline mode is on"), "{text}");
    assert!(text.contains("Turn offline mode off in settings"), "{text}");
    assert!(!dest.exists(), "nothing was written");
    // The same for a text fetch, which opens the same kind of socket.
    let err = d
        .get_text(
            "http://127.0.0.1:9/never",
            crate::settings::NetPurpose::ModApis,
        )
        .await
        .unwrap_err();
    assert!(err.to_string().contains("offline mode is on"), "{err}");
}

// One purpose switched off on its own refuses that purpose and nothing else.
#[tokio::test]
async fn a_single_switch_off_refuses_only_its_purpose() {
    let rules = crate::settings::NetRules {
        fetch_mod_apis: false,
        ..crate::settings::NetRules::all()
    };
    let d = Downloader::new(1, "koko-test", rules).unwrap();
    let err = d
        .get_text(
            "http://127.0.0.1:9/never",
            crate::settings::NetPurpose::ModApis,
        )
        .await
        .unwrap_err();
    let text = err.to_string();
    assert!(
        text.contains("fetch from the mod sites is turned off"),
        "{text}"
    );
    assert!(!text.contains("offline mode is on"), "{text}");
}
