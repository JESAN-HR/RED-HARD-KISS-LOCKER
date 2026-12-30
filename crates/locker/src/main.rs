use locker::{Error, Result, Vault, launcher::Launcher, recovery_key};
use std::{
    io::{self, Write},
    path::Path,
};
use zeroize::Zeroizing;
fn secret(label: &str) -> Result<Zeroizing<String>> {
    Ok(Zeroizing::new(rpassword::prompt_password(label)?))
}
fn password() -> Result<Zeroizing<String>> {
    confirmed("New passphrase (12+ bytes): ")
}
fn confirmed(prompt: &str) -> Result<Zeroizing<String>> {
    let a = secret(prompt)?;
    if a != secret("Repeat passphrase: ")? {
        return Err(Error::Denied);
    }
    Ok(a)
}
fn issue(rotating: bool) -> Result<Zeroizing<String>> {
    let key = recovery_key()?;
    let kind = if rotating {
        "New replacement key. Rotation keeps the data key. Older copies need their old credentials."
    } else {
        "New vault recovery key. Use disposable files. Keep and test an external backup."
    };
    // rpassword writes to the controlling terminal, independent of redirected stderr.
    let prompt = Zeroizing::new(format!(
        "{kind}\nExperimental alpha, provided without warranty. Developers cannot reset either credential. Losing both may permanently prevent access. Reinstalling does not decrypt files. Cancel with an empty answer.\nStore separately. Anyone with this key can unlock the vault.\n{}\nRetype saved recovery key: ",
        key.as_str()
    ));
    if secret(&prompt)? != key {
        return Err(Error::Denied);
    }
    Ok(key)
}
fn demo() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let p = |name: &str| tmp.path().join(name);
    let pass = recovery_key()?;
    let key = recovery_key()?;
    let auth = recovery_key()?;
    // Independent, disposable launcher profile.
    let mut launcher = Launcher::new(&auth)?;
    #[cfg(unix)]
    let app = Path::new("/usr/bin/true").to_owned();
    #[cfg(windows)]
    let app = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .ok_or(Error::Selection)?
        .join("System32/whoami.exe");
    launcher.add(&app)?;
    if launcher.launch(0, None).is_ok() || !launcher.launch(0, Some(&auth))?.wait()?.success() {
        return Err(Error::Denied);
    }
    println!("Launcher lock: cancel denied, authorized program exited successfully.");
    let data = b"offline demo\0\xFF";
    std::fs::write(p("sample"), data)?;
    Vault::create(&p("demo.rhk"), &pass, &key)?;
    let mut vault = Vault::open(&p("demo.rhk"), &pass, false)?;
    vault.import(&p("sample"))?;
    vault.lock();
    drop(vault);
    drop(pass);
    Vault::open(&p("demo.rhk"), &key, true)?.export(0, &p("restored"))?;
    if std::fs::read(p("restored"))? != data {
        return Err(Error::Format);
    }
    println!("Encrypted vault: recovered after lock and reopen. Export matches byte for byte.");
    Ok(())
}
fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map(String::as_str).ok_or(Error::Selection);
    if args.first().is_none_or(|a| a == "--help") {
        println!(
            "RED-HARD-KISS-LOCKER\n  rhk demo\n  rhk disclaimer\n  rhk create VAULT\n  rhk [--recovery] verify|list|password|rotate VAULT\n  rhk [--recovery] import|backup|restore VAULT FILE\n  rhk [--recovery] export VAULT INDEX NEW_FILE\n  rhk launcher-create PROFILE\n  rhk add PROFILE ABSOLUTE_EXE\n  rhk launch PROFILE INDEX\nIndex starts at 0. Copies leave plaintext. Launcher lock is bypassable by direct launch."
        );
        return Ok(());
    }
    let rec = arg(0)? == "--recovery";
    let n = usize::from(rec);
    let cmd = arg(n)?;
    if cmd == "disclaimer" {
        print!("{}", include_str!("../../../DISCLAIMER.md"));
        return Ok(());
    }
    if cmd == "demo" {
        return demo();
    }
    let path = Path::new(arg(n + 1)?);
    let extra = || arg(n + 2);
    let index = || extra()?.parse().map_err(|_| Error::Selection);
    match cmd {
        "create" => {
            let pass = password()?;
            Vault::create(path, &pass, &issue(false)?)
        }
        "launcher-create" => {
            Launcher::new(&confirmed("Launcher PIN or password (4+ characters): ")?)?
                .save(path, false)
        }
        "add" | "launch" => {
            let mut profile = Launcher::load(path)?;
            let pass = secret("Launcher passphrase (empty cancels): ")?;
            if cmd == "add" {
                profile.verify(&pass)?;
                profile.add(Path::new(extra()?))?;
                profile.save(path, true)
            } else {
                let result = profile.launch(index()?, (!pass.is_empty()).then_some(pass.as_str()));
                if profile.history().is_some() {
                    profile.save(path, true)?
                }
                let mut child = result?;
                if child.wait()?.success() {
                    Ok(())
                } else {
                    Err(Error::Selection)
                }
            }
        }
        _ => {
            let mut vault = Vault::open(
                path,
                &secret(if rec {
                    "Recovery key: "
                } else {
                    "Vault passphrase: "
                })?,
                rec,
            )?;
            match cmd {
                "verify" => {
                    println!("Authenticated complete vault");
                    Ok(())
                }
                "list" => {
                    for (i, e) in vault.entries()?.iter().enumerate() {
                        println!("{i}  {} bytes  {}", e.size, e.name)
                    }
                    Ok(())
                }
                "import" => vault.import(Path::new(extra()?)),
                "export" => vault.export(index()?, Path::new(arg(n + 3)?)),
                "backup" | "restore" => vault.backup(Path::new(extra()?)),
                "password" => vault.change_password(&password()?),
                "rotate" => vault.rotate_recovery(&issue(true)?),
                _ => Err(Error::Selection),
            }
        }
    }
}
fn main() {
    if let Err(e) = run() {
        let _ = writeln!(io::stderr(), "{e}");
        std::process::exit(1)
    }
}
