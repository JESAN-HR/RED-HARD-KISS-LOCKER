use crate::{
    Error, MEMORY, Result, calibrated_rounds, derive, random,
    storage::{source, stage},
    work::checkpoint,
};
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305 as Cipher,
    aead::{
        Aead, Payload,
        stream::{DecryptorBE32, EncryptorBE32},
    },
};
use std::{
    fs::File,
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};
use zeroize::Zeroizing;
pub(crate) type Key = Zeroizing<[u8; 32]>;
const MAGIC: &[u8; 8] = b"RHKV\x01\x00\x00\x00";
const HEAD: usize = 215;
const FRAME: usize = 65536;
const META: usize = 264;
const MAX_FILES: usize = 4096;
const MAX_SIZE: u64 = 1 << 40;
type Header = [u8; HEAD];
type Encoder = EncryptorBE32<Cipher>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub size: u64,
}

pub fn recovery_key() -> Result<Zeroizing<String>> {
    let key = Zeroizing::new(random::<32>()?);
    Ok(Zeroizing::new(hex::encode(key.as_slice())))
}
fn recovery(s: &str) -> Result<Key> {
    let mut key = Zeroizing::new([0; 32]);
    hex::decode_to_slice(s.trim(), key.as_mut()).map_err(|_| Error::Denied)?;
    Ok(key)
}
fn count(h: &Header) -> usize {
    u32::from_le_bytes(h[192..196].try_into().unwrap()) as usize
}
fn read_header(f: &mut File) -> Result<Header> {
    let mut h = [0; HEAD];
    f.read_exact(&mut h)?;
    if &h[..8] != MAGIC
        || h[24..28] != MEMORY.to_le_bytes()
        || !(3..=6).contains(&rounds(&h))
        || count(&h) > MAX_FILES
    {
        return Err(Error::Format);
    }
    Ok(h)
}
fn rounds(h: &Header) -> u32 {
    u32::from_le_bytes(h[28..32].try_into().unwrap())
}
fn slot(h: &Header, rec: bool, credential: &str) -> Result<(usize, Key, Vec<u8>)> {
    // The recovery slot is independent of changes to password parameters.
    if rec {
        Ok((120, recovery(credential)?, [&h[..24], b"recovery"].concat()))
    } else {
        Ok((
            48,
            derive(credential.as_bytes(), &h[32..48], rounds(h))?,
            [&h[..48], b"password"].concat(),
        ))
    }
}
fn wrap(h: &mut Header, key: &Key, rec: bool, credential: &str) -> Result<()> {
    if !rec {
        h[24..28].copy_from_slice(&MEMORY.to_le_bytes());
        h[28..32].copy_from_slice(&calibrated_rounds()?.to_le_bytes());
        h[32..48].copy_from_slice(&random::<16>()?);
    }
    let (start, kek, aad) = slot(h, rec, credential)?;
    let nonce = random::<24>()?;
    let ct = Cipher::new((&*kek).into())
        .encrypt(
            (&nonce).into(),
            Payload {
                msg: key.as_ref(),
                aad: &aad,
            },
        )
        .map_err(|_| Error::Format)?;
    h[start..start + 24].copy_from_slice(&nonce);
    h[start + 24..start + 72].copy_from_slice(&ct);
    Ok(())
}
fn unwrap_key(h: &Header, rec: bool, credential: &str) -> Result<Key> {
    let (start, kek, aad) = slot(h, rec, credential)?;
    let buf = Zeroizing::new(
        Cipher::new((&*kek).into())
            .decrypt(
                h[start..start + 24].into(),
                Payload {
                    msg: &h[start + 24..start + 72],
                    aad: &aad,
                },
            )
            .map_err(|_| Error::Denied)?,
    );
    let mut key = Zeroizing::new([0; 32]);
    key.copy_from_slice(&buf);
    Ok(key)
}

pub(crate) fn name_ok(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    let numbered_device = stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
        .is_some_and(|suffix| suffix.chars().count() == 1 && suffix.chars().all(char::is_numeric));
    !name.is_empty()
        && name.len() <= 255
        && !name.ends_with([' ', '.'])
        && !matches!(
            stem.as_str(),
            "NUL" | "PRN" | "CON" | "AUX" | "CONIN$" | "CONOUT$"
        )
        && !numbered_device
        && !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        && !name.chars().any(char::is_control)
}
fn begin(f: &mut File, h: &mut Header, k: &Key) -> Result<Encoder> {
    h[196..].copy_from_slice(&random::<19>()?);
    f.write_all(h)?;
    Ok(Encoder::new((&**k).into(), h[196..].into()))
}
fn emit(f: &mut File, enc: &mut Encoder, h: &Header, msg: &[u8]) -> Result<()> {
    checkpoint(msg.len())?;
    f.write_all(
        &enc.encrypt_next(Payload { msg, aad: h })
            .map_err(|_| Error::Format)?,
    )?;
    Ok(())
}
fn finish(f: &mut File, enc: Encoder, h: &Header) -> Result<()> {
    f.write_all(
        &enc.encrypt_last(Payload { msg: &[], aad: h })
            .map_err(|_| Error::Format)?,
    )?;
    Ok(())
}
fn eof(r: &mut File) -> Result<()> {
    if r.read(&mut [0])? != 0 {
        return Err(Error::Format);
    }
    Ok(())
}
fn walk(
    f: &mut File,
    h: &Header,
    k: &Key,
    mut visit: impl FnMut(usize, bool, &[u8]) -> Result<()>,
) -> Result<Vec<Entry>> {
    let mut dec = DecryptorBE32::<Cipher>::new((&**k).into(), h[196..].into());
    let mut buf = vec![0; FRAME + 16];
    let mut next = |n: usize| -> Result<Zeroizing<Vec<u8>>> {
        checkpoint(n)?;
        f.read_exact(&mut buf[..n + 16])?;
        dec.decrypt_next(Payload {
            msg: &buf[..n + 16],
            aad: h,
        })
        .map(Zeroizing::new)
        .map_err(|_| Error::Denied)
    };
    let mut entries = Vec::<Entry>::new();
    for i in 0..count(h) {
        let meta = next(META)?;
        let size = u64::from_le_bytes(meta[..8].try_into().unwrap());
        let end = 9 + meta[8] as usize;
        let name = std::str::from_utf8(&meta[9..end]).map_err(|_| Error::Format)?;
        if size > MAX_SIZE
            || !name_ok(name)
            || entries.iter().any(|e| e.name == name)
            || meta[end..].iter().any(|b| *b != 0)
        {
            return Err(Error::Format);
        }
        entries.push(Entry {
            name: name.to_owned(),
            size,
        });
        visit(i, true, &meta)?;
        let mut left = size;
        while left > 0 {
            let n = left.min(FRAME as u64) as usize;
            visit(i, false, &next(n)?)?;
            left -= n as u64;
        }
    }
    let mut last = [0; 16];
    f.read_exact(&mut last)?;
    dec.decrypt_last(Payload { msg: &last, aad: h })
        .map_err(|_| Error::Denied)?;
    eof(f)?;
    Ok(entries)
}

pub struct Vault {
    path: PathBuf,
    header: Header,
    key: Option<Key>,
    entries: Vec<Entry>,
    last: Instant,
    wall: SystemTime,
    timeout: Duration,
}

impl Vault {
    fn fresh(pass: &str, saved_key: &str) -> Result<(Header, Key)> {
        let key = Zeroizing::new(random::<32>()?);
        let mut h = [0; HEAD];
        h[..8].copy_from_slice(MAGIC);
        h[8..24].copy_from_slice(&random::<16>()?);
        wrap(&mut h, &key, false, pass)?;
        wrap(&mut h, &key, true, saved_key)?;
        Ok((h, key))
    }
    pub fn create(path: &Path, pass: &str, saved_key: &str) -> Result<()> {
        let (mut h, key) = Self::fresh(pass, saved_key)?;
        stage(path, false, |out| {
            let enc = begin(out, &mut h, &key)?;
            finish(out, enc, &h)
        })
    }
    pub fn open(path: &Path, credential: &str, rec: bool) -> Result<Self> {
        let mut f = source(path)?;
        let header = read_header(&mut f)?;
        let key = unwrap_key(&header, rec, credential)?;
        let entries = walk(&mut f, &header, &key, |_, _, _| Ok(()))?;
        Ok(Self {
            path: path.to_owned(),
            header,
            key: Some(key),
            entries,
            last: Instant::now(),
            wall: SystemTime::now(),
            timeout: Duration::from_secs(120),
        })
    }
    pub fn timeout(&mut self, time: Duration) {
        self.timeout = time;
        self.expire();
    }
    pub fn touch(&mut self) {
        if !self.expire() {
            self.last = Instant::now();
            self.wall = SystemTime::now()
        }
    }
    pub fn expire(&mut self) -> bool {
        if self.last.elapsed() >= self.timeout
            || self.wall.elapsed().map_or(true, |t| t >= self.timeout)
        {
            self.lock()
        }
        self.key.is_none()
    }
    pub fn lock(&mut self) {
        self.key = None;
        self.entries.clear()
    }
    pub fn entries(&mut self) -> Result<&[Entry]> {
        self.active()?;
        Ok(&self.entries)
    }
    fn active(&mut self) -> Result<()> {
        if self.expire() {
            Err(Error::Locked)
        } else {
            Ok(())
        }
    }
    fn current(&mut self, writer: bool) -> Result<File> {
        self.active()?;
        let mut f = source(&self.path)?;
        if writer {
            f.try_lock().map_err(|_| Error::Locked)?;
            // A competing writer may have renamed a new generation into place
            // between opening the old inode and acquiring this lock.
            #[cfg(unix)]
            if read_header(&mut source(&self.path)?)? != self.header {
                return Err(Error::Locked);
            }
        }
        if read_header(&mut f)? != self.header {
            return Err(Error::Locked);
        }
        Ok(f)
    }
    pub fn export(&mut self, index: usize, dest: &Path) -> Result<()> {
        let mut f = self.current(false)?;
        if index >= self.entries.len() {
            return Err(Error::Selection);
        }
        // Authenticate the complete current version before even staging plaintext.
        walk(
            &mut f,
            &self.header,
            self.key.as_ref().ok_or(Error::Locked)?,
            |_, _, _| Ok(()),
        )?;
        f.rewind()?;
        if read_header(&mut f)? != self.header {
            return Err(Error::Locked);
        }
        stage(dest, false, |out| {
            walk(
                &mut f,
                &self.header,
                self.key.as_ref().ok_or(Error::Locked)?,
                |i, meta, chunk| {
                    if index == i && !meta {
                        out.write_all(chunk)?
                    }
                    Ok(())
                },
            )?;
            self.active()
        })
    }
    /// Use on a freshly opened backup for restore. Always verify the copied bytes.
    pub fn backup(&mut self, dest: &Path) -> Result<()> {
        let mut f = self.current(false)?;
        stage(dest, false, |out| {
            f.rewind()?;
            let mut buf = vec![0; FRAME];
            loop {
                let n = f.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                checkpoint(n)?;
                out.write_all(&buf[..n])?;
            }
            out.rewind()?;
            if read_header(out)? != self.header {
                return Err(Error::Locked);
            }
            walk(
                out,
                &self.header,
                self.key.as_ref().ok_or(Error::Locked)?,
                |_, _, _| Ok(()),
            )?;
            self.active()
        })
    }
    pub fn import(&mut self, path: &Path) -> Result<()> {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or(Error::Selection)?;
        self.import_named(path, name)
    }
    pub fn import_named(&mut self, path: &Path, name: &str) -> Result<()> {
        self.active()?;
        if !name_ok(name)
            || self.entries.len() >= MAX_FILES
            || self.entries.iter().any(|e| e.name == name)
            || path.canonicalize()? == self.path.canonicalize()?
        {
            return Err(Error::Selection);
        }
        let mut input = source(path)?;
        let size = input.metadata()?.len();
        if size > MAX_SIZE {
            return Err(Error::Selection);
        }
        let mut h = self.header;
        h[192..196].copy_from_slice(&((self.entries.len() + 1) as u32).to_le_bytes());
        self.rewrite(h, |out, enc, h| {
            let mut meta = Zeroizing::new([0; META]);
            meta[..8].copy_from_slice(&size.to_le_bytes());
            meta[8] = name.len() as u8;
            meta[9..9 + name.len()].copy_from_slice(name.as_bytes());
            emit(out, enc, h, meta.as_ref())?;
            let mut buf = Zeroizing::new(vec![0; FRAME]);
            let mut left = size;
            while left > 0 {
                let n = left.min(FRAME as u64) as usize;
                input.read_exact(&mut buf[..n])?;
                emit(out, enc, h, &buf[..n])?;
                left -= n as u64;
            }
            eof(&mut input)
        })?;
        self.entries.push(Entry {
            name: name.to_owned(),
            size,
        });
        Ok(())
    }
    /// Make an independent v1 vault. Only authenticated ciphertext is staged.
    /// Verify both slots and compare a complete readback before publication.
    pub fn migrate(&mut self, dest: &Path, new_pass: &str, new_recovery: &str) -> Result<()> {
        use sha2::{Digest, Sha256};
        use subtle::ConstantTimeEq;
        let mut src = self.current(false)?;
        let (mut h, key) = Self::fresh(new_pass, new_recovery)?;
        h[192..196].copy_from_slice(&self.header[192..196]);
        stage(dest, false, |out| {
            let mut original = Sha256::new();
            let mut enc = begin(out, &mut h, &key)?;
            let entries = walk(
                &mut src,
                &self.header,
                self.key.as_ref().ok_or(Error::Locked)?,
                |_, _, msg| {
                    original.update(msg);
                    emit(out, &mut enc, &h, msg)
                },
            )?;
            finish(out, enc, &h)?;
            checkpoint(0)?;
            out.rewind()?;
            let read = read_header(out)?;
            let restored = unwrap_key(&read, false, new_pass)?;
            let recovered = unwrap_key(&read, true, new_recovery)?;
            if read != h || !bool::from(restored.as_slice().ct_eq(recovered.as_slice())) {
                return Err(Error::Denied);
            }
            let mut copy = Sha256::new();
            let verified = walk(out, &read, &recovered, |_, _, msg| {
                copy.update(msg);
                Ok(())
            })?;
            if entries != verified || original.finalize() != copy.finalize() {
                return Err(Error::Denied);
            }
            self.active()
        })
    }
    pub fn change_password(&mut self, new: &str) -> Result<()> {
        self.rotate(new, false)
    }
    pub fn rotate_recovery(&mut self, saved_key: &str) -> Result<()> {
        self.rotate(saved_key, true)
    }
    fn rotate(&mut self, new: &str, rec: bool) -> Result<()> {
        self.active()?;
        let mut h = self.header;
        wrap(&mut h, self.key.as_ref().ok_or(Error::Locked)?, rec, new)?;
        self.rewrite(h, |_, _, _| Ok(()))
    }
    fn rewrite(
        &mut self,
        mut h: Header,
        append: impl FnOnce(&mut File, &mut Encoder, &Header) -> Result<()>,
    ) -> Result<()> {
        // MoveFileEx cannot reliably replace a file while its old handle is
        // open. Serialize Windows writers across the close/rename boundary.
        #[cfg(windows)]
        let _writer = windows_writer(&self.path)?;
        let mut f = self.current(true)?;
        let path = self.path.clone();
        stage(&path, true, |out| {
            let k = self.key.as_ref().ok_or(Error::Locked)?;
            let mut enc = begin(out, &mut h, k)?;
            walk(&mut f, &self.header, k, |_, _, msg| {
                emit(out, &mut enc, &h, msg)
            })?;
            append(out, &mut enc, &h)?;
            finish(out, enc, &h)?;
            #[cfg(windows)]
            drop(f);
            self.active()
        })?;
        self.header = h;
        Ok(())
    }
}

// A single short, fixed name avoids MAX_PATH growth and aliasing between
// different spellings of a vault. Only a freshly created, empty lock can be
// deleted on close. An existing file is never opened, truncated or removed.
#[cfg(windows)]
fn windows_writer(path: &Path) -> Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_FLAG_DELETE_ON_CLOSE: u32 = 0x0400_0000;
    crate::storage::checked(path)?;
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .custom_flags(FILE_FLAG_DELETE_ON_CLOSE)
        .open(path.with_file_name(".rhk-v1-writer.lock"))
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => Error::Locked,
            _ => Error::Io(e),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(windows)]
    fn windows_writer_excludes_concurrency_and_preserves_existing_files() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("sample.rhk");
        let marker = temp.path().join(".rhk-v1-writer.lock");
        let lock = windows_writer(&path).unwrap();
        assert!(windows_writer(&path).is_err());
        drop(lock);
        assert!(!marker.exists());
        std::fs::write(&marker, b"sentinel").unwrap();
        assert!(windows_writer(&path).is_err());
        assert_eq!(std::fs::read(&marker).unwrap(), b"sentinel");
    }
    #[test]
    fn verified_migration_is_independent_and_keeps_original() {
        let dir = tempfile::tempdir().unwrap();
        let path = |name: &str| dir.path().join(name);
        let old = recovery_key().unwrap();
        let new = recovery_key().unwrap();
        Vault::create(&path("original"), "original synthetic", &old).unwrap();
        let mut v = Vault::open(&path("original"), &old, true).unwrap();
        for (file, n) in [("empty", 0), ("multiple", FRAME * 2 + 7)] {
            std::fs::write(path(file), vec![73; n]).unwrap();
            v.import(&path(file)).unwrap();
        }
        let before = std::fs::read(path("original")).unwrap();
        assert!(
            v.migrate(&path("original"), "fresh synthetic", &new)
                .is_err()
        );
        v.migrate(&path("copy"), "fresh synthetic", &new).unwrap();
        assert_eq!(before, std::fs::read(path("original")).unwrap());
        Vault::open(&path("original"), "original synthetic", false).unwrap();
        assert!(Vault::open(&path("copy"), &old, true).is_err());
        assert!(Vault::open(&path("copy"), "original synthetic", false).is_err());
        Vault::open(&path("copy"), "fresh synthetic", false).unwrap();
        let mut copy = Vault::open(&path("copy"), &new, true).unwrap();
        assert_ne!(copy.key, v.key);
        assert_eq!(copy.entries, v.entries);
        for (i, file) in ["empty", "multiple"].iter().enumerate() {
            let dest = path(&format!("check{i}"));
            copy.export(i, &dest).unwrap();
            assert_eq!(
                std::fs::read(dest).unwrap(),
                std::fs::read(path(file)).unwrap()
            );
        }
    }
    #[test]
    fn a7_interrupted_rotation_and_disk_full() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault");
        let pass = "initial synthetic";
        let key = recovery_key().unwrap();
        Vault::create(&path, pass, &key).unwrap();
        let mut v = Vault::open(&path, &key, true).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let mut h = v.header;
        wrap(&mut h, v.key.as_ref().unwrap(), false, "replacement test").unwrap();
        for kind in [
            std::io::ErrorKind::Interrupted,
            std::io::ErrorKind::StorageFull,
        ] {
            assert!(
                v.rewrite(h, |f, _, _| {
                    f.write_all(b"partial")?;
                    Err(std::io::Error::from(kind).into())
                })
                .is_err()
            );
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
            Vault::open(&path, pass, false).unwrap();
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        }
    }
}
