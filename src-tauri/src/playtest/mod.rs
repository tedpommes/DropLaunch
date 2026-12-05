//! The playtest kit: testers type `/bug <what's wrong>` in Rust's chat, and the report shows up
//! on DropLaunch's map of the server, live, where they stood and looked.
//!
//! A small Carbon/Oxide plugin (DropLaunchPlaytest.cs, put in the server's plugins folder while
//! the kit is on) prints each report to the server's log as `DLBUG1 <key> {json}`, which the
//! server manager hands over. The key is new at every start and only in the server's folder
//! (`<carbon|oxide>/data/DropLaunch/key.json`), so a chat line can't pass for a report. Over RCON the plugin also tells where everyone is (`droplaunch.players`),
//! teleports the host to a report (`droplaunch.tp`) and thanks the tester (`droplaunch.tell`);
//! those commands only work from the server's console and RCON, not for players.
//!
//! Reports are kept per map in the data folder (Playtest/<map>.json), across versions of the
//! map: "RaceTrack_v19.map" and "RaceTrack_v20.map" share one list.

pub mod mapview;

use crate::t;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

use crate::config::ConfigStore;
use crate::mods::{self, Framework};
use crate::server::{Phase, PlaytestServer, ServerManager};
use crate::sync::Locked;

const PLUGIN_FILE: &str = "DropLaunchPlaytest.cs";
const PLUGIN: &str = include_str!("DropLaunchPlaytest.cs");
const MARKER: &str = "DLBUG1 ";
/// The key for the plugin's lines, in its data folder (next to the whitelist).
const KEY_FILE: &str = "key.json";
const TICK: Duration = Duration::from_millis(500);
/// How often the plugin is asked where the testers are.
const PLAYERS_EVERY: Duration = Duration::from_secs(2);
/// A plugin that hasn't answered this long after the server got ready didn't load (a compile
/// error, or the framework isn't running).
const LOAD_GRACE: Duration = Duration::from_secs(90);
const MAX_REPORTS: usize = 500;
/// Reports one tester can send in an hour (the plugin has the same limit): one who sends them
/// non-stop can't fill the list on their own.
const PER_TESTER_HOUR: usize = 30;
const HOUR_MS: i64 = 3_600_000;
/// Testers that can be ignored, at most.
const MAX_IGNORED: usize = 500;

/// The JSON of a bug report in a server log line. `key`: the server folder's (`read_key`).
pub fn report_json<'a>(line: &'a str, key: Option<&str>) -> Option<&'a str> {
    plugin_json(line, MARKER, key)
}

/// The JSON after `marker` and the key in a line the DropLaunch plugin printed itself
/// (`[DropLaunch] DLBUG1 <key> {...}`). Anyone can type the marker in the chat, and Rust logs
/// those lines too (`[CHAT] Name[id] : ...`); a player can even put `[DropLaunch] DLBUG1 {` in
/// their name, so the line starts like the plugin's. But nobody in the game knows the key: it's
/// only in the server's folder, and new at every start. As a second check, only the plugin's
/// title (older versions were called "DropLaunch Playtest") and the log's own `[time] [level]`
/// may come before the marker.
pub fn plugin_json<'a>(line: &'a str, marker: &str, key: Option<&str>) -> Option<&'a str> {
    let key = key.filter(|k| !k.is_empty())?;
    let at = line.find(marker)?;
    let before = line[..at].trim_end();
    let tag = ["[DropLaunch]", "[DropLaunch Playtest]"].into_iter().find(|tag| before.ends_with(tag))?;
    if !only_brackets(&before[..before.len() - tag.len()]) {
        return None;
    }
    let json = line[at + marker.len()..].strip_prefix(key)?.strip_prefix(' ')?.trim();
    json.starts_with('{').then_some(json)
}

/// A report or a kit from the plugin, with this key.
pub fn is_plugin_line(line: &str, key: Option<&str>) -> bool {
    report_json(line, key).is_some() || crate::kits::game_kit_json(line, key).is_some()
}

/// The line has one of the plugin's markers, with whatever key (or none).
pub fn has_marker(line: &str) -> bool {
    line.contains(MARKER) || line.contains(crate::kits::GAME_KIT_MARKER)
}

/// The plugin's key file in a server folder: in the data folder of the framework that runs it
/// (None: no Carbon or Oxide there).
fn key_file(server_dir: &Path) -> Option<PathBuf> {
    let plugins = plugin_path(server_dir)?;
    Some(plugins.parent()?.parent()?.join("data").join(crate::whitelist::DATA_DIR).join(KEY_FILE))
}

/// A new key for the plugin's lines in this server folder (at every start, before the server
/// loads its plugins). The plugin reads it each time it prints. None: no Carbon or Oxide there.
pub fn new_key(server_dir: &Path) -> std::io::Result<Option<String>> {
    let Some(file) = key_file(server_dir) else { return Ok(None) };
    let key = crate::startfile::random_password(24);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // (Whole or not at all: the plugin reads it while the server runs.)
    crate::whitelist::write_whole(&file, &serde_json::json!({ "key": key }).to_string())?;
    Ok(Some(key))
}

/// The key the plugin in this server folder puts in its lines (None: none written yet).
pub fn read_key(server_dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(key_file(server_dir)?).ok()?;
    let key = serde_json::from_str::<serde_json::Value>(&text).ok()?.get("key")?.as_str()?.to_string();
    (!key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric())).then_some(key)
}

/// Nothing but `[...]` groups and spaces, like `[2026.10.13 01:01:16] [INFO] `. A chat line always
/// has `Name[id] : ` in front of what was typed.
fn only_brackets(mut text: &str) -> bool {
    loop {
        text = text.trim_start();
        if text.is_empty() {
            return true;
        }
        let Some(end) = text.strip_prefix('[').and_then(|rest| rest.find(']')) else { return false };
        text = &text[end + 2..];
    }
}

/// The console's line for a report.
pub fn describe(json: &str) -> String {
    match serde_json::from_str::<Incoming>(json) {
        Ok(r) => t!("bug.line", name = r.name, grid = if r.grid.is_empty() { "?" } else { &r.grid }, text = r.text),
        Err(_) => t!("bug.lineRaw", json),
    }
}

/// Text from a language file (someone else's, maybe) as it goes into a console command: without
/// quotes, `;`, backslashes or control characters, which could end the command or start another.
fn console_text(text: &str) -> String {
    let kept: String = text.chars().filter(|c| !c.is_control() && !matches!(c, '"' | ';' | '\\')).take(200).collect();
    kept.trim().to_string()
}

/// Where the plugin goes in a server folder (None: no Carbon or Oxide there).
pub fn plugin_path(server_dir: &Path) -> Option<PathBuf> {
    match mods::detect(server_dir) {
        Framework::Carbon => Some(server_dir.join("carbon").join("plugins").join(PLUGIN_FILE)),
        Framework::Oxide => Some(server_dir.join("oxide").join("plugins").join(PLUGIN_FILE)),
        Framework::None => None,
    }
}

/// The plugin as DropLaunch writes it: with a last line that holds a hash of the rest, so a
/// plugin you changed is told from one of DropLaunch's (of any version) and kept.
fn stamped() -> String {
    let body = if PLUGIN.ends_with('\n') { PLUGIN.to_string() } else { format!("{PLUGIN}\n") };
    format!("{body}{STAMP} {:016x}). DropLaunch keeps this file once you change it; Settings > Advanced puts its own back.\n", fnv(&body))
}

const STAMP: &str = "// Written by DropLaunch (stamp";
/// An edited plugin is kept as this while the plugin is out (the frameworks only load .cs files).
const KEPT_EXT: &str = "cs.yours";

use crate::advanced::hash as fnv;

/// A plugin file you changed: not as DropLaunch wrote it (a file of an older DropLaunch without a
/// stamp counts as DropLaunch's).
fn edited(text: &str) -> bool {
    let Some(at) = text.rfind(STAMP) else { return false };
    let (body, stamp) = text.split_at(at);
    let hash = stamp[STAMP.len()..].trim_start().get(..16).and_then(|h| u64::from_str_radix(h, 16).ok());
    hash != Some(fnv(body))
}

/// The plugin in this server folder is one you changed (DropLaunch leaves it as it is).
pub fn plugin_edited(server_dir: &Path) -> bool {
    let Some(path) = plugin_path(server_dir) else { return false };
    let text = std::fs::read_to_string(&path).or_else(|_| std::fs::read_to_string(path.with_extension(KEPT_EXT)));
    text.is_ok_and(|text| edited(&text))
}

/// Put the plugin in the server's plugins folder (Carbon and Oxide load new files there by
/// themselves, also while the server runs). A plugin you changed stays as it is (and one kept
/// while the plugin was out comes back). None: no framework to run it.
pub fn install_plugin(server_dir: &Path) -> std::io::Result<Option<PathBuf>> {
    let Some(path) = plugin_path(server_dir) else { return Ok(None) };
    // A key first, for a server that runs without one (started before DropLaunch was updated):
    // the plugin prints its lines with it.
    if read_key(server_dir).is_none() {
        new_key(server_dir)?;
    }
    let kept = path.with_extension(KEPT_EXT);
    if !path.exists() && kept.is_file() {
        std::fs::rename(&kept, &path)?;
    }
    let text = std::fs::read_to_string(&path).ok();
    if text.as_deref().is_some_and(|text| text == stamped() || edited(text)) {
        return Ok(Some(path));
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, stamped())?;
    Ok(Some(path))
}

/// DropLaunch's own plugin back in place of one you changed (in the servers that have the plugin
/// in, or kept). How many were put back.
pub fn restore_plugin(server_dirs: &[PathBuf]) -> std::io::Result<usize> {
    let mut restored = 0;
    for dir in server_dirs {
        let Some(path) = plugin_path(dir) else { continue };
        let kept = path.with_extension(KEPT_EXT);
        if path.is_file() && std::fs::read_to_string(&path).is_ok_and(|t| edited(&t)) {
            std::fs::write(&path, stamped())?;
            restored += 1;
        }
        if kept.is_file() {
            std::fs::remove_file(&kept)?;
            restored += usize::from(!path.is_file());
        }
    }
    Ok(restored)
}

/// Take the plugin out again (the frameworks unload a removed file). One you changed is kept
/// next to it as `.cs.yours`, and goes back in with the plugin.
pub fn remove_plugin(server_dir: &Path) {
    for framework in ["carbon", "oxide"] {
        let path = server_dir.join(framework).join("plugins").join(PLUGIN_FILE);
        if std::fs::read_to_string(&path).is_ok_and(|t| edited(&t)) {
            let _ = std::fs::rename(&path, path.with_extension(KEPT_EXT));
        }
        let _ = std::fs::remove_file(path);
    }
}

/// A report as the plugin prints it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Incoming {
    id: String,
    #[serde(default)]
    steam_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    grid: String,
    #[serde(default)]
    x: f32,
    #[serde(default)]
    y: f32,
    #[serde(default)]
    z: f32,
    #[serde(default)]
    yaw: f32,
    #[serde(default)]
    pitch: f32,
    look: Option<String>,
    look_x: Option<f32>,
    look_y: Option<f32>,
    look_z: Option<f32>,
    look_distance: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub id: String,
    /// Numbered per map: #1, #2, ...
    pub n: u32,
    pub text: String,
    pub name: String,
    pub steam_id: String,
    /// The in-game map's grid square ("G12").
    pub grid: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Which way they looked: degrees from north, clockwise; and up (+) or down.
    pub yaw: f32,
    #[serde(default)]
    pub pitch: f32,
    /// What they looked at (a prefab, "terrain", ...) and where that is.
    pub look: Option<String>,
    pub look_at: Option<[f32; 3]>,
    pub look_distance: Option<f32>,
    /// Milliseconds since 1970.
    pub time: i64,
    /// The map file (version) it was reported on.
    pub version: String,
    pub fixed: Option<Fixed>,
    /// How many more times the same text was reported at the same spot (folded into this one).
    #[serde(default)]
    pub repeats: u32,
    /// Who sent those, the last `MAX_ALSO` of them.
    #[serde(default)]
    pub also: Vec<Also>,
}

/// Someone who reported the same thing again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Also {
    pub name: String,
    pub steam_id: String,
    pub time: i64,
}

/// Reports of the same text this close (metres, on the map) are one report.
const SAME_SPOT: f32 = 15.0;
/// Names kept of those who sent a report again.
const MAX_ALSO: usize = 20;

/// A report's text as it's compared: lower case, spaces as one, without ending punctuation.
fn same_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase().trim_end_matches(['.', '!', '?', ' ']).to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fixed {
    pub time: i64,
    /// The map version it was marked fixed with.
    pub version: String,
}

/// The reports kept, over all maps.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportsSummary {
    pub reports: usize,
    pub maps: usize,
    /// Testers whose reports are left out.
    pub ignored: usize,
}

/// A map's reports, kept on disk, and the names of its monuments (per version of the map).
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Book {
    title: String,
    next: u32,
    reports: Vec<Report>,
    /// Newest first.
    monuments: Vec<VersionMonuments>,
}

/// A monument the in-game map names, and where it is (from the running server).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Monument {
    pub name: String,
    pub x: f32,
    pub z: f32,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct VersionMonuments {
    version: String,
    list: Vec<Monument>,
}

/// Monuments named for so many versions of a map are kept.
const MONUMENT_VERSIONS: usize = 6;

impl Book {
    /// Reports from the plugin (their JSON) into the book, numbered, past MAX_REPORTS the ones
    /// `trim` picks dropped. Testers in `ignored`, and one who sent PER_TESTER_HOUR in the last
    /// hour, are left out. None: nothing new; else who to thank (Steam ID, report number).
    fn file(&mut self, raw: Vec<String>, version: &str, ignored: &[String]) -> Option<Vec<(String, u32)>> {
        let mut thanks = Vec::new();
        let mut added = false;
        for json in raw {
            let Ok(r) = serde_json::from_str::<Incoming>(&json) else { continue };
            if r.id.is_empty() || self.reports.iter().any(|old| old.id == r.id) {
                continue;
            }
            let steam_id: String = r.steam_id.chars().filter(char::is_ascii_digit).take(20).collect();
            if ignored.contains(&steam_id) && !steam_id.is_empty() {
                continue;
            }
            let name: String = r.name.chars().filter(|c| !c.is_control()).take(40).collect();
            // The same text at the same spot as an open report: counted there, not listed again
            // (everyone who walks past the same broken rock reports it).
            let text = same_text(&r.text);
            let repeat = (!text.is_empty())
                .then(|| self.reports.iter_mut().find(|old| old.fixed.is_none() && same_text(&old.text) == text && (old.x - r.x).hypot(old.z - r.z) <= SAME_SPOT))
                .flatten();
            if let Some(old) = repeat {
                old.repeats = old.repeats.saturating_add(1);
                old.also.push(Also { name, steam_id: steam_id.clone(), time: report_time(&r.id).unwrap_or_else(now_ms) });
                if old.also.len() > MAX_ALSO {
                    old.also.remove(0);
                }
                if !steam_id.is_empty() {
                    thanks.push((steam_id, old.n));
                }
                added = true;
                continue;
            }
            if !steam_id.is_empty() {
                let since = now_ms() - HOUR_MS;
                let lately = self.reports.iter().filter(|old| old.steam_id == steam_id && old.time > since).count();
                if lately >= PER_TESTER_HOUR {
                    continue;
                }
            }
            // Each map numbers its own reports; with none left (all deleted or cleared) the
            // next one is #1 again.
            if self.reports.is_empty() {
                self.next = 0;
            }
            self.next += 1;
            let n = self.next;
            if !steam_id.is_empty() {
                thanks.push((steam_id.clone(), n));
            }
            self.reports.push(Report {
                time: report_time(&r.id).unwrap_or_else(now_ms),
                id: r.id,
                n,
                text: r.text.chars().take(300).collect(),
                name,
                steam_id,
                grid: r.grid.chars().take(8).collect(),
                x: r.x,
                y: r.y,
                z: r.z,
                yaw: r.yaw,
                pitch: r.pitch,
                look: r.look.filter(|l| !l.is_empty()).map(|l| l.chars().take(80).collect()),
                look_at: match (r.look_x, r.look_y, r.look_z) {
                    (Some(x), Some(y), Some(z)) => Some([x, y, z]),
                    _ => None,
                },
                look_distance: r.look_distance,
                version: version.to_string(),
                fixed: None,
                repeats: 0,
                also: Vec::new(),
            });
            added = true;
        }
        self.trim();
        added.then_some(thanks)
    }

    /// Past MAX_REPORTS: the oldest fixed report goes first, else the oldest of whoever sent the
    /// most (so one tester can't push everyone else's reports out).
    fn trim(&mut self) {
        while self.reports.len() > MAX_REPORTS {
            let at = match self.reports.iter().position(|r| r.fixed.is_some()) {
                Some(at) => at,
                None => {
                    let mut sent: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
                    for r in &self.reports {
                        *sent.entry(r.steam_id.as_str()).or_default() += 1;
                    }
                    let most = sent.values().copied().max().unwrap_or(0);
                    self.reports.iter().position(|r| sent[r.steam_id.as_str()] == most).unwrap_or(0)
                }
            };
            self.reports.remove(at);
        }
    }

    /// The names for this version of the map, else the newest known (monuments rarely move).
    fn monuments_for(&self, version: &str) -> Vec<Monument> {
        self.monuments.iter().find(|m| m.version == version).or(self.monuments.first()).map(|m| m.list.clone()).unwrap_or_default()
    }
}

#[derive(Deserialize)]
struct MonumentsReply {
    #[serde(default)]
    monuments: Vec<Monument>,
}

/// What the map viewer shows on a map.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapNotes {
    pub reports: Vec<Report>,
    pub monuments: Vec<Monument>,
}

/// Where a tester is right now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub id: String,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    #[serde(default)]
    pub yaw: f32,
    #[serde(default)]
    pub sleeping: bool,
    #[serde(default)]
    pub dead: bool,
}

/// Where Rust's map grid lies: a cell's size and the world position of its top left corner, as
/// the plugin measured it with Rust's own grid names ("A0" or "A1" first).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridInfo {
    pub cell: f32,
    #[serde(default)]
    pub cell_z: f32,
    pub x0: f32,
    pub z0: f32,
    #[serde(default)]
    pub first: String,
}

#[derive(Deserialize)]
struct PlayersReply {
    #[serde(default)]
    size: f32,
    grid: Option<GridInfo>,
    #[serde(default)]
    players: Vec<Player>,
}

/// The map whose reports are shown.
#[derive(Debug, Clone, PartialEq)]
struct MapRef {
    key: String,
    title: String,
    /// The file name of this version ("Procedural map" for that one).
    version: String,
    /// The custom map's file.
    file: Option<PathBuf>,
    procgen: bool,
    /// server/<identity> (the procedural map's file is made there).
    identity_dir: Option<PathBuf>,
}

/// "RaceTrack_v19" -> "RaceTrack": versions of a map share their reports.
fn without_version(stem: &str) -> &str {
    static VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)([\s_.\-]*)v\d+(?:[._]\d+)*$").unwrap());
    let Some(found) = VERSION.captures(stem) else { return stem };
    let base = stem[..found.get(0).map_or(stem.len(), |m| m.start())].trim_end_matches([' ', '_', '-', '.']);
    // Without a space, _, - or . in front, the v may be part of a word: "Dev1" stays, "RaceDownv19"
    // (a longer name) loses it.
    let joined = found.get(1).is_none_or(|m| m.is_empty());
    if base.is_empty() || (joined && base.chars().count() < 3) {
        stem
    } else {
        base
    }
}

/// A file name for the map's reports.
fn book_key(title: &str) -> String {
    let key: String = title.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).take(80).collect();
    if key.trim_matches('_').is_empty() {
        "map".into()
    } else {
        key
    }
}

fn map_ref(server: &PlaytestServer) -> MapRef {
    match &server.map {
        Some(file) => {
            let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| server.title.clone());
            let title = without_version(&stem).to_string();
            MapRef {
                key: book_key(&title),
                title,
                version: file.file_name().map_or_else(|| stem.clone(), |n| n.to_string_lossy().into_owned()),
                file: Some(file.clone()),
                procgen: false,
                identity_dir: server.identity_dir.clone(),
            }
        }
        None => MapRef {
            key: if server.procgen { "procedural-map".into() } else { book_key(&server.title) },
            title: if server.procgen { t!("maps.procgen.name") } else { server.title.clone() },
            // Kept with the reports: the same in every language.
            version: if server.procgen { "Procedural map".into() } else { server.title.clone() },
            file: None,
            procgen: server.procgen,
            identity_dir: server.identity_dir.clone(),
        },
    }
}

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

fn modified_ms(path: &Path) -> Option<i64> {
    let t = std::fs::metadata(path).ok()?.modified().ok()?;
    Some(t.duration_since(UNIX_EPOCH).ok()?.as_millis() as i64)
}

/// When the plugin made a report: its id starts with .NET ticks (100 ns since the year 1).
fn report_time(id: &str) -> Option<i64> {
    let ticks: i64 = id.split('-').next()?.parse().ok()?;
    let ms = (ticks - 621_355_968_000_000_000) / 10_000;
    (ms > 1_500_000_000_000 && ms < now_ms() + 86_400_000).then_some(ms)
}

// ---------------------------------------------------------------- what the UI gets

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaytestView {
    /// The kit is on (the plugin goes into servers' plugin folders).
    pub enabled: bool,
    /// noServer | off | noFramework | starting | loading | notLoaded | active
    pub plugin: &'static str,
    pub server: Option<ServerRef>,
    pub map: Option<MapView>,
    pub reports: Vec<Report>,
    /// The monuments' names on this version of the map (once the plugin told them).
    pub monuments: Vec<Monument>,
    pub grid: Option<GridInfo>,
    /// The world's size in metres, as the server tells it.
    pub size: Option<f32>,
    /// The whitelist is on, but the plugin that checks it doesn't answer: anyone can join.
    pub whitelist_open: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerRef {
    pub id: u64,
    pub title: String,
    /// booting | ready | stopping
    pub phase: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapView {
    pub key: String,
    pub title: String,
    pub version: String,
    pub procgen: bool,
    /// When this version was saved (the file's time).
    pub saved: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersEvent {
    pub server_id: u64,
    pub players: Vec<Player>,
}

// ---------------------------------------------------------------- state

#[derive(Default)]
struct State {
    map: Option<MapRef>,
    saved: Option<i64>,
    book: Book,
    server: Option<ServerRef>,
    /// The server folder the plugin was put in (or taken out of), and whether it was put in.
    plugin_dir: Option<(PathBuf, bool)>,
    framework: Option<Framework>,
    /// The plugin answered: it runs.
    answered: bool,
    /// The monuments' names were asked for (once per server run).
    monuments_asked: bool,
    ready_since: Option<Instant>,
    last_players: Option<Instant>,
    players: Vec<Player>,
    grid: Option<GridInfo>,
    size: Option<f32>,
    /// Since when the server is ready without the plugin answering (None: it answers, or the
    /// server isn't ready).
    silent_since: Option<Instant>,
    /// The console said the whitelist isn't working on this server (once, until it works again).
    whitelist_warned: bool,
}

#[derive(Clone)]
pub struct Playtest {
    inner: Arc<Mutex<State>>,
    server: ServerManager,
    store: Arc<Mutex<ConfigStore>>,
    dir: PathBuf,
    app: Arc<OnceLock<AppHandle>>,
}

fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Booting => "booting",
        Phase::Ready => "ready",
        Phase::Stopping => "stopping",
        Phase::Stopped => "stopped",
        Phase::Crashed => "crashed",
    }
}

impl Playtest {
    pub fn new(store: Arc<Mutex<ConfigStore>>, server: ServerManager) -> Self {
        let dir = store.locked().data.join("Playtest");
        Self { inner: Arc::default(), server, store, dir, app: Arc::new(OnceLock::new()) }
    }

    pub fn run(&self, app: AppHandle) {
        let _ = self.app.set(app.clone());
        let me = self.clone();
        std::thread::Builder::new()
            .name("playtest".into())
            .spawn(move || {
                let mut last: Option<PlaytestView> = None;
                let mut last_players: Option<PlayersEvent> = None;
                loop {
                    std::thread::sleep(TICK);
                    // A round that went wrong is in the log; the next one goes on as usual.
                    crate::sync::survive(|| {
                        me.tick();
                        let view = me.view();
                        if last.as_ref() != Some(&view) {
                            let _ = app.emit("playtest", &view);
                            last = Some(view);
                        }
                        let players = me.players_event();
                        if players != last_players {
                            if let Some(p) = &players {
                                let _ = app.emit("playtest-players", p);
                            }
                            last_players = players;
                        }
                    });
                }
            })
            .expect("spawn playtest thread");
    }

    fn enabled(&self) -> bool {
        self.store.locked().config.playtest
    }

    /// Bug reports are on exactly when the DropLaunch plugin is in the server folder (the running
    /// server's, else the one in use): the setting follows the file, so a plugin that's there
    /// (put in by hand, for the whitelist, by an older DropLaunch) means bug reports, and one
    /// that's gone means none.
    fn follow_plugin_file(&self) {
        let live = self.server.live_dir();
        let (linked, playtest) = {
            let store = self.store.locked();
            (store.config.linked, store.config.playtest)
        };
        if !linked {
            return;
        }
        // The disk is looked at without holding the settings: the server folder in use comes from
        // a copy of them (only when no server runs; this is twice a second).
        let dir = live.unwrap_or_else(|| {
            let settings = self.store.locked().clone();
            settings.server_dir()
        });
        let present = plugin_path(&dir).is_some_and(|p| p.is_file());
        if playtest != present {
            let mut store = self.store.locked();
            store.config.playtest = present;
            let _ = store.save();
        }
    }

    /// The plugin goes into servers for bug reports, or for the whitelist it checks.
    fn plugin_wanted(&self) -> bool {
        self.store.locked().config.wants_plugin()
    }

    /// The plugin in or out of the running server's folder, as the settings say now.
    pub fn sync_plugin(&self) {
        let server = self.server.playtest_server();
        self.follow(server.as_ref(), self.plugin_wanted());
    }

    /// The whitelist is only as good as the plugin that checks it: Rust has none of its own. When
    /// the plugin doesn't answer on a ready server (it didn't compile after a Rust update, Carbon
    /// or Oxide didn't start…), anyone can join, so the console says it, loud and once; and again
    /// when it works after all. (No Carbon or Oxide at all is said when the server starts.)
    fn watch_whitelist(&self) {
        let whitelisted = self.store.locked().config.whitelist_ids().is_some();
        let say = {
            let mut st = self.inner.locked();
            let ready = st.server.as_ref().is_some_and(|s| s.phase == "ready");
            let silent = ready && !st.answered && st.framework.is_some_and(|f| f != Framework::None);
            if !silent {
                st.silent_since = None;
                // It answers now: the whitelist is checked again.
                (ready && st.answered && std::mem::take(&mut st.whitelist_warned) && whitelisted).then(|| (t!("serverlog.whitelistWorking"), "app"))
            } else {
                let since = *st.silent_since.get_or_insert_with(Instant::now);
                if whitelisted && !st.whitelist_warned && since.elapsed() > LOAD_GRACE {
                    st.whitelist_warned = true;
                    Some((t!("serverlog.whitelistNotWorking"), "error"))
                } else {
                    None
                }
            }
        };
        if let Some((text, kind)) = say {
            self.server.note(text, kind);
        }
    }

    fn tick(&self) {
        let server = self.server.playtest_server();
        self.follow(server.as_ref(), self.plugin_wanted());
        self.watch_whitelist();
        self.follow_plugin_file();
        let enabled = self.enabled();
        self.save_game_kits();
        let reports = self.server.take_reports();
        if !reports.is_empty() {
            self.add_reports(reports, server.as_ref());
        }
        if let Some(s) = server.filter(|s| s.phase == Phase::Ready && s.rcon) {
            let due = {
                let mut st = self.inner.locked();
                let due = enabled && st.framework.is_some_and(|f| f != Framework::None) && st.last_players.is_none_or(|t| t.elapsed() >= PLAYERS_EVERY);
                if due {
                    st.last_players = Some(Instant::now());
                }
                due
            };
            if due {
                self.poll_players(s.id);
                self.ask_monuments(s.id);
            }
        }
    }

    /// The names of the map's monuments, once per server run (kept with the map's reports).
    fn ask_monuments(&self, server_id: u64) {
        {
            let mut st = self.inner.locked();
            if !st.answered || st.monuments_asked {
                return;
            }
            st.monuments_asked = true;
        }
        let Ok(reply) = self.server.rcon_call("droplaunch.monuments", Duration::from_secs(5)) else { return };
        // An older plugin answers "Command not found": it's replaced at the next server start.
        let Ok(found) = serde_json::from_str::<MonumentsReply>(reply.trim()) else { return };
        let mut st = self.inner.locked();
        if st.server.as_ref().map(|s| s.id) != Some(server_id) {
            return;
        }
        let Some(version) = st.map.as_ref().map(|m| m.version.clone()) else { return };
        let list: Vec<Monument> = found.monuments.into_iter().filter(|m| !m.name.trim().is_empty()).map(|m| Monument { name: m.name.chars().take(60).collect(), ..m }).collect();
        st.book.monuments.retain(|m| m.version != version);
        st.book.monuments.insert(0, VersionMonuments { version, list });
        st.book.monuments.truncate(MONUMENT_VERSIONS);
        self.save(&st);
    }

    /// Kits saved in the game with /droplaunch kit: into the Kits folder, and the UI told.
    fn save_game_kits(&self) {
        let saved = self.server.take_game_kits();
        if saved.is_empty() {
            return;
        }
        let data = self.store.locked().data.clone();
        for json in saved {
            match crate::kits::from_game(&data, &json) {
                Ok(kit) => {
                    if let Some(app) = self.app.get() {
                        let _ = app.emit("kit-saved", &kit);
                    }
                }
                Err(e) => crate::log::write(&format!("kit from the game: {e:#}")),
            }
        }
    }

    /// Another server: its map's reports, and the plugin in its folder (or out of it).
    /// `enabled`: the plugin is wanted (bug reports or the whitelist).
    fn follow(&self, server: Option<&PlaytestServer>, enabled: bool) {
        let mut load: Option<MapRef> = None;
        let plugin_job = {
            let mut st = self.inner.locked();
            let id = server.map(|s| s.id);
            if st.server.as_ref().map(|s| s.id) != id {
                st.answered = false;
                st.monuments_asked = false;
                st.ready_since = None;
                st.silent_since = None;
                st.whitelist_warned = false;
                st.last_players = None;
                st.players.clear();
                st.framework = None;
                st.plugin_dir = None;
                if let Some(s) = server {
                    let map = map_ref(s);
                    if st.map.as_ref().map(|m| &m.key) != Some(&map.key) {
                        load = Some(map.clone());
                    }
                    st.saved = map.file.as_deref().and_then(modified_ms);
                    st.map = Some(map);
                    st.grid = None;
                    st.size = None;
                }
            }
            match server {
                Some(s) => {
                    st.server = Some(ServerRef { id: s.id, title: s.title.clone(), phase: phase_name(s.phase) });
                    if s.phase == Phase::Ready {
                        st.ready_since.get_or_insert_with(Instant::now);
                    }
                    let wanted = (s.dir.clone(), enabled);
                    (st.plugin_dir.as_ref() != Some(&wanted)).then_some(wanted)
                }
                None => {
                    st.server = None;
                    st.players.clear();
                    None
                }
            }
        };
        if let Some(map) = load {
            let book = self.read_book(&map.key);
            let mut st = self.inner.locked();
            if st.map.as_ref().map(|m| &m.key) == Some(&map.key) {
                st.book = book;
            }
        }
        if let Some((dir, on)) = plugin_job {
            let framework = mods::detect(&dir);
            if on {
                if let Err(e) = install_plugin(&dir) {
                    crate::log::write(&format!("playtest plugin: {e}"));
                }
            } else {
                remove_plugin(&dir);
            }
            let mut st = self.inner.locked();
            st.framework = Some(framework);
            st.plugin_dir = Some((dir, on));
            // Put in or taken out: it runs once it answers again.
            st.answered = false;
            st.players.clear();
        }
    }

    fn book_path(&self, key: &str) -> PathBuf {
        self.dir.join(format!("{key}.json"))
    }

    fn read_book(&self, key: &str) -> Book {
        std::fs::read_to_string(self.book_path(key)).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    fn save(&self, st: &State) {
        let Some(map) = &st.map else { return };
        let mut book = st.book.clone();
        book.title = map.title.clone();
        let result = std::fs::create_dir_all(&self.dir).and_then(|()| {
            let path = self.book_path(&map.key);
            let tmp = path.with_extension("json.tmp");
            std::fs::write(&tmp, serde_json::to_vec_pretty(&book).unwrap_or_default())?;
            std::fs::rename(&tmp, &path)
        });
        if let Err(e) = result {
            crate::log::write(&format!("Could not save the playtest reports: {e}"));
        }
    }

    fn add_reports(&self, raw: Vec<String>, server: Option<&PlaytestServer>) {
        if self.inner.locked().map.is_none() {
            if let Some(s) = server {
                let map = map_ref(s);
                let book = self.read_book(&map.key);
                let mut st = self.inner.locked();
                st.book = book;
                st.map = Some(map);
            }
        }
        let ignored = self.store.locked().config.ignored_testers.clone();
        let (thanks, new) = {
            let mut st = self.inner.locked();
            let Some(version) = st.map.as_ref().map(|m| m.version.clone()) else { return };
            let before: std::collections::HashSet<String> = st.book.reports.iter().map(|r| r.id.clone()).collect();
            let Some(thanks) = st.book.file(raw, &version, &ignored) else { return };
            // Saved right away, also when nobody gets a thank-you (a report without a Steam ID).
            self.save(&st);
            let new: Vec<Report> = st.book.reports.iter().filter(|r| !before.contains(&r.id)).cloned().collect();
            (thanks, new)
        };
        // Add-ons that may see reports hear of each new one (ui/addons.js).
        if let Some(app) = self.app.get().filter(|_| !new.is_empty()) {
            let _ = app.emit("bug-reports", &new);
        }
        // The tester sees it arrived (only players on this server, through RCON).
        for (steam_id, n) in thanks {
            self.server.rcon_send(&format!("droplaunch.tell {steam_id} {}", console_text(&t!("bug.thanks", n))));
        }
    }

    /// Leave a tester's bug reports out from now on, and take out the open ones they sent in the
    /// last hour (one who floods the list). Settings › Bug reports lets them in again.
    pub fn ignore(&self, steam_id: &str) -> Result<PlaytestView, String> {
        if steam_id.is_empty() || steam_id.len() > 20 || !steam_id.chars().all(|c| c.is_ascii_digit()) {
            return Err(t!("bug.error.notTester"));
        }
        {
            let mut store = self.store.locked();
            let list = &mut store.config.ignored_testers;
            if !list.iter().any(|id| id == steam_id) {
                if list.len() >= MAX_IGNORED {
                    list.remove(0);
                }
                list.push(steam_id.to_string());
                store.save().map_err(|e| t!("error.saveSettings", error = e))?;
            }
        }
        {
            let mut st = self.inner.locked();
            let since = now_ms() - HOUR_MS;
            st.book.reports.retain(|r| r.steam_id != steam_id || r.time <= since || r.fixed.is_some());
            self.save(&st);
        }
        Ok(self.view())
    }

    /// Every ignored tester's reports are taken again. How many testers that was.
    pub fn unignore_all(&self) -> Result<usize, String> {
        let mut store = self.store.locked();
        let n = std::mem::take(&mut store.config.ignored_testers).len();
        store.save().map_err(|e| t!("error.saveSettings", error = e))?;
        Ok(n)
    }

    fn poll_players(&self, server_id: u64) {
        let reply = self.server.rcon_call("droplaunch.players", Duration::from_secs(3));
        let mut st = self.inner.locked();
        if st.server.as_ref().map(|s| s.id) != Some(server_id) {
            return;
        }
        if let Ok(text) = reply {
            match serde_json::from_str::<PlayersReply>(text.trim()) {
                Ok(r) => {
                    st.answered = true;
                    st.players = r.players;
                    if r.grid.as_ref().is_some_and(|g| g.cell > 1.0) {
                        st.grid = r.grid;
                    }
                    if r.size > 0.0 {
                        st.size = Some(r.size);
                    }
                }
                // "Command not found": not loaded (yet).
                Err(_) => {
                    st.answered = false;
                    st.players.clear();
                }
            }
        }
    }

    pub fn view(&self) -> PlaytestView {
        let enabled = self.enabled();
        let st = self.inner.locked();
        let plugin = match &st.server {
            None => "noServer",
            Some(_) if !enabled => "off",
            Some(_) if st.framework == Some(Framework::None) => "noFramework",
            Some(_) if st.answered => "active",
            Some(s) if s.phase != "ready" => "starting",
            Some(_) if st.ready_since.is_some_and(|t| t.elapsed() > LOAD_GRACE) => "notLoaded",
            Some(_) => "loading",
        };
        PlaytestView {
            enabled,
            plugin,
            server: st.server.clone(),
            map: st.map.as_ref().map(|m| MapView { key: m.key.clone(), title: m.title.clone(), version: m.version.clone(), procgen: m.procgen, saved: st.saved }),
            reports: st.book.reports.clone(),
            monuments: st.map.as_ref().map(|m| st.book.monuments_for(&m.version)).unwrap_or_default(),
            grid: st.grid.clone(),
            size: st.size,
            whitelist_open: st.whitelist_warned,
        }
    }

    fn players_event(&self) -> Option<PlayersEvent> {
        let st = self.inner.locked();
        st.server.as_ref().map(|s| PlayersEvent { server_id: s.id, players: st.players.clone() })
    }

    /// Mark a report fixed (with the map version that runs now) or open again.
    pub fn set_fixed(&self, id: &str, fixed: bool) -> Result<PlaytestView, String> {
        {
            let mut st = self.inner.locked();
            let version = st.map.as_ref().map(|m| m.version.clone()).unwrap_or_default();
            let report = st.book.reports.iter_mut().find(|r| r.id == id).ok_or_else(|| t!("bug.error.gone"))?;
            report.fixed = fixed.then(|| Fixed { time: now_ms(), version });
            self.save(&st);
        }
        Ok(self.view())
    }

    /// How many reports are kept, on how many maps (Settings).
    pub fn summary(&self) -> ReportsSummary {
        let (current, in_memory) = {
            let st = self.inner.locked();
            (st.map.as_ref().map(|m| m.key.clone()), st.book.reports.len())
        };
        let mut out = ReportsSummary { ignored: self.store.locked().config.ignored_testers.len(), ..Default::default() };
        for (key, book) in self.books() {
            let n = if current.as_deref() == Some(key.as_str()) { in_memory } else { book.reports.len() };
            if n > 0 {
                out.reports += n;
                out.maps += 1;
            }
        }
        out
    }

    /// Every map's book on disk: (key, book).
    fn books(&self) -> Vec<(String, Book)> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return Vec::new() };
        entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "json"))
            .filter_map(|p| {
                let key = p.file_stem()?.to_string_lossy().into_owned();
                let book = serde_json::from_str::<Book>(&std::fs::read_to_string(&p).ok()?).ok()?;
                Some((key, book))
            })
            .collect()
    }

    /// Every map's reports put aside (Playtest/Cleared/<date>/, not deleted), and their numbering
    /// back to #1 (the monuments' names stay). How many reports.
    pub fn clear_all(&self) -> Result<usize, String> {
        {
            // What's in memory first: the current map's newest reports.
            let st = self.inner.locked();
            self.save(&st);
        }
        let cleared = self.dir.join("Cleared");
        let day = crate::client::today();
        let aside = (1..).map(|n| cleared.join(if n == 1 { day.clone() } else { format!("{day}_{n}") })).find(|p| !p.exists()).expect("a free name");
        let mut count = 0;
        for (key, mut book) in self.books() {
            if book.reports.is_empty() && book.next == 0 {
                continue;
            }
            let path = self.book_path(&key);
            let keep = std::fs::create_dir_all(&aside).and_then(|()| std::fs::copy(&path, aside.join(format!("{key}.json"))));
            keep.map_err(|e| t!("bug.error.clear", error = e))?;
            count += book.reports.len();
            book.reports.clear();
            book.next = 0;
            let text = serde_json::to_vec_pretty(&book).unwrap_or_default();
            std::fs::write(&path, text).map_err(|e| t!("bug.error.clear", error = e))?;
        }
        let mut st = self.inner.locked();
        st.book.reports.clear();
        st.book.next = 0;
        Ok(count)
    }

    pub fn delete(&self, id: &str) -> Result<PlaytestView, String> {
        {
            let mut st = self.inner.locked();
            let before = st.book.reports.len();
            st.book.reports.retain(|r| r.id != id);
            if st.book.reports.len() == before {
                return Err(t!("bug.error.gone"));
            }
            self.save(&st);
        }
        Ok(self.view())
    }

    /// The reports kept for a map file (None: the procedural map) and its monuments' names, as the
    /// map viewer shows them.
    pub fn notes_for(&self, map: Option<&Path>) -> MapNotes {
        let (key, version) = match map {
            Some(file) => (
                book_key(without_version(&file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default())),
                file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            ),
            None => ("procedural-map".into(), "Procedural map".into()),
        };
        let book = {
            let st = self.inner.locked();
            st.map.as_ref().filter(|m| m.key == key).map(|_| st.book.clone())
        };
        let book = book.unwrap_or_else(|| self.read_book(&key));
        MapNotes { monuments: book.monuments_for(&version), reports: book.reports }
    }

    /// Teleport testers to a spot on the map (the plugin finds the ground there): one of them by
    /// Steam id, or everyone on the server (None). How many went.
    pub fn teleport_to(&self, x: f32, z: f32, player: Option<&str>) -> Result<u32, String> {
        if !self.inner.locked().answered {
            return Err(t!("bug.error.noPlugin"));
        }
        let target = match player {
            Some(id) if !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) => id.to_string(),
            Some(_) => return Err(t!("bug.error.notTester")),
            None => "*".into(),
        };
        let reply = self.server.rcon_call(&format!("droplaunch.tpto {target} {x:.2} {z:.2}"), Duration::from_secs(4))?;
        let reply = reply.trim();
        if let Some(n) = reply.strip_prefix("DLTP ok") {
            return Ok(n.trim().parse().unwrap_or(1));
        }
        match reply {
            "DLTP not-found" => Err(if player.is_some() { t!("bug.error.left") } else { t!("bug.error.nobody") }),
            // An older plugin (from before this command): it's replaced at the next server start.
            _ => Err(t!("bug.error.old")),
        }
    }

    /// Teleport the host (the server's owner) to a report's spot, or to a tester.
    pub fn teleport(&self, report: Option<&str>, player: Option<&str>) -> Result<(), String> {
        let owner = self.store.locked().config.owner.clone();
        let owner = owner.filter(|o| !o.steam_id.is_empty() && o.steam_id.chars().all(|c| c.is_ascii_digit()));
        let Some(owner) = owner else {
            return Err(t!("bug.error.noOwner"));
        };
        let (x, y, z, yaw) = {
            let st = self.inner.locked();
            if !st.answered {
                return Err(t!("bug.error.noPlugin"));
            }
            match (report, player) {
                (Some(id), _) => st.book.reports.iter().find(|r| r.id == id).map(|r| (r.x, r.y, r.z, r.yaw)).ok_or_else(|| t!("bug.error.gone"))?,
                (None, Some(id)) => st.players.iter().find(|p| p.id == id).map(|p| (p.x, p.y, p.z, p.yaw)).ok_or_else(|| t!("bug.error.left"))?,
                (None, None) => return Err(t!("bug.error.nothing")),
            }
        };
        let reply = self.server.rcon_call(&format!("droplaunch.tp {} {x:.2} {y:.2} {z:.2} {yaw:.1}", owner.steam_id), Duration::from_secs(4))?;
        match reply.trim() {
            "DLTP ok" => Ok(()),
            "DLTP not-found" => Err(t!("bug.error.notOnServer", name = owner.name)),
            "DLTP dead" => Err(t!("bug.error.dead")),
            _ => Err(t!("bug.error.noAnswer")),
        }
    }

    /// Turn the kit on or off; the running server's folder follows right away.
    pub fn set_enabled(&self, on: bool) -> Result<PlaytestView, String> {
        let live = self.server.live_dir();
        let dirs = {
            let mut store = self.store.locked();
            // The whitelist is checked by the same plugin: it stays (and so do bug reports).
            if !on && store.config.whitelist_ids().is_some() {
                return Err(t!("bug.error.whitelist"));
            }
            store.config.playtest = on;
            store.save().map_err(|e| t!("error.saveSettings", error = e))?;
            let mut dirs = vec![store.server_dir()];
            dirs.extend(live.filter(|d| !dirs.contains(d)));
            dirs
        };
        // Into (or out of) the server folder right away, not only once a server starts: bug
        // reports are on exactly while the plugin is there.
        let mut placed = false;
        for dir in &dirs {
            if on {
                placed |= install_plugin(dir).map_err(|e| t!("job.plugin.failed", error = e))?.is_some();
            } else {
                remove_plugin(dir);
            }
        }
        if on && !placed {
            self.store.locked().config.playtest = false;
            return Err(t!("job.plugin.needs"));
        }
        self.sync_plugin();
        Ok(self.view())
    }

    /// The picture of the map the reports are for: the custom map's file, or the procedural map
    /// the server made.
    pub fn picture(&self) -> Result<Arc<mapview::Picture>, String> {
        mapview::picture(&self.map_file()?)
    }

    /// The file of the map the reports are for: the custom map's, or the procedural map the
    /// server made.
    pub fn map_file(&self) -> Result<PathBuf, String> {
        let map = self.inner.locked().map.clone().ok_or_else(|| t!("bug.error.noMap"))?;
        match (&map.file, &map.identity_dir) {
            (Some(file), _) => Ok(file.clone()),
            (None, Some(dir)) => mapview::newest_map(dir).ok_or_else(|| t!("bug.error.notBuilt")),
            (None, None) => Err(t!("bug.error.whichMap")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_are_found_in_log_lines() {
        let key = Some("k3y");
        let line = r#"[DropLaunch] DLBUG1 k3y {"id":"1","name":"Ted","grid":"G12","text":"floating rock"}"#;
        let json = report_json(line, key).unwrap();
        assert!(json.starts_with('{'));
        assert_eq!(describe(json), "Bug report from Ted at G12: floating rock");
        assert_eq!(report_json("[CHAT] Ted : DLBUG1 hello", key), None);
        assert_eq!(report_json("Loaded plugin DropLaunch v1.3.0 by DropLaunch", key), None);
        // Carbon's own log, and the plugin's older name.
        assert!(report_json(r#"[2026.10.13 01:01:16] [INFO] [DropLaunch] DLBUG1 k3y {"id":"1"}"#, key).is_some());
        assert!(report_json(r#"[DropLaunch Playtest] DLBUG1 k3y {"id":"1"}"#, key).is_some());
        // Typed in the chat: a report from anyone, in anyone's name. Not the plugin's.
        let forged = r#"[CHAT] Mallory[76561198000000002] : DLBUG1 k3y {"id":"forged-1","steamId":"76561198000000001","name":"The Owner","text":"fake report","grid":"A1"}"#;
        assert_eq!(report_json(forged, key), None);
        assert_eq!(report_json(r#"[CHAT] Mallory[76561198000000002] : [DropLaunch] DLBUG1 k3y {"id":"x"}"#, key), None);
        assert_eq!(report_json(r#"[TEAM CHAT] Mallory[76561198000000002] : [DropLaunch] DLBUG1 k3y {"id":"x"}"#, key), None);
        assert_eq!(report_json(r#"[TEAM CHAT] [M[76561198000000002] : [DropLaunch] DLBUG1 k3y {"id":"x"}"#, key), None);
        // A real report may mention the chat.
        assert!(report_json(r#"[DropLaunch] DLBUG1 k3y {"id":"2","text":"the [CHAT] box covers the map"}"#, key).is_some());
    }

    /// Second sweep, H1: a player named `[DropLaunch] DLBUG1 {"a":"` types the rest in the chat,
    /// and the line starts just like the plugin's. Without the key it's nobody's report; an old
    /// plugin's line (no key) or another start's key doesn't count either.
    #[test]
    fn a_player_name_cannot_pass_for_the_plugin() {
        let key = Some("Abc123");
        let forged = r#"[CHAT] [DropLaunch] DLBUG1 {"a":"[76561198000000002] : ","id":"forged-1","steamId":"76561198000000001","name":"The Owner","text":"fake report","grid":"A1"}"#;
        assert_eq!(report_json(forged, key), None);
        assert!(crate::kits::game_kit_json(&forged.replace("DLBUG1", "DLKITSAVE1"), key).is_none());
        assert!(has_marker(forged) && !is_plugin_line(forged, key));
        let old = r#"[DropLaunch] DLBUG1 {"id":"1","text":"from an older plugin"}"#;
        assert_eq!(report_json(old, key), None);
        let other = r#"[DropLaunch] DLBUG1 Other999 {"id":"1"}"#;
        assert_eq!(report_json(other, key), None);
        // The key must be the whole word: not a longer or shorter one that starts the same.
        assert_eq!(report_json(r#"[DropLaunch] DLBUG1 Abc1234 {"id":"1"}"#, key), None);
        assert_eq!(report_json(r#"[DropLaunch] DLBUG1 Abc12 {"id":"1"}"#, key), None);
        // No key known for the server: nothing counts.
        assert_eq!(report_json(r#"[DropLaunch] DLBUG1 Abc123 {"id":"1"}"#, None), None);
        assert_eq!(report_json(r#"[DropLaunch] DLBUG1  {"id":"1"}"#, Some("")), None);
        let real = r#"[2026.11.04 20:15:02] [INFO] [DropLaunch] DLBUG1 Abc123 {"id":"1","text":"ok"}"#;
        assert_eq!(report_json(real, key), Some(r#"{"id":"1","text":"ok"}"#));
        assert!(is_plugin_line(real, key));
        assert!(!has_marker("[CHAT] Ted[1] : hello"));
    }

    /// The key goes where the running framework's plugin reads it; a new one at every start, and
    /// putting the plugin in keeps a key that's there.
    #[test]
    fn the_key_is_in_the_frameworks_data_folder() {
        let dir = std::env::temp_dir().join(format!("droplaunch-key-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(new_key(&dir).unwrap(), None, "no Carbon or Oxide: no key");
        assert_eq!(read_key(&dir), None);
        std::fs::create_dir_all(dir.join("carbon/managed")).unwrap();
        std::fs::write(dir.join("carbon/managed/Carbon.dll"), b"").unwrap();
        // A server that ran without one gets one with the plugin.
        install_plugin(&dir).unwrap();
        let first = read_key(&dir).expect("a key with the plugin");
        assert!(dir.join("carbon/data/DropLaunch/key.json").is_file());
        assert_eq!(first.len(), 24);
        install_plugin(&dir).unwrap();
        assert_eq!(read_key(&dir).as_deref(), Some(first.as_str()), "kept when the plugin goes in again");
        let second = new_key(&dir).unwrap().unwrap();
        assert_ne!(first, second);
        assert_eq!(read_key(&dir), Some(second));
        // Something else in the file isn't a key.
        std::fs::write(dir.join("carbon/data/DropLaunch/key.json"), r#"{"key":"a b"}"#).unwrap();
        assert_eq!(read_key(&dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn versions_share_their_reports() {
        assert_eq!(without_version("6KRaceDownv19"), "6KRaceDown");
        assert_eq!(without_version("RaceTrack_v20"), "RaceTrack");
        assert_eq!(without_version("my map v1.2"), "my map");
        assert_eq!(without_version("RedditMaps 4000"), "RedditMaps 4000");
        assert_eq!(without_version("v2"), "v2");
        // A v that belongs to a short word stays.
        assert_eq!(without_version("Dev1"), "Dev1");
        assert_eq!(without_version("Nav3"), "Nav3");
        assert_eq!(without_version("Island_v2"), "Island");
        assert_eq!(without_version("Mapv2"), "Map");
        assert_eq!(book_key("My Map: 2"), "my_map__2");
        assert_eq!(book_key("???"), "map");
    }

    #[test]
    fn report_times_come_from_the_plugin() {
        // 2026-10-01 00:00:00 UTC in .NET ticks.
        let ms = 1_790_812_800_000i64;
        let ticks = ms * 10_000 + 621_355_968_000_000_000;
        assert_eq!(report_time(&format!("{ticks}-76561198000000000")), Some(ms));
        assert_eq!(report_time("garbage"), None);
    }

    /// A report without a Steam ID (nobody to thank) counts as new too: it gets saved.
    #[test]
    fn reports_are_filed_with_or_without_a_steam_id() {
        let mut book = Book::default();
        let thanks = book.file(vec![r#"{"id":"1","name":"Console","text":"a rock floats"}"#.into()], "Island_v2.map", &[]);
        assert_eq!(thanks, Some(Vec::new()));
        let thanks = book.file(vec![r#"{"id":"2","steamId":"7656119800000000x1","text":"hole"}"#.into(), "not json".into()], "Island_v2.map", &[]);
        assert_eq!(thanks, Some(vec![("76561198000000001".to_string(), 2)]));
        assert_eq!(book.file(vec![r#"{"id":"2","text":"hole"}"#.into()], "Island_v2.map", &[]), None, "seen before");
        assert_eq!(book.reports.iter().map(|r| (r.n, r.text.as_str())).collect::<Vec<_>>(), [(1, "a rock floats"), (2, "hole")]);
    }

    /// Third sweep, 5.7: the same text at the same spot is one report with a count (and the names
    /// of who sent it again), not a new one each time.
    #[test]
    fn the_same_report_at_the_same_spot_is_counted_once() {
        let report = |id: &str, steam: &str, name: &str, text: &str, x: f32| format!(r#"{{"id":"{id}","steamId":"{steam}","name":"{name}","text":"{text}","x":{x},"z":0}}"#);
        let mut book = Book::default();
        book.file(vec![report("a", "76561198000000001", "Ann", "Floating rock here", 100.0)], "Island.map", &[]);
        // Same words (other case, spaces, a full stop), 10 m away: folded, and thanked as #1.
        let thanks = book.file(vec![report("b", "76561198000000002", "Bob", "floating  rock here.", 110.0)], "Island.map", &[]).unwrap();
        assert_eq!(thanks, [("76561198000000002".to_string(), 1)]);
        assert_eq!(book.reports.len(), 1);
        assert_eq!(book.reports[0].repeats, 1);
        assert_eq!(book.reports[0].also[0].name, "Bob");
        // Too far away, or other words: a report of its own.
        book.file(vec![report("c", "76561198000000003", "Cy", "Floating rock here", 300.0), report("d", "76561198000000003", "Cy", "Floating tree here", 100.0)], "Island.map", &[]);
        assert_eq!(book.reports.len(), 3);
        // A fixed one isn't added to: it came back.
        book.reports[0].fixed = Some(Fixed { time: 1, version: String::new() });
        book.file(vec![report("e", "76561198000000002", "Bob", "Floating rock here", 100.0)], "Island.map", &[]);
        assert_eq!(book.reports.len(), 4);
        assert_eq!(book.reports[0].repeats, 1);
        // Names kept: the last MAX_ALSO.
        let many: Vec<String> = (0..30).map(|n| report(&format!("m{n}"), "76561198000000009", &format!("T{n}"), "Floating rock here", 100.0)).collect();
        book.file(many, "Island.map", &[]);
        let open = book.reports.iter().find(|r| r.id == "e").unwrap();
        assert_eq!((open.repeats, open.also.len()), (30, MAX_ALSO));
        assert_eq!(open.also.last().unwrap().name, "T29");
    }

    /// Third sweep, S7: one tester sending /bug non-stop can't push everyone else's reports out.
    /// They're held to PER_TESTER_HOUR an hour, an ignored one is left out, and when the list is
    /// full the oldest fixed report goes first, then the oldest of whoever sent the most.
    #[test]
    fn one_tester_cannot_fill_the_list() {
        let report = |id: usize, steam: &str| format!(r#"{{"id":"r{id}","steamId":"{steam}","text":"report {id}"}}"#);
        let mut book = Book::default();
        book.file(vec![report(0, "76561198000000001")], "Island.map", &[]);
        let flood: Vec<String> = (1..=100).map(|n| report(n, "76561198000000002")).collect();
        let thanks = book.file(flood, "Island.map", &[]).unwrap();
        assert_eq!(thanks.len(), PER_TESTER_HOUR, "an hour's worth, no more");
        assert_eq!(book.reports.len(), 1 + PER_TESTER_HOUR);
        assert_eq!(book.file(vec![report(200, "76561198000000003")], "Island.map", &["76561198000000003".into()]), None, "ignored");

        // An older list that is full (reports from before the limit, or older than an hour).
        let mut book = Book::default();
        let old = |n: usize, steam: &str, fixed: bool| Report {
            id: format!("o{n}"),
            n: n as u32,
            text: String::new(),
            name: String::new(),
            steam_id: steam.into(),
            grid: String::new(),
            x: 0.0,
            y: 0.0,
            z: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            look: None,
            look_at: None,
            look_distance: None,
            time: 1,
            version: String::new(),
            fixed: fixed.then(|| Fixed { time: 1, version: String::new() }),
            repeats: 0,
            also: Vec::new(),
        };
        book.reports.push(old(0, "76561198000000001", false));
        book.reports.push(old(1, "76561198000000001", true));
        book.reports.extend((2..MAX_REPORTS).map(|n| old(n, "76561198000000002", false)));
        book.file(vec![report(1000, "76561198000000003")], "Island.map", &[]);
        assert_eq!(book.reports.len(), MAX_REPORTS);
        assert!(!book.reports.iter().any(|r| r.id == "o1"), "the fixed one went first");
        book.file(vec![report(1001, "76561198000000003")], "Island.map", &[]);
        assert_eq!(book.reports.len(), MAX_REPORTS);
        assert!(book.reports.iter().any(|r| r.id == "o0"), "the other tester's report stays");
        assert!(!book.reports.iter().any(|r| r.id == "o2"), "the flooder's oldest went");
        assert!(book.reports.iter().any(|r| r.id == "r1000") && book.reports.iter().any(|r| r.id == "r1001"));
    }

    /// Third sweep, S8: a language file's text can't end the console command it goes into.
    #[test]
    fn language_text_goes_into_a_command_tamed() {
        assert_eq!(console_text("bug #3 is on the host's list. Thanks!"), "bug #3 is on the host's list. Thanks!");
        assert_eq!(console_text("thanks\"; quit; say \"x\nkick *"), "thanks quit say xkick *");
        assert!(console_text(&"x".repeat(500)).len() <= 200);
    }

    #[test]
    fn the_plugin_lands_in_the_frameworks_folder() {
        let dir = std::env::temp_dir().join(format!("droplaunch-playtest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("carbon").join("managed")).unwrap();
        assert!(install_plugin(&dir).unwrap().is_none(), "no framework yet");
        std::fs::write(dir.join("carbon").join("managed").join("Carbon.dll"), b"x").unwrap();
        let path = install_plugin(&dir).unwrap().unwrap();
        assert_eq!(path, dir.join("carbon").join("plugins").join(PLUGIN_FILE));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), stamped());
        assert!(std::fs::read_to_string(&path).unwrap().starts_with(PLUGIN));
        remove_plugin(&dir);
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_plugin_you_changed_is_kept() {
        let dir = std::env::temp_dir().join(format!("droplaunch-plugin-edit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("carbon").join("managed")).unwrap();
        std::fs::write(dir.join("carbon").join("managed").join("Carbon.dll"), b"x").unwrap();
        let path = dir.join("carbon").join("plugins").join(PLUGIN_FILE);
        // An older DropLaunch's (no stamp, or another version's stamp): replaced.
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "// older plugin").unwrap();
        install_plugin(&dir).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), stamped());
        let older = format!("// older plugin\n{STAMP} {:016x}). x\n", fnv("// older plugin\n"));
        assert!(!edited(&older));
        std::fs::write(&path, &older).unwrap();
        install_plugin(&dir).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), stamped());
        assert!(!plugin_edited(&dir));
        // Yours: kept, also while the plugin is out.
        let mine = stamped().replace("class ", "class /* mine */ ");
        std::fs::write(&path, &mine).unwrap();
        assert!(plugin_edited(&dir));
        install_plugin(&dir).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), mine);
        remove_plugin(&dir);
        assert!(!path.exists() && path.with_extension(KEPT_EXT).is_file());
        assert!(plugin_edited(&dir));
        install_plugin(&dir).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), mine);
        // Put back on request.
        assert_eq!(restore_plugin(std::slice::from_ref(&dir)).unwrap(), 1);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), stamped());
        assert!(!plugin_edited(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
