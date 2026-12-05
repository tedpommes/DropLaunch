//! Add-ons to download: the ones on DropLaunch's GitHub page, offered in Settings → Add-ons.
//!
//! The repo's addons/download/ folder holds packed add-ons (.dladdon) and addons.json, the list
//! of them. Each one in the list has its file's size and BLAKE3 hash and an Ed25519 signature made
//! with DropLaunch's release key, the key that signs updates (`examples/release.rs addons` writes
//! the list from the .dladdon files there). So putting another add-on there and signing the list
//! again is all it takes for every DropLaunch to offer it.
//!
//! DropLaunch reads the list only when you ask for it there. It shows only the ones signed with
//! the key, and a download that isn't exactly the signed file isn't used. Adding it then goes
//! through the add-on dialog like a dropped one: what it may do, asked first.

use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use crate::addons;
use crate::advanced::Link;
use crate::sync::Locked;
use crate::t;
use crate::updater;

/// The list's file name (next to the add-ons it lists).
pub const LIST_NAME: &str = "addons.json";
/// DropLaunch's own list (Settings › Advanced can point elsewhere, if the repo ever moves).
pub const DEFAULT_URL: &str = "https://raw.githubusercontent.com/tedpommes/DropLaunch/main/addons/download/addons.json";
/// Points at another list (testing).
const URL_ENV: &str = "DROPLAUNCH_ADDONS_URL";
/// Signatures are over this first, so one can't be taken for an update's (or anything else's).
const CONTEXT: &str = "DropLaunch add-on v1";
/// The list: at most this big, this many add-ons.
const MAX_LIST: u64 = 1024 * 1024;
const MAX_ENTRIES: usize = 200;
/// Where a download waits for its dialog, in the Add-ons folder (a dot folder: not an add-on,
/// and not "found" either).
const DOWNLOADS: &str = ".downloads";

/// One add-on in addons.json. What's shown comes from its addon.json; the signature covers the
/// id, version, file, size and hash, and the download's own addon.json has to say the same id
/// and version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    /// The DropLaunch it needs, like ">=2.1.1".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub droplaunch: Option<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    /// Its first page's icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The .dladdon, next to the list.
    pub file: String,
    pub size: u64,
    pub blake3: String,
    /// Ed25519 over `signed_message(..)`, hex.
    pub signature: String,
}

/// addons.json
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct List {
    #[serde(default)]
    pub addons: Vec<Entry>,
}

/// What a signature is made over.
pub fn signed_message(id: &str, version: &str, file: &str, size: u64, blake3: &str) -> Vec<u8> {
    format!("{CONTEXT}\n{id}\n{version}\n{file}\n{size}\n{}", blake3.to_ascii_lowercase()).into_bytes()
}

/// Signed with the key whose public half is `public_key`.
pub fn verify(entry: &Entry, public_key: &str) -> bool {
    use ed25519_dalek::{Signature, VerifyingKey};
    let Some(key) = updater::unhex::<32>(public_key).and_then(|k| VerifyingKey::from_bytes(&k).ok()) else { return false };
    let Some(signature) = updater::unhex::<64>(&entry.signature).map(|s| Signature::from_bytes(&s)) else { return false };
    key.verify_strict(&signed_message(&entry.id, &entry.version, &entry.file, entry.size, &entry.blake3), &signature).is_ok()
}

/// A file name that stays next to the list: letters, digits, dots, dashes and underscores,
/// ending in .dladdon.
pub fn valid_file(name: &str) -> bool {
    (9..=100).contains(&name.len())
        && !name.starts_with('.')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && name.to_ascii_lowercase().ends_with(&format!(".{}", addons::EXTENSION))
}

/// The list's address: yours from Settings › Advanced, else DropLaunch's own.
fn list_url() -> String {
    std::env::var(URL_ENV).ok().filter(|u| !u.trim().is_empty()).unwrap_or_else(|| Link::Addons.url())
}

/// `file` next to the list at `list`.
fn file_url(list: &str, file: &str) -> String {
    let base = list.split(['?', '#']).next().unwrap_or(list);
    match base.rfind('/') {
        Some(i) => format!("{}{file}", &base[..=i]),
        None => file.to_string(),
    }
}

fn agent() -> ureq::Agent {
    crate::http::agent(Duration::from_secs(10), Duration::from_secs(60))
}

/// The list as last read and checked (its address, the signed ones, how many weren't): a download
/// takes its add-on from here, not from what the window sends.
static KEPT: Mutex<Option<(String, Vec<Entry>, usize)>> = Mutex::new(None);

/// One add-on in the list, for Settings.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offered {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub permissions: Vec<String>,
    pub icon: Option<String>,
    pub size: u64,
    /// The version you have (also one you're making in a folder), if any.
    pub installed: Option<String>,
    /// Newer than the one you have.
    pub update: bool,
    /// Needs a newer DropLaunch: which.
    pub needs: Option<String>,
}

/// The list, read and checked.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub addons: Vec<Offered>,
    /// In the list but not signed with DropLaunch's key (or broken): left out.
    pub left_out: usize,
}

/// The signed ones in `list` (in its order, one per id); how many weren't.
fn checked(list: List, public_key: &str) -> (Vec<Entry>, usize) {
    let mut good: Vec<Entry> = Vec::new();
    let mut bad = 0;
    for entry in list.addons.into_iter().take(MAX_ENTRIES) {
        let fits = verify(&entry, public_key)
            && valid_file(&entry.file)
            && !entry.name.trim().is_empty()
            && !good.iter().any(|g| g.id == entry.id)
            && entry.size > 0
            && entry.size <= addons::MAX_DOWNLOAD;
        if fits {
            good.push(entry);
        } else {
            bad += 1;
        }
    }
    (good, bad)
}

/// What each one is to you: added, newer, or needing a newer DropLaunch.
fn offered(entries: &[Entry], installed: &[addons::Addon]) -> Vec<Offered> {
    entries
        .iter()
        .map(|e| {
            let there = installed.iter().find(|a| a.manifest.id == e.id && !a.manifest.version.is_empty()).map(|a| a.manifest.version.clone());
            let update = there.as_deref().is_some_and(|have| addons::worth_offering(&e.version, have));
            Offered {
                id: e.id.clone(),
                name: e.name.chars().take(60).collect(),
                version: e.version.chars().take(20).collect(),
                author: e.author.chars().take(60).collect(),
                description: e.description.chars().take(400).collect(),
                permissions: e.permissions.iter().take(20).cloned().collect(),
                icon: e.icon.clone().filter(|i| addons::ICONS.contains(&i.as_str())),
                size: e.size,
                installed: there,
                update,
                needs: addons::needs_newer(e.droplaunch.as_deref()),
            }
        })
        .collect()
}

/// The list: read again (`fresh`: Settings asked for it), or as last read with what you have
/// now (after adding one, or Settings opened again: no asking the internet).
pub fn fetch(data: &Path, fresh: bool) -> Result<Offer, String> {
    if !fresh {
        if let Some((_, entries, left_out)) = KEPT.locked().clone() {
            return Ok(Offer { addons: offered(&entries, &addons::list(data)), left_out });
        }
    }
    let url = list_url();
    let response = match agent().get(&url).call() {
        Ok(r) => r,
        // No list there (yet): nothing to download.
        Err(ureq::Error::Status(404, _)) => {
            *KEPT.locked() = Some((url, Vec::new(), 0));
            return Ok(Offer { addons: Vec::new(), left_out: 0 });
        }
        Err(e) => return Err(t!("addons.online.error.fetch", error = e)),
    };
    let mut text = String::new();
    response.into_reader().take(MAX_LIST).read_to_string(&mut text).map_err(|e| t!("addons.online.error.fetch", error = e))?;
    let list: List = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| t!("addons.online.error.list", error = e))?;
    let had = list.addons.len();
    let (entries, left_out) = checked(list, updater::PUBLIC_KEY);
    if entries.is_empty() && had > 0 {
        return Err(t!("addons.online.error.unsigned"));
    }
    let addons = offered(&entries, &addons::list(data));
    *KEPT.locked() = Some((url, entries, left_out));
    Ok(Offer { addons, left_out })
}

fn downloads(data: &Path) -> PathBuf {
    data.join(addons::FOLDER).join(DOWNLOADS)
}

/// Download one from the list as last read, check it's the signed file, and say what it is (for
/// the add-on dialog). The file waits in Add-ons\.downloads until `clear`.
pub fn download(data: &Path, id: &str) -> Result<addons::Inspected, String> {
    let (list, entry) = {
        let kept = KEPT.locked();
        let Some((list, entries, _)) = kept.as_ref() else { return Err(t!("addons.online.error.again")) };
        let Some(entry) = entries.iter().find(|e| e.id == id) else { return Err(t!("addons.online.error.again")) };
        (list.clone(), entry.clone())
    };
    if let Some(version) = addons::needs_newer(entry.droplaunch.as_deref()) {
        return Err(t!("addons.error.droplaunch", name = entry.name, version = version));
    }
    let dir = downloads(data);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| t!("addons.error.write", error = e))?;
    let path = dir.join(&entry.file);
    let part = dir.join(format!("{}.part", entry.file));
    let fetched = (|| {
        let response = agent().get(&file_url(&list, &entry.file)).call().map_err(|e| t!("addons.online.error.download", name = entry.name, error = e))?;
        let mut body = response.into_reader().take(entry.size + 1);
        let mut out = std::fs::File::create(&part).map_err(|e| t!("addons.error.write", error = e))?;
        let mut hasher = blake3::Hasher::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut done = 0u64;
        loop {
            let n = body.read(&mut buf).map_err(|e| t!("addons.online.error.download", name = entry.name, error = e))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            out.write_all(&buf[..n]).map_err(|e| t!("addons.error.write", error = e))?;
            done += n as u64;
        }
        out.flush().map_err(|e| t!("addons.error.write", error = e))?;
        if done != entry.size || !hasher.finalize().to_hex().as_str().eq_ignore_ascii_case(&entry.blake3) {
            return Err(t!("addons.online.error.mismatch", name = entry.name));
        }
        drop(out);
        std::fs::rename(&part, &path).map_err(|e| t!("addons.error.write", error = e))
    })();
    if let Err(e) = fetched {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(e);
    }
    let inspected = addons::inspect(data, &path).inspect_err(|_| {
        let _ = std::fs::remove_dir_all(&dir);
    })?;
    if inspected.manifest.id != entry.id || inspected.manifest.version != entry.version {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(t!("addons.online.error.mismatch", name = entry.name));
    }
    Ok(inspected)
}

/// The download is added (or wasn't wanted): it goes.
pub fn clear(data: &Path) {
    let _ = std::fs::remove_dir_all(downloads(data));
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn signed(key: &SigningKey, id: &str, version: &str, file: &str) -> Entry {
        let mut e = Entry {
            id: id.into(),
            name: format!("Name of {id}"),
            version: version.into(),
            author: "DropLaunch".into(),
            description: String::new(),
            droplaunch: None,
            permissions: vec!["server:read".into()],
            icon: Some("wrench".into()),
            file: file.into(),
            size: 1234,
            blake3: "ab".repeat(32),
            signature: String::new(),
        };
        e.signature = updater::hex(&key.sign(&signed_message(&e.id, &e.version, &e.file, e.size, &e.blake3)).to_bytes());
        e
    }

    #[test]
    fn only_signed_add_ons_are_offered() {
        let key = SigningKey::from_bytes(&[3u8; 32]);
        let public = updater::hex(key.verifying_key().as_bytes());
        let good = signed(&key, "my-addon", "1.0.0", "my-addon-1.0.0.dladdon");
        assert!(verify(&good, &public));
        // Anything signed changed, or another key: not offered.
        let mut changed = good.clone();
        changed.version = "1.0.1".into();
        let mut other_file = good.clone();
        other_file.file = "other.dladdon".into();
        let mut bigger = good.clone();
        bigger.size += 1;
        let stranger = signed(&SigningKey::from_bytes(&[4u8; 32]), "stranger", "1.0.0", "stranger.dladdon");
        let twice = good.clone();
        let outside = signed(&key, "outside", "1.0.0", "../outside.dladdon");
        let list = List { addons: vec![good.clone(), changed, other_file, bigger, stranger, twice, outside] };
        let (entries, left_out) = checked(list, &public);
        assert_eq!(entries, vec![good]);
        assert_eq!(left_out, 6);
    }

    #[test]
    fn files_stay_next_to_the_list() {
        assert!(valid_file("procgen-start-1.0.2.dladdon"));
        assert!(valid_file("My_Addon.DLADDON"));
        for bad in ["../x.dladdon", "a/b.dladdon", "a\\b.dladdon", ".hidden.dladdon", "x.zip", "x.dladdon?y", "https://x.com/a.dladdon", ""] {
            assert!(!valid_file(bad), "{bad}");
        }
        assert_eq!(file_url("https://raw.githubusercontent.com/o/r/main/addons/download/addons.json", "a.dladdon"), "https://raw.githubusercontent.com/o/r/main/addons/download/a.dladdon");
        assert_eq!(file_url("http://127.0.0.1:8080/x/addons.json?v=2", "a.dladdon"), "http://127.0.0.1:8080/x/a.dladdon");
    }

    /// The repo's list (addons/download, when it's there): every .dladdon there is in it, signed
    /// with DropLaunch's key, and each is its add-on folder as it is now (a change there without
    /// packing and signing again fails this).
    #[test]
    fn the_repos_list_is_signed_and_up_to_date() {
        let addons_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../addons");
        let folder = addons_dir.join("download");
        let Ok(text) = std::fs::read_to_string(folder.join(LIST_NAME)) else { return };
        let list: List = serde_json::from_str(&text).expect("addons.json reads");
        let mut files: Vec<String> = std::fs::read_dir(&folder)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.to_ascii_lowercase().ends_with(".dladdon"))
            .collect();
        files.sort();
        let mut listed: Vec<String> = list.addons.iter().map(|e| e.file.clone()).collect();
        listed.sort();
        assert_eq!(listed, files, "every .dladdon in addons/download is in addons.json: sign it again (examples/release.rs addons)");
        let (good, bad) = checked(list.clone(), updater::PUBLIC_KEY);
        assert_eq!(bad, 0, "addons.json is signed with DropLaunch's key");
        for e in &good {
            let file = folder.join(&e.file);
            let bytes = std::fs::read(&file).unwrap();
            assert_eq!(bytes.len() as u64, e.size, "{}: size", e.file);
            assert_eq!(blake3::hash(&bytes).to_hex().as_str(), e.blake3, "{}: hash (sign it again)", e.file);
            let m = addons::read_dladdon(&file).unwrap_or_else(|err| panic!("{}: {err}", e.file));
            assert_eq!((m.id.as_str(), m.version.as_str(), m.name.as_str()), (e.id.as_str(), e.version.as_str(), e.name.as_str()), "{}", e.file);
            // Its folder, when it's here: the same files with the same contents.
            let source = addons_dir.join(&e.id);
            if !source.is_dir() {
                continue;
            }
            let mut zip = zip::ZipArchive::new(std::fs::File::open(&file).unwrap()).unwrap();
            let mut packed = std::collections::BTreeMap::new();
            for i in 0..zip.len() {
                let mut entry = zip.by_index(i).unwrap();
                if entry.is_dir() {
                    continue;
                }
                let mut data = Vec::new();
                entry.read_to_end(&mut data).unwrap();
                packed.insert(entry.name().to_string(), data);
            }
            let mut here = std::collections::BTreeMap::new();
            let mut todo = vec![source.clone()];
            while let Some(dir) = todo.pop() {
                for item in std::fs::read_dir(&dir).unwrap().flatten() {
                    let path = item.path();
                    let name = item.file_name().to_string_lossy().into_owned();
                    if name.starts_with('.') || name.to_ascii_lowercase().ends_with(".dladdon") {
                        continue;
                    }
                    if path.is_dir() {
                        todo.push(path);
                    } else {
                        let relative = path.strip_prefix(&source).unwrap().to_string_lossy().replace('\\', "/");
                        here.insert(relative, std::fs::read(&path).unwrap());
                    }
                }
            }
            let names = |m: &std::collections::BTreeMap<String, Vec<u8>>| m.keys().cloned().collect::<Vec<_>>();
            assert_eq!(names(&packed), names(&here), "{}: the files in addons/{} (pack and sign it again)", e.file, e.id);
            for (name, data) in &here {
                assert!(packed.get(name) == Some(data), "{}: {name} changed in addons/{} since it was packed (raise its version, pack and sign again)", e.file, e.id);
            }
        }
    }

    #[test]
    fn each_one_says_what_it_is_to_you() {
        let key = SigningKey::from_bytes(&[3u8; 32]);
        let mut later = signed(&key, "later", "1.0.0", "later.dladdon");
        later.droplaunch = Some(">=99.0.0".into());
        let entries = [signed(&key, "fresh", "1.0.0", "fresh.dladdon"), signed(&key, "older-here", "1.2.0", "o.dladdon"), signed(&key, "same-here", "1.0.0", "s.dladdon"), later];
        let offered = offered(&entries, &[]);
        assert!(offered.iter().all(|o| o.installed.is_none() && !o.update));
        assert_eq!(offered[3].needs.as_deref(), Some("99.0.0"));
        assert_eq!(offered[0].needs, None);
    }
}
