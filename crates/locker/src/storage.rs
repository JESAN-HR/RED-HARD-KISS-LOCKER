use crate::{Error, Result};
use std::{
    fs::File,
    io::Write,
    path::{Component, Path, PathBuf},
};
use tempfile::NamedTempFile;

// The parent must be owner controlled. Refuse link components, including the leaf.
pub(crate) fn checked(path: &Path) -> Result<PathBuf> {
    if path.file_name().is_none() {
        return Err(Error::Selection);
    }
    let mut out = PathBuf::new();
    for part in path.components() {
        if matches!(part, Component::ParentDir) {
            return Err(Error::Selection);
        }
        #[cfg(windows)]
        match part {
            Component::Prefix(prefix) => {
                // No network shares or device namespaces. Windows canonical paths
                // returned by file pickers may have a verbatim local drive prefix.
                use std::path::Prefix;
                if !matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) {
                    return Err(Error::Selection);
                }
                out.push(part);
                continue;
            }
            Component::Normal(name) if !name.to_str().is_some_and(crate::vault::name_ok) => {
                return Err(Error::Selection);
            }
            _ => {}
        }
        out.push(part);
        match out.symlink_metadata() {
            Ok(meta) => {
                if meta.is_symlink() {
                    return Err(Error::Selection);
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if meta.file_attributes() & 0x400 != 0 {
                        return Err(Error::Selection);
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && out == path => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(out)
}
pub(crate) fn source(path: &Path) -> Result<File> {
    let path = checked(path)?;
    if !path.metadata()?.is_file() {
        return Err(Error::Selection);
    }
    let f = File::open(path)?;
    if !f.metadata()?.is_file() {
        return Err(Error::Selection);
    }
    Ok(f)
}

pub(crate) fn stage(
    path: &Path,
    replace: bool,
    write: impl FnOnce(&mut File) -> Result<()>,
) -> Result<()> {
    checked(path)?;
    if !replace && path.try_exists()? {
        return Err(Error::Selection);
    }
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = NamedTempFile::new_in(dir)?;
    write(tmp.as_file_mut())?;
    tmp.as_file().sync_all()?;
    if replace {
        tmp.persist(path)
    } else {
        tmp.persist_noclobber(path)
    }
    .map_err(|e| e.error)?;
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(())
}
pub fn save_secret(path: &Path, secret: &str) -> Result<()> {
    stage(path, false, |file| {
        writeln!(
            file,
            "RED-HARD-KISS-LOCKER  /  OFFLINE RECOVERY\n\n{secret}\n\nAnyone with this key and the vault can read its contents.\nKeep this sheet separate. Test recovery before relying on it."
        )?;
        Ok(())
    })
}
