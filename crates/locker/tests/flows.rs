use locker::{Error, Retry, Vault, launcher::Launcher, recovery_key};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, time::Duration};
use tempfile::tempdir;
const PASS: &str = "synthetic phrase one";
const OTHER: &str = "unrelated test credential";
#[test]
fn a1_cancel_deny_timeout_and_retry() {
    let mut a = Launcher::new(PASS).unwrap();
    assert!(a.launch(0, None).is_err());
    a.track(true);
    assert!(a.verify(OTHER).is_err());
    assert!(matches!(a.verify(PASS), Err(Error::Delay)));
    assert_eq!(a.history().unwrap().len(), 2);
    a.track(false);
    assert!(a.history().is_none());
    let d = tempdir().unwrap();
    let p = d.path().join("data");
    let key = recovery_key().unwrap();
    Vault::create(&p, PASS, &key).unwrap();
    let mut v = Vault::open(&p, PASS, false).unwrap();
    v.timeout(Duration::from_millis(1));
    std::thread::sleep(Duration::from_millis(5));
    v.touch();
    assert!(matches!(v.entries(), Err(Error::Locked)));
    assert!(v.change_password(OTHER).is_err());
    assert!(
        Retry::default()
            .attempt(|| Vault::open(&p, OTHER, false))
            .is_err()
    );
}
#[test]
#[cfg(target_os = "linux")]
fn a2_direct_launch_outlives_profile() {
    use std::process::Command;
    let dir = tempdir().unwrap();
    let profile = dir.path().join("profile");
    let app = Path::new("/usr/bin/true");
    let mut a = Launcher::new(PASS).unwrap();
    assert!(a.add(Path::new("relative")).is_err());
    a.add(app).unwrap();
    a.save(&profile, false).unwrap();
    drop(a);
    let mut b = Launcher::load(&profile).unwrap();
    assert!(b.launch(0, None).is_err());
    assert!(b.launch(0, Some(PASS)).unwrap().wait().unwrap().success());
    assert!(b.launch(0, Some(OTHER)).is_err());
    b.remove(0).unwrap();
    drop(b);
    fs::remove_file(profile).unwrap();
    assert!(Command::new(app).status().unwrap().success());
}
#[test]
fn a3_hashes_and_a8_private_storage() {
    let d = tempdir().unwrap();
    let p = |s: &str| d.path().join(s);
    let key = recovery_key().unwrap();
    Vault::create(&p("data"), PASS, &key).unwrap();
    let mut v = Vault::open(&p("data"), PASS, false).unwrap();
    let inputs = [
        ("empty", vec![]),
        ("binary", vec![255, 0, 1]),
        ("গোপন.txt", b"marker_private_content".to_vec()),
        ("big", vec![125; 300_000]),
    ];
    for (name, bytes) in &inputs {
        fs::write(p(name), bytes).unwrap();
        v.import(&p(name)).unwrap()
    }
    v.lock();
    let encrypted = fs::read(p("data")).unwrap();
    for s in [PASS, key.as_str(), "গোপন.txt", "marker_private_content"] {
        assert!(!encrypted.windows(s.len()).any(|b| b == s.as_bytes()))
    }
    let mut v = Vault::open(&p("data"), &key, true).unwrap();
    for (i, (name, bytes)) in inputs.iter().enumerate() {
        let dest = p(&format!("out{i}"));
        v.export(i, &dest).unwrap();
        assert_eq!(
            Sha256::digest(fs::read(&dest).unwrap()),
            Sha256::digest(bytes)
        );
        assert_eq!(fs::read(p(name)).unwrap(), *bytes);
        assert!(v.export(i, &dest).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(dest.metadata().unwrap().permissions().mode() & 0o077, 0);
        }
    }
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 9);
}
#[test]
fn a4_corruption_does_not_publish() {
    let d = tempdir().unwrap();
    let p = |s: &str| d.path().join(s);
    let key = recovery_key().unwrap();
    Vault::create(&p("v"), PASS, &key).unwrap();
    let mut v = Vault::open(&p("v"), &key, true).unwrap();
    fs::write(p("f"), vec![42; 140000]).unwrap();
    v.import(&p("f")).unwrap();
    let original = fs::read(p("v")).unwrap();
    let check = |bytes: &[u8], v: &mut Vault| {
        fs::write(p("v"), bytes).unwrap();
        assert!(Vault::open(&p("v"), &key, true).is_err());
        assert!(v.export(0, &p("out")).is_err());
        assert!(!p("out").exists());
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 2);
    };
    for i in [
        0,
        4,
        8,
        26,
        31,
        49,
        121,
        195,
        196,
        215,
        496,
        original.len() - 1,
    ] {
        let mut bad = original.clone();
        bad[i] ^= 255;
        check(&bad, &mut v)
    }
    for i in [0, 214, 215, 1000, original.len() - 1] {
        check(&original[..i], &mut v)
    }
    let mut bad = original.clone();
    bad.push(0);
    check(&bad, &mut v);
    let mut bad = original.clone();
    let (one, two) = bad[495..].split_at_mut(65552);
    one.swap_with_slice(&mut two[..65552]);
    check(&bad, &mut v);
    fs::write(p("v"), &original).unwrap();
    for bad in [
        "..", "../bad", "NUL", "COM1.txt", "/tmp/no", "a\\b", "abc.", "C:evil", "a\n",
    ] {
        assert!(v.import_named(&p("f"), bad).is_err())
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(d.path(), p("link")).unwrap();
        assert!(v.export(0, &p("link/out")).is_err());
        assert!(!p("out").exists());
        assert!(v.import_named(&p("link/f"), "alias").is_err());
    }
}
#[test]
fn a5_recovery_rotation_and_a6_clean_preferences() {
    let d = tempdir().unwrap();
    let p = |s: &str| d.path().join(s);
    let k = recovery_key().unwrap();
    let new = recovery_key().unwrap();
    Vault::create(&p("v"), PASS, &k).unwrap();
    assert!(Vault::open(&p("v"), &new, true).is_err());
    assert!(Vault::open(&p("v"), "", false).is_err());
    Launcher::new(PASS)
        .unwrap()
        .save(&p("prefs"), false)
        .unwrap();
    fs::remove_file(p("prefs")).unwrap();
    Launcher::new(OTHER)
        .unwrap()
        .save(&p("prefs"), false)
        .unwrap();
    assert!(Vault::open(&p("v"), OTHER, false).is_err());
    let mut v = Vault::open(&p("v"), &k, true).unwrap();
    v.backup(&p("old")).unwrap();
    let mut stale = Vault::open(&p("v"), &k, true).unwrap();
    v.change_password(OTHER).unwrap();
    assert!(stale.rotate_recovery(&new).is_err());
    v.rotate_recovery(&new).unwrap();
    v.lock();
    assert!(Vault::open(&p("v"), PASS, false).is_err());
    assert!(Vault::open(&p("v"), &k, true).is_err());
    Vault::open(&p("v"), OTHER, false).unwrap();
    Vault::open(&p("v"), &new, true).unwrap();
    Vault::open(&p("old"), &k, true)
        .unwrap()
        .backup(&p("restored"))
        .unwrap();
    Vault::open(&p("restored"), PASS, false).unwrap();
    assert!(Vault::create(&p("v"), PASS, &k).is_err());
}

#[test]
fn offline_disclaimer_matches_packaged_notice() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rhk"))
        .arg("disclaimer")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout)
        .unwrap()
        .replace("\r\n", "\n");
    assert_eq!(
        text,
        include_str!("../../../DISCLAIMER.md").replace("\r\n", "\n")
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn short_pin_is_launcher_only_and_reset_is_per_profile() {
    let temp = tempdir().unwrap();
    let file = temp.path().join("launcher.json");
    let vault = temp.path().join("untouched.rhk");
    fs::write(&vault, b"original fixture").unwrap();
    for pin in ["", "123", "  1 ", "😀😀😀"] {
        assert!(matches!(Launcher::new(pin), Err(Error::Pin)));
    }
    assert!(matches!(
        Launcher::with_reset("12345678", Some("12345678")),
        Err(Error::ResetCode)
    ));
    let owner = "synthetic owner verification";
    let mut a = Launcher::with_reset("2086", Some(owner)).unwrap();
    a.save(&file, false).unwrap();
    let data = fs::read_to_string(&file).unwrap();
    assert!(!data.contains(owner) && !data.contains("2086"));
    a.verify("2086").unwrap();
    assert!(a.reset_profile(&file, "2086").is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), data);
    assert!(matches!(
        Vault::create(
            &temp.path().join("short.rhk"),
            "2086",
            &recovery_key().unwrap()
        ),
        Err(Error::Password)
    ));
    let mut another = Launcher::new("2086").unwrap();
    assert!(!another.has_reset());
    assert!(another.reset_profile(&file, owner).is_err());
    let mut stale = Launcher::load(&file).unwrap();
    let mut b = Launcher::load(&file).unwrap();
    b.change_reset(&file, "2086", "second private code")
        .unwrap();
    assert!(stale.reset_profile(&file, owner).is_err());
    assert!(file.is_file());
    let mut current = Launcher::load(&file).unwrap();
    current.reset_profile(&file, "second private code").unwrap();
    assert!(!file.exists());
    assert_eq!(fs::read(vault).unwrap(), b"original fixture");
}

#[test]
fn change_legacy_password_to_pin_preserves_rules_and_reset() {
    let dir = tempdir().unwrap();
    let profile = dir.path().join("profile");
    let mut old = Launcher::new(PASS).unwrap();
    old.add(&std::env::current_exe().unwrap()).unwrap();
    old.save(&profile, false).unwrap();
    let before = fs::read(&profile).unwrap();
    assert!(old.change_pin(&profile, OTHER, "8652").is_err());
    assert_eq!(fs::read(&profile).unwrap(), before);
    let mut app = Launcher::load(&profile).unwrap();
    app.change_reset(&profile, PASS, "offline test reset")
        .unwrap();
    assert!(
        app.change_pin(&profile, PASS, "offline test reset")
            .is_err()
    );
    app.change_pin(&profile, PASS, "8652").unwrap();
    let mut after = Launcher::load(&profile).unwrap();
    assert_eq!(after.targets(), old.targets());
    after.verify("8652").unwrap();
    assert!(Launcher::load(&profile).unwrap().verify(PASS).is_err());
    after.reset_profile(&profile, "offline test reset").unwrap();
    assert!(!profile.exists());
}
