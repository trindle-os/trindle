//! The keyring's file.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use argon2::{Algorithm, Argon2, Params, Version};
use blake2::digest::{KeyInit, Mac};
use blake2::Blake2bMac512;
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

use crate::toolkit::t;

mod disk;
#[cfg(test)]
mod tests;

const MAGIC: &[u8; 4] = b"RKR1";
const OLD_VERSION: u8 = 1;
const VERSION: u8 = 2;
pub const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const HEAD_LEN: usize = MAGIC.len() + 1 + SALT_LEN + NONCE_LEN;
const INDEX_LABEL: &[u8] = b"trindle keyring search index";

pub const ARGON: (u32, u32, u32) = (64 * 1024, 3, 1);

pub const LOGIN: &str = "login";
pub const DEFAULT_ALIAS: &str = "default";

pub type Key = Zeroizing<[u8; 32]>;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Locked,
    WrongPassword,
    NoSuch,
    Damaged,
    Newer,
    Io(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Error::Locked => write!(f, "{}", t!("keyring-error-locked")),
            Error::WrongPassword => write!(f, "{}", t!("keyring-error-wrong-password")),
            Error::NoSuch => write!(f, "{}", t!("keyring-error-no-such")),
            Error::Damaged => write!(f, "{}", t!("keyring-error-damaged")),
            Error::Newer => write!(f, "{}", t!("keyring-error-newer")),
            Error::Io(e) => write!(f, "{e}"),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        match e.raw_os_error() {
            Some(libc::ENOSPC) | Some(libc::EDQUOT) => Error::Io(t!("keyring-error-full").into()),
            Some(libc::EROFS) => Error::Io(t!("keyring-error-read-only").into()),
            _ => Error::Io(e.to_string()),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub label: String,
    pub attributes: BTreeMap<String, String>,
    pub secret: Vec<u8>,
    pub content_type: String,
    pub created: u64,
    pub modified: u64,
}

impl Drop for Item {
    fn drop(&mut self) {
        self.secret.zeroize();
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
struct Body {
    items: BTreeMap<String, BTreeMap<u64, Item>>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Index {
    pub collections: BTreeMap<String, Shelf>,
    pub aliases: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Shelf {
    pub label: String,
    pub created: u64,
    pub modified: u64,
    pub items: BTreeMap<u64, BTreeSet<String>>,
}

pub struct Store {
    path: PathBuf,
    salt: [u8; SALT_LEN],
    version: u8,
    index_key: Option<Key>,
    pub index: Index,
    open: Option<(Key, Body)>,
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn derive(password: &[u8], salt: &[u8]) -> Key {
    let (m, t, p) = ARGON;
    let params = Params::new(m, t, p, Some(32)).expect("the argon2 constant is valid");
    let mut key = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password, salt, key.as_mut())
        .expect("a 16-byte salt and a 32-byte key are within argon2's limits");
    key
}

fn index_key_of(key: &Key) -> Key {
    let mut mac = <Blake2bMac512 as KeyInit>::new_from_slice(&key[..]).expect("a 32-byte key suits blake2b");
    mac.update(INDEX_LABEL);
    let mut full = mac.finalize().into_bytes();
    let mut out = Zeroizing::new([0u8; 32]);
    out.copy_from_slice(&full[..32]);
    full.as_mut_slice().zeroize();
    out
}

fn hash(key: &[u8], name: &str, value: &str) -> String {
    let mut mac = <Blake2bMac512 as KeyInit>::new_from_slice(key).expect("a 16 or 32-byte key suits blake2b");
    mac.update(name.as_bytes());
    mac.update(&[0]);
    mac.update(value.as_bytes());
    mac.finalize().into_bytes().iter().fold(String::new(), |mut s, b| {
        let _ = std::fmt::Write::write_fmt(&mut s, format_args!("{b:02x}"));
        s
    })
}

fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("the kernel's random numbers are there");
    b
}

pub fn default_path() -> PathBuf {
    crate::common::files::data_home().join("trindle/keyring")
}

pub fn backup(path: &Path) -> PathBuf {
    path.with_file_name(format!("{}.bak", path.file_name().and_then(|n| n.to_str()).unwrap_or("keyring")))
}

pub fn salt_in(bytes: &[u8]) -> Option<[u8; SALT_LEN]> {
    if bytes.len() < HEAD_LEN || &bytes[..4] != MAGIC || !(OLD_VERSION..=VERSION).contains(&bytes[4]) {
        return None;
    }
    bytes[5..5 + SALT_LEN].try_into().ok()
}

pub fn new_salt() -> [u8; SALT_LEN] {
    random()
}

struct Parsed<'a> {
    version: u8,
    salt: [u8; SALT_LEN],
    nonce: [u8; NONCE_LEN],
    index: Index,
    head: &'a [u8],
    sealed: &'a [u8],
}

fn parse(bytes: &[u8]) -> Result<Parsed<'_>, Error> {
    if bytes.len() <= MAGIC.len() || &bytes[..4] != MAGIC {
        return Err(Error::Damaged);
    }
    let version = bytes[4];
    if version > VERSION {
        return Err(Error::Newer);
    }
    if version < OLD_VERSION || bytes.len() < HEAD_LEN + 4 {
        return Err(Error::Damaged);
    }
    let salt: [u8; SALT_LEN] = bytes[5..5 + SALT_LEN].try_into().map_err(|_| Error::Damaged)?;
    let nonce: [u8; NONCE_LEN] = bytes[5 + SALT_LEN..HEAD_LEN].try_into().map_err(|_| Error::Damaged)?;
    let len = u32::from_le_bytes(bytes[HEAD_LEN..HEAD_LEN + 4].try_into().map_err(|_| Error::Damaged)?) as usize;
    let end = HEAD_LEN + 4 + len;
    if bytes.len() < end {
        return Err(Error::Damaged);
    }
    let index = serde_json::from_slice(&bytes[HEAD_LEN + 4..end]).map_err(|_| Error::Damaged)?;
    Ok(Parsed { version, salt, nonce, index, head: &bytes[..end], sealed: &bytes[end..] })
}

fn open_body(key: &Key, p: &Parsed) -> Result<Body, Error> {
    let cipher = XChaCha20Poly1305::new(key.as_ref().into());
    let plain = Zeroizing::new(cipher.decrypt(XNonce::from_slice(&p.nonce), Payload { msg: p.sealed, aad: p.head })
        .map_err(|_| Error::WrongPassword)?);
    serde_json::from_slice(&plain).map_err(|_| Error::Damaged)
}

impl Store {
    pub fn create(path: &Path, password: &[u8]) -> Result<Store, Error> {
        let salt = random::<SALT_LEN>();
        let key = derive(password, &salt);
        let mut store = Store {
            path: path.to_path_buf(), salt, version: VERSION, index_key: Some(index_key_of(&key)),
            index: Index::default(), open: Some((key, Body::default())),
        };
        store.add_collection(LOGIN, "Login")?;
        store.index.aliases.insert(DEFAULT_ALIAS.into(), LOGIN.into());
        store.save()?;
        Ok(store)
    }

    pub fn load(path: &Path) -> Result<Store, Error> {
        let bytes = match disk::read(path).and_then(|b| parse(&b).map(drop).map(|()| b)) {
            Ok(b) => b,
            Err(Error::Newer) => return Err(Error::Newer),
            Err(e) => match disk::read(&backup(path)) {
                Ok(b) if parse(&b).is_ok() => b,
                _ => return Err(e),
            },
        };
        let p = parse(&bytes)?;
        Ok(Store { path: path.to_path_buf(), salt: p.salt, version: p.version, index_key: None, index: p.index, open: None })
    }

    pub fn salt(&self) -> [u8; SALT_LEN] {
        self.salt
    }

    pub fn key(&self) -> Option<Key> {
        self.open.as_ref().map(|(key, _)| key.clone())
    }

    pub fn index_key(&self) -> Option<Key> {
        self.index_key.clone()
    }

    pub fn take_index_key(&mut self, key: Key) {
        self.index_key = Some(key);
    }

    pub fn can_search(&self) -> bool {
        self.hash_key().is_some()
    }

    fn hash_key(&self) -> Option<&[u8]> {
        if self.version == OLD_VERSION {
            Some(&self.salt)
        } else {
            self.index_key.as_ref().map(|k| &k[..])
        }
    }

    pub fn is_locked(&self) -> bool {
        self.open.is_none()
    }

    pub fn lock(&mut self) {
        self.open = None;
    }

    pub fn unlock(&mut self, password: &[u8]) -> Result<(), Error> {
        let key = derive(password, &self.salt);
        self.unlock_with_key(key)
    }

    pub fn unlock_with_key(&mut self, key: Key) -> Result<(), Error> {
        let main = disk::read(&self.path)?;
        let from_main = match parse(&main) {
            Err(Error::Newer) => return Err(Error::Newer),
            p => p.is_ok_and(|p| p.salt == self.salt),
        };
        let bytes = if from_main { main.clone() } else { disk::read(&backup(&self.path))? };
        let p = parse(&bytes)?;
        if p.salt != self.salt {
            return Err(Error::Damaged);
        }
        let body = open_body(&key, &p)?;
        let old = p.version < VERSION;
        self.index = p.index;
        self.version = VERSION;
        self.index_key = Some(index_key_of(&key));
        self.open = Some((key, body));
        self.reindex();
        if old {
            let on_disk = if from_main { &bytes } else { &main };
            if let Err(e) = disk::write(self, disk::Seal::Fresh, Some(on_disk)) {
                eprintln!("trindle-keyring: {}: left in the old form: {e}", self.path.display());
            }
        }
        Ok(())
    }

    pub fn rekey_with(&mut self, salt: [u8; SALT_LEN], key: Key) -> Result<(), Error> {
        let Some((old_key, _)) = self.open.as_mut() else { return Err(Error::Locked) };
        let old_key = std::mem::replace(old_key, key.clone());
        let old = (self.salt, self.index_key.replace(index_key_of(&key)));
        self.salt = salt;
        if let Err(e) = disk::write(self, disk::Seal::Fresh, None) {
            self.salt = old.0;
            self.index_key = old.1;
            if let Some(o) = self.open.as_mut() {
                o.0 = old_key;
            }
            self.reindex();
            return Err(e);
        }
        Ok(())
    }

    fn body(&self) -> Result<&Body, Error> {
        self.open.as_ref().map(|o| &o.1).ok_or(Error::Locked)
    }

    fn body_mut(&mut self) -> Result<&mut Body, Error> {
        self.open.as_mut().map(|o| &mut o.1).ok_or(Error::Locked)
    }

    pub fn search(&self, collection: Option<&str>, attributes: &BTreeMap<String, String>) -> Vec<(String, u64)> {
        let Some(key) = self.hash_key() else { return Vec::new() };
        let wanted: Vec<String> = attributes.iter().map(|(n, v)| hash(key, n, v)).collect();
        let mut found = Vec::new();
        for (name, shelf) in &self.index.collections {
            if collection.is_some_and(|c| c != name) {
                continue;
            }
            for (id, hashes) in &shelf.items {
                if wanted.iter().all(|w| hashes.contains(w)) {
                    found.push((name.clone(), *id));
                }
            }
        }
        found
    }

    pub fn item(&self, collection: &str, id: u64) -> Result<&Item, Error> {
        if !self.index.collections.get(collection).is_some_and(|s| s.items.contains_key(&id)) {
            return Err(Error::NoSuch);
        }
        self.body()?.items.get(collection).and_then(|c| c.get(&id)).ok_or(Error::NoSuch)
    }

    pub fn add_collection(&mut self, name: &str, label: &str) -> Result<(), Error> {
        self.body_mut()?.items.entry(name.into()).or_default();
        let t = now();
        self.index.collections.entry(name.into())
            .or_insert_with(|| Shelf { label: label.into(), created: t, modified: t, items: BTreeMap::new() });
        Ok(())
    }

    pub fn set_collection_label(&mut self, name: &str, label: &str) -> Result<(), Error> {
        self.body()?;
        let shelf = self.index.collections.get_mut(name).ok_or(Error::NoSuch)?;
        shelf.label = label.into();
        shelf.modified = now();
        Ok(())
    }

    pub fn remove_collection(&mut self, name: &str) -> Result<(), Error> {
        self.body_mut()?.items.remove(name);
        self.index.collections.remove(name).ok_or(Error::NoSuch)?;
        self.index.aliases.retain(|_, c| c != name);
        Ok(())
    }

    pub fn put(&mut self, collection: &str, mut item: Item, replace: bool) -> Result<u64, Error> {
        self.body()?;
        if !self.index.collections.contains_key(collection) {
            return Err(Error::NoSuch);
        }
        let t = now();
        let same = if replace {
            self.search(Some(collection), &item.attributes).into_iter()
                .find(|(c, id)| self.item(c, *id).is_ok_and(|i| i.attributes == item.attributes))
                .map(|(_, id)| id)
        } else {
            None
        };
        let body = self.body_mut()?;
        let shelf = body.items.entry(collection.into()).or_default();
        let id = same.unwrap_or_else(|| shelf.keys().next_back().map_or(1, |n| n + 1));
        item.created = shelf.get(&id).map_or(t, |old| old.created);
        item.modified = t;
        shelf.insert(id, item);
        self.reindex();
        Ok(id)
    }

    pub fn update(&mut self, collection: &str, id: u64, change: impl FnOnce(&mut Item)) -> Result<(), Error> {
        let item = self.body_mut()?.items.get_mut(collection).and_then(|c| c.get_mut(&id)).ok_or(Error::NoSuch)?;
        change(item);
        item.modified = now();
        self.reindex();
        Ok(())
    }

    pub fn remove(&mut self, collection: &str, id: u64) -> Result<(), Error> {
        self.body_mut()?.items.get_mut(collection).and_then(|c| c.remove(&id)).ok_or(Error::NoSuch)?;
        self.reindex();
        Ok(())
    }

    fn reindex(&mut self) {
        let Some(key) = self.hash_key().map(|k| Zeroizing::new(k.to_vec())) else { return };
        let Some((_, body)) = &self.open else { return };
        for (name, shelf) in self.index.collections.iter_mut() {
            shelf.items = body.items.get(name).into_iter().flatten()
                .map(|(id, item)| (*id, item.attributes.iter().map(|(n, v)| hash(&key, n, v)).collect()))
                .collect();
        }
    }

    pub fn save(&mut self) -> Result<(), Error> {
        disk::write(self, disk::Seal::Same, None)
    }

    fn sealed(&mut self) -> Result<Vec<u8>, Error> {
        self.reindex();
        let (key, body) = self.open.as_ref().ok_or(Error::Locked)?;
        let nonce = random::<NONCE_LEN>();
        let index = serde_json::to_vec(&self.index).map_err(|e| Error::Io(e.to_string()))?;
        let mut out = Vec::with_capacity(HEAD_LEN + 4 + index.len());
        out.extend_from_slice(MAGIC);
        out.push(VERSION);
        out.extend_from_slice(&self.salt);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&(index.len() as u32).to_le_bytes());
        out.extend_from_slice(&index);
        let plain = Zeroizing::new(serde_json::to_vec(body).map_err(|e| Error::Io(e.to_string()))?);
        let cipher = XChaCha20Poly1305::new(key.as_ref().into());
        let sealed = cipher.encrypt(XNonce::from_slice(&nonce), Payload { msg: &plain, aad: &out })
            .map_err(|_| Error::Io(t!("keyring-error-not-sealed").into()))?;
        out.extend_from_slice(&sealed);
        Ok(out)
    }

    fn proves(&self, bytes: &[u8]) -> Result<(), Error> {
        let (key, _) = self.open.as_ref().ok_or(Error::Locked)?;
        let p = parse(bytes)?;
        if p.version != VERSION || p.salt != self.salt {
            return Err(Error::Damaged);
        }
        open_body(key, &p).map(drop)
    }
}
