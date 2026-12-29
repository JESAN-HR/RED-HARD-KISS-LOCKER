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

fn execute(dir: &Path, op: &str, arg: &str, secret: &str, other: &str) -> Result<String> {
    let profile = dir.join("launcher.json");
    let vault = dir.join("vault.rhk");
    let incoming = dir.join("incoming");
    let outgoing = dir.join("outgoing");
    let (rec, op) = op
        .strip_prefix("recover/")
        .map_or((false, op), |op| (true, op));
    match op {
        "issue" => return Ok(recovery_key()?.to_string()),
        "setup" => Launcher::new(secret)?.save(&profile, false)?,
        "authorize" => Launcher::load(&profile)?.verify(secret)?,
        "create" => Vault::create(&vault, secret, other)?,
        "restore" => Vault::open(&incoming, secret, rec)?.backup(&vault)?,
        "list" | "import" | "export" | "backup" | "password" | "rotate" => {
            let mut v = Vault::open(&vault, secret, rec)?;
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
        let root = d.path();
        let key = execute(root, "issue", "", "", "").unwrap();
        let pass = "synthetic secret";
        execute(root, "create", "", pass, &key).unwrap();
        std::fs::write(root.join("incoming"), b"sample").unwrap();
        execute(root, "recover/import", "sample.txt", &key, "").unwrap();
        assert_eq!(
            execute(root, "list", "", pass, "").unwrap(),
            "[\"sample.txt\"]"
        );
        execute(root, "recover/export", "0", &key, "").unwrap();
        assert_eq!(std::fs::read(root.join("outgoing")).unwrap(), b"sample");
        assert!(execute(root, "remove", "", pass, "").is_err());
        assert!(execute(root, "list", "", "wrong", "").is_err());
    }
}
