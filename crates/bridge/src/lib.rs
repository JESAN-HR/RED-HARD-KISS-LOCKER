//! JNI boundary for the app's private storage. No shell, arbitrary file operations,
//! key handles or session keys cross the boundary. One authenticated action per call.
use jni::{
    JNIEnv,
    objects::{JByteArray, JObject, JString},
    sys::jstring,
};
use locker::{Error, Result, Vault, launcher::Launcher, recovery_key};
use std::path::Path;
use zeroize::Zeroizing;

fn execute(stage: &Path, op: &str, arg: &str, secret: &str, other: &str) -> Result<String> {
    // Only the owner publishes a candidate, after rechecking cancellation.
    let id = stage
        .file_name()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_prefix(".work-"))
        .ok_or(Error::Selection)?;
    if id.len() != 36
        || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
        || !stage.symlink_metadata()?.is_dir()
    {
        return Err(Error::Selection);
    }
    let dir = stage.parent().ok_or(Error::Selection)?;
    let profile = dir.join("launcher.json");
    let candidate = stage.join("vault.rhk");
    let vault = dir.join("vault.rhk");
    let incoming = stage.join("incoming");
    let outgoing = stage.join("outgoing");
    let (rec, op) = op
        .strip_prefix("recover/")
        .map_or((false, op), |op| (true, op));
    match op {
        "issue" => return Ok(recovery_key()?.to_string()),
        "setup" => Launcher::new(secret)?.save(&stage.join("launcher.json"), false)?,
        "authorize" => Launcher::load(&profile)?.verify(secret)?,
        "create" => Vault::create(&candidate, secret, other)?,
        "restore" => Vault::open(&incoming, secret, rec)?.backup(&candidate)?,
        "list" | "import" | "export" | "backup" | "password" | "rotate" => {
            let mut v = Vault::open(&vault, secret, rec)?;
            if matches!(op, "import" | "password" | "rotate") {
                v.backup(&candidate)?;
                v = Vault::open(&candidate, secret, rec)?;
            }
            match op {
                "list" => {
                    return serde_json::to_string(
                        &v.entries()?.iter().map(|e| &e.name).collect::<Vec<_>>(),
                    )
                    .map_err(|_| Error::Format);
                }
                "import" => v.import_named(&incoming, arg)?,
                "export" => v.export(arg.parse().map_err(|_| Error::Selection)?, &outgoing)?,
                "backup" => v.backup(&outgoing)?,
                "password" => v.change_password(other)?,
                "rotate" => v.rotate_recovery(other)?,
                _ => unreachable!(),
            }
        }
        _ => return Err(Error::Selection),
    }
    Ok("OK".into())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_rhk_locker_Native_call(
    mut env: JNIEnv<'_>,
    _object: JObject<'_>,
    root: JString<'_>,
    command: JString<'_>,
    argument: JString<'_>,
    credential: JByteArray<'_>,
    replacement: JByteArray<'_>,
) -> jstring {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Option<String> {
        let root: String = env.get_string(&root).ok()?.into();
        let op: String = env.get_string(&command).ok()?.into();
        let arg: String = env.get_string(&argument).ok()?.into();
        let secret = Zeroizing::new(env.convert_byte_array(&credential).ok()?);
        let other = Zeroizing::new(env.convert_byte_array(&replacement).ok()?);
        execute(
            Path::new(&root),
            &op,
            &arg,
            std::str::from_utf8(&secret).ok()?,
            std::str::from_utf8(&other).ok()?,
        )
        .ok()
    }))
    .ok()
    .flatten();
    result
        .and_then(|s| env.new_string(Zeroizing::new(s).as_str()).ok())
        .map_or(std::ptr::null_mut(), |s| s.into_raw())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn android_actions_share_rust_format() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path();
        let root = &dir.join(".work-00000000-0000-0000-0000-000000000001");
        std::fs::create_dir(root).unwrap();
        let commit = || std::fs::rename(root.join("vault.rhk"), dir.join("vault.rhk")).unwrap();
        let key = execute(root, "issue", "", "", "").unwrap();
        let pass = "synthetic secret";
        execute(root, "create", "", pass, &key).unwrap();
        commit();
        std::fs::write(root.join("incoming"), b"sample").unwrap();
        execute(root, "recover/import", "sample.txt", &key, "").unwrap();
        assert_eq!(execute(root, "list", "", pass, "").unwrap(), "[]");
        commit();
        assert_eq!(
            execute(root, "list", "", pass, "").unwrap(),
            "[\"sample.txt\"]"
        );
        execute(root, "recover/export", "0", &key, "").unwrap();
        assert_eq!(std::fs::read(root.join("outgoing")).unwrap(), b"sample");
        std::fs::remove_file(root.join("outgoing")).unwrap();
        execute(root, "backup", "", pass, "").unwrap();
        let backup = std::fs::read(root.join("outgoing")).unwrap();
        assert_eq!(backup, std::fs::read(dir.join("vault.rhk")).unwrap());
        std::fs::write(root.join("incoming"), &backup).unwrap();
        execute(root, "recover/restore", "", &key, "").unwrap();
        assert_eq!(backup, std::fs::read(root.join("vault.rhk")).unwrap());
        std::fs::remove_file(root.join("vault.rhk")).unwrap();
        execute(root, "password", "", pass, "another test phrase").unwrap();
        assert_eq!(backup, std::fs::read(dir.join("vault.rhk")).unwrap());
        commit();
        assert!(execute(root, "list", "", pass, "").is_err());
        let next = execute(root, "issue", "", "", "").unwrap();
        execute(root, "recover/rotate", "", &key, &next).unwrap();
        commit();
        assert!(execute(root, "recover/list", "", &key, "").is_err());
        assert_eq!(
            execute(root, "recover/list", "", &next, "").unwrap(),
            "[\"sample.txt\"]"
        );
        assert!(execute(dir, "issue", "", "", "").is_err());
        execute(root, "setup", "", "separate fixture", "").unwrap();
        std::fs::rename(root.join("launcher.json"), dir.join("launcher.json")).unwrap();
        assert!(execute(root, "authorize", "", "another test phrase", "").is_err());
        execute(root, "authorize", "", "separate fixture", "").unwrap();
        assert!(execute(root, "remove", "", pass, "").is_err());
        assert!(execute(root, "list", "", "wrong", "").is_err());
    }
}
