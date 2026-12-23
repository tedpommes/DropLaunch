//! The map list: every .map in the Maps folder (subfolders included), maps started from other
//! folders, and turning dropped files (.map, .zip with maps, folders) into maps.

use crate::t;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::startfile::{self, Target};

const MAX_DEPTH: usize = 8;
const MAX_MAPS: usize = 5000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapEntry {
    pub path: String,
    pub name: String,
    /// Subfolder inside the Maps folder ("" for the top level), or the full folder for maps elsewhere.
    pub folder: String,
    pub size: u64,
    pub modified: i64,
    /// Its start files in the server folder (normal, prefab test mode), once made.
    pub start_file: Option<String>,
    pub prefab_file: Option<String>,
    /// Outside the Maps folder (dropped from somewhere else).
    pub outside: bool,
    /// History entries: when it was last started (seconds since 1970, 0 if unknown).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started: Option<i64>,
}

pub fn is_map(path: &Path) -> bool {
    has_ext(path, "map")
}

fn has_ext(path: &Path, ext: &str) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// The maps' start files in a server folder (normal, prefab test mode), read once for the whole
/// list instead of looking for two files per map.
#[derive(Default)]
pub struct StartFiles(HashMap<String, (Option<String>, Option<String>)>);

impl StartFiles {
    pub fn read(server_dir: &Path) -> Self {
        let mut found: HashMap<String, (Option<String>, Option<String>)> = HashMap::new();
        for sf in startfile::list(server_dir) {
            let Some(map) = sf.map.clone() else { continue };
            // Only a map's own files (`start_<map>.bat`, `..._prefab.bat`): two maps can share a name.
            let target = Target::Map(map.clone());
            let slot = found.entry(path_key(&map)).or_default();
            if startfile::same_path(&sf.path, &startfile::path_for(server_dir, &target, false)) {
                slot.0 = Some(sf.path.display().to_string());
            } else if startfile::same_path(&sf.path, &startfile::path_for(server_dir, &target, true)) {
                slot.1 = Some(sf.path.display().to_string());
            }
        }
        Self(found)
    }

    fn of(&self, map: &Path) -> (Option<String>, Option<String>) {
        self.0.get(&path_key(map)).cloned().unwrap_or_default()
    }
}

/// A map path as a lookup key (Windows paths don't care about case).
fn path_key(path: &Path) -> String {
    let text = startfile::normalize(path).to_string_lossy().into_owned();
    if cfg!(windows) {
        text.to_lowercase()
    } else {
        text
    }
}

pub fn entry(path: &Path, maps_dir: &Path, start_files: &StartFiles) -> Option<MapEntry> {
    let meta = std::fs::metadata(path).ok().filter(|m| m.is_file())?;
    let outside = !startfile::is_inside(path, maps_dir);
    let parent = path.parent().unwrap_or(Path::new(""));
    let folder = if outside {
        parent.display().to_string()
    } else {
        parent.strip_prefix(maps_dir).map(|p| p.display().to_string()).unwrap_or_default()
    };
    let (start_file, prefab_file) = start_files.of(path);
    Some(MapEntry {
        path: path.display().to_string(),
        name: startfile::map_title(path),
        folder,
        size: meta.len(),
        modified: meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64),
        start_file,
        prefab_file,
        outside,
        started: None,
    })
}

/// Every .map below `maps_dir`, newest first.
pub fn scan(maps_dir: &Path, start_files: &StartFiles) -> Vec<MapEntry> {
    let mut found = Vec::new();
    walk(maps_dir, 0, &mut found);
    let mut maps: Vec<MapEntry> = found.iter().filter_map(|p| entry(p, maps_dir, start_files)).collect();
    maps.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.name.cmp(&b.name)));
    maps
}

/// Every .map below `dir` (the same folders the list shows).
pub fn find(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    walk(dir, 0, &mut found);
    found
}

fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if out.len() >= MAX_MAPS {
            return;
        }
        let path = entry.path();
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            let hidden = path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with('.'));
            if depth < MAX_DEPTH && !hidden {
                walk(&path, depth + 1, out);
            }
        } else if is_map(&path) {
            out.push(path);
        }
    }
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    /// Maps ready to start, in drop order.
    pub maps: Vec<String>,
    pub problems: Vec<String>,
    /// Zips unpacked next to what an earlier one left, since that isn't the same (any more).
    pub notes: Vec<String>,
    /// Where each .zip's files are.
    #[serde(skip)]
    pub zip_folders: Vec<(PathBuf, PathBuf)>,
    /// Other files a .zip held, unpacked next to its maps: .json files (kits, language files:
    /// the UI hands them on) ...
    pub files: Vec<String>,
    /// ... and start files (their settings go into the map's own start files).
    pub start_files: Vec<String>,
    /// Start files a .zip held that aren't a map's (a procedural map's, or the only thing in it):
    /// the zip, the file's name and its text. They're kept like start files dropped on DropLaunch...
    #[serde(skip)]
    pub scripts: Vec<(PathBuf, String, String)>,
    /// ... and this is what became of them.
    pub kept_start_files: Vec<startfile::Kept>,
}

/// Dropped files: .map files are used where they are (like v1, so a re-export is picked up on
/// the next start), maps inside a .zip are unpacked into `Maps/<zip name>/` (never over a map
/// that's there and isn't the same), folders are searched.
pub fn import(paths: &[PathBuf], maps_dir: &Path) -> Imported {
    let mut out = Imported::default();
    for path in paths {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string());
        if path.is_dir() {
            let mut found = Vec::new();
            walk(path, 0, &mut found);
            if found.is_empty() {
                out.problems.push(t!("maps.import.noMaps", name));
            }
            found.sort();
            out.maps.extend(found.iter().map(|p| p.display().to_string()));
        } else if is_map(path) {
            if path.is_file() {
                out.maps.push(path.display().to_string());
            } else {
                out.problems.push(t!("maps.import.notFound", name));
            }
        } else if has_ext(path, "zip") {
            match unzip_maps(path, maps_dir) {
                Ok(z) if z.maps.is_empty() && z.files.is_empty() && z.scripts.is_empty() => out.problems.push(t!("maps.import.emptyZip", name)),
                Ok(z) => {
                    let base = zip_folder(maps_dir, path);
                    if z.dir != base {
                        let shown = |dir: &Path| dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        out.notes.push(t!("maps.import.beside", name, folder = shown(&base), beside = shown(&z.dir)));
                    }
                    out.zip_folders.push((path.clone(), z.dir));
                    out.maps.extend(z.maps.iter().map(|p| p.display().to_string()));
                    out.files.extend(z.files.iter().map(|p| p.display().to_string()));
                    out.start_files.extend(z.start_files.iter().map(|p| p.display().to_string()));
                    out.scripts.extend(z.scripts.into_iter().map(|(file, text)| (path.clone(), file, text)));
                }
                Err(e) => out.problems.push(format!("{name}: {e:#}")),
            }
        } else {
            out.problems.push(t!("maps.import.notMap", name));
        }
    }
    out
}

/// What a .zip held, unpacked into `dir`.
#[derive(Default)]
struct Unzipped {
    /// `Maps/<zip name>/`, or `Maps/<zip name> (2)/` when that one has something else in it.
    dir: PathBuf,
    maps: Vec<PathBuf>,
    /// .json files (a kit, a language file).
    files: Vec<PathBuf>,
    /// Start files (.bat / .sh that run RustDedicated) for its maps, unpacked next to them.
    start_files: Vec<PathBuf>,
    /// Other start files (a procedural map's, or any when it holds no map): name and text.
    scripts: Vec<(String, String)>,
}

/// Small files besides maps are taken along (bigger ones aren't settings or texts).
const MAX_JSON: u64 = 4 * 1024 * 1024;
const MAX_SCRIPT: u64 = 256 * 1024;
/// A map bigger than this isn't one (the biggest real ones are a few hundred MB): a .zip that
/// holds one is refused before anything is unpacked (a few MB of zip can unpack to many GB).
const MAX_MAP: u64 = 2 * 1024 * 1024 * 1024;
/// More maps and settings files than a .zip of maps holds, and more start files.
const MAX_FILES: usize = 1000;
const MAX_START_FILES: usize = 100;
/// Room left on the drive after unpacking (the server files and settings live there too).
const KEEP_FREE: u64 = 256 * 1024 * 1024;

/// Where a .zip's files go: `Maps/<zip name>/`. A name Windows can't keep as a folder name (only
/// dots, or ending in dots or spaces) is cleaned up first: "...zip" mustn't mean the folder above.
pub fn zip_folder(maps_dir: &Path, zip_path: &Path) -> PathBuf {
    let stem = zip_path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let name = stem.trim().trim_end_matches(['.', ' ']);
    maps_dir.join(if name.is_empty() { "zip" } else { name })
}

fn unzip_maps(zip_path: &Path, maps_dir: &Path) -> anyhow::Result<Unzipped> {
    // (The drive's free space: the maps folder may not be there yet.)
    let free = maps_dir.ancestors().find(|p| p.is_dir()).and_then(crate::platform::free_space);
    unzip_within(zip_path, maps_dir, MAX_MAP, free)
}

/// A file in a .zip that's taken along.
struct Wanted {
    index: usize,
    /// Its path in the zip (nothing that leads out of a folder).
    inner: PathBuf,
    size: u64,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Map,
    Json,
    Script,
}

/// The files of a .zip that are taken along, from its own list (nothing unpacked yet). A map too
/// big to be one, or far too many files: none of them.
fn wanted_files(zip: &mut zip::ZipArchive<File>, max_map: u64) -> anyhow::Result<Vec<Wanted>> {
    let mut wanted = Vec::new();
    for index in 0..zip.len() {
        let entry = zip.by_index_raw(index)?;
        let Some(inner) = entry.enclosed_name() else { continue };
        if entry.is_dir() || inner.file_name().is_none() {
            continue;
        }
        let size = entry.size();
        let kind = if is_map(&inner) {
            if size > max_map {
                anyhow::bail!(t!("maps.import.mapTooBig", file = shown_name(&inner), size = size_text(size), limit = size_text(max_map)));
            }
            Kind::Map
        } else if has_ext(&inner, "json") && size <= MAX_JSON {
            Kind::Json
        } else if (has_ext(&inner, "bat") || has_ext(&inner, "sh")) && size <= MAX_SCRIPT {
            Kind::Script
        } else {
            continue;
        };
        if wanted.len() == MAX_FILES {
            anyhow::bail!(t!("maps.import.tooMany", n = MAX_FILES));
        }
        wanted.push(Wanted { index, inner, size, kind });
    }
    Ok(wanted)
}

fn shown_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Where the files go in the zip's folder: right in it. When two have the same name (two versions
/// of a map in folders of their own), they keep the zip's folders, without the ones they all share.
fn places(wanted: &[Wanted]) -> Vec<PathBuf> {
    let mut names = HashSet::new();
    if wanted.iter().all(|w| names.insert(shown_name(&w.inner).to_lowercase())) {
        return wanted.iter().map(|w| PathBuf::from(shown_name(&w.inner))).collect();
    }
    let mut paths: Vec<&Path> = wanted.iter().map(|w| w.inner.as_path()).collect();
    loop {
        let first = paths[0].components().next();
        let shared = paths.iter().all(|p| p.components().count() > 1 && p.components().next() == first);
        if !shared {
            return paths.into_iter().map(Path::to_path_buf).collect();
        }
        for path in &mut paths {
            let mut rest = path.components();
            rest.next();
            *path = rest.as_path();
        }
    }
}

/// `from` holds exactly what's in `file`.
fn same_contents(mut from: impl Read, file: &Path) -> bool {
    const PIECE: u64 = 256 * 1024;
    let Ok(mut there) = File::open(file) else { return false };
    let (mut a, mut b) = (Vec::new(), Vec::new());
    loop {
        a.clear();
        b.clear();
        if from.by_ref().take(PIECE).read_to_end(&mut a).is_err() || there.by_ref().take(PIECE).read_to_end(&mut b).is_err() || a != b {
            return false;
        }
        if a.is_empty() {
            return true;
        }
    }
}

fn unzip_within(zip_path: &Path, maps_dir: &Path, max_map: u64, free: Option<u64>) -> anyhow::Result<Unzipped> {
    let mut zip = zip::ZipArchive::new(File::open(zip_path)?)?;
    let wanted = wanted_files(&mut zip, max_map)?;
    let places = places(&wanted);
    let lied = |w: &Wanted| t!("maps.import.zipLied", file = shown_name(&w.inner));

    // Start files for a Rust server (other scripts are left): read, not written yet.
    let mut scripts: Vec<(&Path, String)> = Vec::new();
    for (w, place) in wanted.iter().zip(&places).filter(|(w, _)| w.kind == Kind::Script) {
        let mut bytes = Vec::new();
        match crate::archive::copy_limited(&mut zip.by_index(w.index)?, &mut bytes, MAX_SCRIPT) {
            Ok(Some(_)) => {}
            Ok(None) => anyhow::bail!(lied(w)),
            Err(_) => continue,
        }
        let Some(text) = String::from_utf8(bytes).ok().filter(|text| text.contains("RustDedicated")) else { continue };
        if scripts.len() == MAX_START_FILES {
            anyhow::bail!(t!("maps.import.tooMany", n = MAX_START_FILES));
        }
        scripts.push((place, text));
    }
    // A map's start file goes next to it (its settings go into the map's start files); a
    // procedural map's, or one in a .zip without maps, is kept like one dropped on DropLaunch.
    let has_maps = wanted.iter().any(|w| w.kind == Kind::Map);
    let (for_maps, others): (Vec<_>, Vec<_>) = scripts.into_iter().partition(|(_, text)| has_maps && !startfile::makes_its_own_map(text));
    let mut out = Unzipped {
        scripts: others.into_iter().filter(|(_, text)| startfile::use_of(text).is_some()).map(|(place, text)| (shown_name(place), text)).collect(),
        ..Default::default()
    };

    // The folder: the zip's own, unless something in it isn't what this zip holds (a map edited
    // since, or another version): that stays, and this one goes next to it.
    let files: Vec<(&Wanted, &PathBuf)> = wanted.iter().zip(&places).filter(|(w, _)| w.kind != Kind::Script).collect();
    let base = zip_folder(maps_dir, zip_path);
    let mut number = 1;
    let mut there: HashSet<PathBuf> = HashSet::new();
    out.dir = loop {
        let dir = if number == 1 { base.clone() } else { base.with_file_name(format!("{} ({number})", shown_name(&base))) };
        there.clear();
        let mut fits = true;
        for (w, place) in &files {
            let dest = dir.join(place);
            let Ok(meta) = std::fs::symlink_metadata(&dest) else { continue };
            if meta.len() != w.size || !same_contents(zip.by_index(w.index)?, &dest) {
                fits = false;
                break;
            }
            there.insert(dest);
        }
        for (place, text) in &for_maps {
            let dest = dir.join(place);
            if fits && std::fs::symlink_metadata(&dest).is_ok() {
                fits = std::fs::read(&dest).is_ok_and(|bytes| bytes == text.as_bytes());
                there.insert(dest);
            }
        }
        if fits {
            break dir;
        }
        number += 1;
    };

    // More than the drive has room for: nothing is unpacked.
    let need = files.iter().filter(|(_, place)| !there.contains(&out.dir.join(place))).fold(0u64, |sum, (w, _)| sum.saturating_add(w.size));
    if let Some(free) = free.filter(|free| need.saturating_add(KEEP_FREE) > *free) {
        anyhow::bail!(t!("maps.import.zipNoRoom", need = size_text(need), free = size_text(free)));
    }
    for (w, place) in files {
        let dest = out.dir.join(place);
        if !there.contains(&dest) {
            std::fs::create_dir_all(dest.parent().unwrap_or(&out.dir))?;
            // Under its own name once it's whole, and no more than the zip says it holds.
            let part = dest.with_file_name(format!("{}.part", shown_name(place)));
            let copied = zip.by_index(w.index).map_err(std::io::Error::from).and_then(|mut entry| crate::archive::copy_limited(&mut entry, &mut File::create(&part)?, w.size));
            let done = match copied {
                Ok(Some(_)) => std::fs::rename(&part, &dest).map_err(anyhow::Error::from),
                Ok(None) => Err(anyhow::anyhow!(lied(w))),
                Err(e) => Err(e.into()),
            };
            if let Err(problem) = done {
                let _ = std::fs::remove_file(&part);
                return Err(problem);
            }
        }
        if w.kind == Kind::Map {
            out.maps.push(dest);
        } else {
            out.files.push(dest);
        }
    }
    for (place, text) in for_maps {
        let dest = out.dir.join(place);
        if !there.contains(&dest) {
            std::fs::create_dir_all(dest.parent().unwrap_or(&out.dir))?;
            std::fs::write(&dest, text)?;
        }
        out.start_files.push(dest);
    }
    Ok(out)
}

/// A size as the import's messages show it.
fn size_text(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else {
        format!("{:.0} MB", mb.max(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("droplaunch-maps-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_zips_folder_stays_inside_the_maps_folder() {
        let maps = Path::new(r"C:\Maps");
        assert_eq!(zip_folder(maps, Path::new(r"D:\Downloads\Island v2.zip")), maps.join("Island v2"));
        assert_eq!(zip_folder(maps, Path::new(r"D:\Downloads\a.b.zip")), maps.join("a.b"));
        assert_eq!(zip_folder(maps, Path::new(r"D:\Downloads\ Island. .zip")), maps.join("Island"));
        for odd in ["...zip", "..zip", " .zip"] {
            assert_eq!(zip_folder(maps, &Path::new(r"D:\Downloads").join(odd)), maps.join("zip"), "{odd}");
        }
    }

    #[test]
    fn scans_subfolders_and_skips_other_files() {
        let base = temp_dir("scan");
        let maps = base.join("Maps");
        std::fs::create_dir_all(maps.join("Tests").join("Old")).unwrap();
        std::fs::create_dir_all(maps.join(".git")).unwrap();
        std::fs::write(maps.join("top.map"), b"a").unwrap();
        std::fs::write(maps.join("Tests").join("Old").join("deep.MAP"), b"bb").unwrap();
        std::fs::write(maps.join("notes.txt"), b"x").unwrap();
        std::fs::write(maps.join(".git").join("hidden.map"), b"x").unwrap();
        let found = scan(&maps, &StartFiles::read(&base.join("Server_Files")));
        let mut names: Vec<_> = found.iter().map(|m| (m.name.as_str(), m.folder.as_str())).collect();
        names.sort();
        let deep = Path::new("Tests").join("Old").display().to_string();
        assert_eq!(names, vec![("deep", deep.as_str()), ("top", "")]);
        assert!(found.iter().all(|m| !m.outside && m.start_file.is_none()));
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn start_files_belong_to_their_own_map() {
        let base = temp_dir("starts");
        let maps = base.join("Maps");
        let server = base.join("Server_Files");
        std::fs::create_dir_all(maps.join("Old")).unwrap();
        std::fs::create_dir_all(&server).unwrap();
        std::fs::write(maps.join("Race.map"), b"new").unwrap();
        std::fs::write(maps.join("Old").join("Race.map"), b"old").unwrap();
        let layout = startfile::Layout { base: &base, server_dir: &server, steamcmd_dir: &base.join("SteamCMD") };
        startfile::ensure(&layout, &Target::Map(maps.join("Race.map")), false, None).unwrap();
        let found = scan(&maps, &StartFiles::read(&server));
        let race = found.iter().find(|m| m.folder.is_empty()).unwrap();
        assert!(race.start_file.is_some() && race.prefab_file.is_some(), "{race:?}");
        // The same name in another folder: not its files.
        let old = found.iter().find(|m| m.folder == "Old").unwrap();
        assert!(old.start_file.is_none() && old.prefab_file.is_none());
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn imports_maps_from_zips_and_folders() {
        let base = temp_dir("import");
        let maps = base.join("Maps");
        let zip_path = base.join("Cool Map v3.zip");
        {
            let mut zip = zip::ZipWriter::new(File::create(&zip_path).unwrap());
            let opts = zip::write::SimpleFileOptions::default();
            zip.start_file("Cool Map v3/cool.map", opts).unwrap();
            zip.write_all(b"MAP").unwrap();
            zip.start_file("Cool Map v3/readme.txt", opts).unwrap();
            zip.write_all(b"hi").unwrap();
            zip.start_file("Cool Map v3/Nederlands.json", opts).unwrap();
            zip.write_all(b"{}").unwrap();
            zip.start_file("Cool Map v3/start_cool.bat", opts).unwrap();
            zip.write_all(b"RustDedicated.exe -batchmode +server.maxplayers 50").unwrap();
            zip.start_file("Cool Map v3/install.bat", opts).unwrap();
            zip.write_all(b"del *.*").unwrap();
            zip.start_file("Cool Map v3/procgen.bat", opts).unwrap();
            zip.write_all(b"RustDedicated.exe -batchmode +server.seed 5 +server.worldsize 3500").unwrap();
            zip.finish().unwrap();
        }
        // Only a start file: kept like one dropped on DropLaunch.
        let only = base.join("Only start.zip");
        {
            let mut zip = zip::ZipWriter::new(File::create(&only).unwrap());
            let opts = zip::write::SimpleFileOptions::default();
            zip.start_file("start.bat", opts).unwrap();
            zip.write_all(b"RustDedicated.exe +server.levelurl \"https://x/y.map\" +server.maxplayers 5").unwrap();
            zip.finish().unwrap();
        }
        let loose = base.join("loose.map");
        std::fs::write(&loose, b"m").unwrap();
        let result = import(&[zip_path.clone(), loose.clone(), base.join("other.txt"), only.clone()], &maps);
        assert_eq!(result.maps.len(), 2, "{result:?}");
        assert!(maps.join("Cool Map v3").join("cool.map").is_file());
        assert_eq!(result.maps[1], loose.display().to_string());
        // What else it held: the .json for the UI, the server's start file next to the map.
        assert_eq!(result.files, vec![maps.join("Cool Map v3").join("Nederlands.json").display().to_string()]);
        assert_eq!(result.start_files, vec![maps.join("Cool Map v3").join("start_cool.bat").display().to_string()]);
        assert!(!maps.join("Cool Map v3").join("install.bat").exists() && !maps.join("Cool Map v3").join("readme.txt").exists());
        // A procedural map's start file isn't the map's: kept (not unpacked), like the only file of a zip.
        let scripts: Vec<(&Path, &str)> = result.scripts.iter().map(|(zip, name, _)| (zip.as_path(), name.as_str())).collect();
        assert_eq!(scripts, vec![(zip_path.as_path(), "procgen.bat"), (only.as_path(), "start.bat")]);
        assert!(!maps.join("Cool Map v3").join("procgen.bat").exists());
        assert_eq!(result.problems.len(), 1, "{result:?}");
        let _ = std::fs::remove_dir_all(base);
    }

    fn zip_of(path: &Path, files: &[(&str, &[u8])]) {
        let mut zip = zip::ZipWriter::new(File::create(path).unwrap());
        for (name, data) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
    }

    /// Fourth sweep, D2: the same zip again used to write over a map edited since.
    #[test]
    fn a_zip_never_writes_over_a_map_that_changed() {
        let base = temp_dir("again");
        let maps = base.join("Maps");
        let zip_path = base.join("Rally.zip");
        let start = b"RustDedicated.exe -batchmode +server.maxplayers 50".as_slice();
        zip_of(&zip_path, &[("Rally.map", b"first"), ("start.bat", start)]);
        let first = import(std::slice::from_ref(&zip_path), &maps);
        let map = maps.join("Rally").join("Rally.map");
        assert_eq!((first.maps, first.notes.len()), (vec![map.display().to_string()], 0));

        // The same again: the one that's there, nothing new.
        let again = import(std::slice::from_ref(&zip_path), &maps);
        assert_eq!((again.maps, again.notes.len()), (vec![map.display().to_string()], 0));
        assert_eq!(find(&maps).len(), 1);

        // Edited in between (the same size, too): it stays, the zip's goes next to it, once.
        for edited in ["three evenings of edits", "FIRST"] {
            std::fs::write(&map, edited).unwrap();
            let beside = maps.join("Rally (2)").join("Rally.map");
            for _ in 0..2 {
                let r = import(std::slice::from_ref(&zip_path), &maps);
                assert_eq!(r.maps, [beside.display().to_string()]);
                assert_eq!(r.start_files, [maps.join("Rally (2)").join("start.bat").display().to_string()]);
                assert!(r.notes.len() == 1 && r.notes[0].contains("Rally (2)") && r.problems.is_empty(), "{r:?}");
                assert_eq!(r.zip_folders, [(zip_path.clone(), maps.join("Rally (2)"))]);
            }
            assert_eq!(std::fs::read_to_string(&map).unwrap(), edited);
            assert_eq!(std::fs::read_to_string(&beside).unwrap(), "first");
            assert_eq!(find(&maps).len(), 2);
        }
        // Another version under the same name: a third one.
        zip_of(&zip_path, &[("Rally.map", b"second"), ("start.bat", start)]);
        assert_eq!(import(&[zip_path], &maps).maps, [maps.join("Rally (3)").join("Rally.map").display().to_string()]);
        let _ = std::fs::remove_dir_all(base);
    }

    /// Fourth sweep, L2: two maps with one name keep their folders, each with its start file.
    #[test]
    fn two_maps_with_one_name_are_both_there() {
        let base = temp_dir("two");
        let maps = base.join("Maps");
        let zip_path = base.join("Two.zip");
        zip_of(&zip_path, &[("Pack/small/Arena.map", b"small"), ("Pack/small/start.bat", b"RustDedicated.exe +decay.scale 0"), ("Pack/big/arena.map", b"the big one"), ("Pack/kit.json", b"{}")]);
        let r = import(&[zip_path], &maps);
        let dir = maps.join("Two");
        assert_eq!(r.maps, [dir.join("small").join("Arena.map").display().to_string(), dir.join("big").join("arena.map").display().to_string()]);
        assert_eq!(std::fs::read_to_string(dir.join("small").join("Arena.map")).unwrap(), "small");
        assert_eq!(std::fs::read_to_string(dir.join("big").join("arena.map")).unwrap(), "the big one");
        assert_eq!(r.start_files, [dir.join("small").join("start.bat").display().to_string()]);
        assert!(dir.join("kit.json").is_file() && r.problems.is_empty() && r.notes.is_empty(), "{r:?}");
        let _ = std::fs::remove_dir_all(base);
    }

    /// Fourth sweep, X3: a start file is read up to its limit, whatever the zip says its size is.
    #[test]
    fn a_start_file_that_lies_about_its_size_is_stopped() {
        let base = temp_dir("long-script");
        let maps = base.join("Maps");
        let zip_path = base.join("Island.zip");
        let mut script = b"RustDedicated.exe +server.maxplayers 50 rem ".to_vec();
        script.resize(MAX_SCRIPT as usize * 4, b'x');
        zip_of(&zip_path, &[("Island.map", b"map"), ("start.bat", &script)]);
        // As it is: too big to be a start file, so it's left.
        let r = unzip_within(&zip_path, &maps, MAX_MAP, None).unwrap();
        assert_eq!((r.maps.len(), r.start_files.len()), (1, 0));
        // Saying it has 100 bytes.
        let mut bytes = std::fs::read(&zip_path).unwrap();
        let central = bytes.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
        bytes[central + 24..central + 28].copy_from_slice(&100u32.to_le_bytes());
        std::fs::write(&zip_path, &bytes).unwrap();
        let _ = std::fs::remove_dir_all(&maps);
        let refused = unzip_within(&zip_path, &maps, MAX_MAP, None).err().expect("refused").to_string();
        assert!(refused.contains("start.bat"), "{refused}");
        assert!(!maps.exists(), "nothing unpacked");
        // Far too many files.
        let names: Vec<String> = (0..=MAX_FILES).map(|i| format!("{i}.json")).collect();
        zip_of(&zip_path, &names.iter().map(|n| (n.as_str(), b"{}".as_slice())).collect::<Vec<_>>());
        assert!(unzip_within(&zip_path, &maps, MAX_MAP, None).is_err() && !maps.exists());
        let _ = std::fs::remove_dir_all(base);
    }

    /// A map too big to be one, or a zip that needs more room than the drive has: nothing is
    /// unpacked. One that unpacks to more than it says it holds is stopped there.
    #[test]
    fn zips_that_hold_too_much_are_refused() {
        let base = temp_dir("bomb");
        let maps = base.join("Maps");
        let zip_path = base.join("pack.zip");
        {
            let mut zip = zip::ZipWriter::new(File::create(&zip_path).unwrap());
            let opts = zip::write::SimpleFileOptions::default();
            zip.start_file("small.map", opts).unwrap();
            zip.write_all(&[1; 100]).unwrap();
            zip.start_file("big.map", opts).unwrap();
            zip.write_all(&[0; 64 * 1024]).unwrap();
            zip.finish().unwrap();
        }
        let refused = unzip_within(&zip_path, &maps, 32 * 1024, None).err().expect("refused").to_string();
        assert!(refused.contains("big.map"), "{refused}");
        assert!(!maps.exists(), "nothing unpacked");
        let refused = unzip_within(&zip_path, &maps, MAX_MAP, Some(KEEP_FREE + 1000)).err().expect("refused").to_string();
        assert!(refused.contains("free"), "{refused}");
        assert!(!maps.exists(), "nothing unpacked");
        assert_eq!(unzip_within(&zip_path, &maps, MAX_MAP, Some(KEEP_FREE + 100_000)).unwrap().maps.len(), 2);

        // The zip's list says big.map holds 1000 bytes; it unpacks to 64 KB.
        let mut bytes = std::fs::read(&zip_path).unwrap();
        let central = bytes.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
        let name_at = bytes[central..].windows(7).position(|w| w == b"big.map").unwrap() + central;
        assert_eq!(name_at - central, 46, "the name follows the central header");
        bytes[central + 24..central + 28].copy_from_slice(&1000u32.to_le_bytes());
        let lying = base.join("lying.zip");
        std::fs::write(&lying, &bytes).unwrap();
        let _ = std::fs::remove_dir_all(&maps);
        let lied = unzip_within(&lying, &maps, MAX_MAP, None).err().expect("refused").to_string();
        assert!(lied.contains("big.map"), "{lied}");
        let unpacked = maps.join("lying").join("big.map");
        assert!(!unpacked.exists() && !unpacked.with_file_name("big.map.part").exists());
        let _ = std::fs::remove_dir_all(base);
    }
}
