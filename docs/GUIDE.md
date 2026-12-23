# DropLaunch: the full guide

Everything DropLaunch does, screen by screen. The short version is in the [README](../README.md).

## Using it

Put `DropLaunch.exe` in a **new folder**, or in the folder that holds your **SteamCMD** folder
(v1 layout). The exe is the only file DropLaunch needs; what it downloads, and what it keeps for
itself, go next to it:

```
DropLaunch.exe
SteamCMD\                downloaded automatically
  update_rust_server.bat update all your server folders without DropLaunch
Server_Files\            the Rust dedicated server (~6 GB), the branch installed first
Server_Files_staging\    another branch, installed next to it (one folder per branch)
  update_server.bat      update this server folder without DropLaunch
  start_procgen_server.bat
  start_<map>.bat        normal server, one per map you started
  start_<map>_prefab.bat the same map in prefab test mode
  logs\droplaunch_*.log  the server logs DropLaunch follows
Maps\                    the active maps folder: your .map files (subfolders work too), watched
DropLaunch-data\         DropLaunch's own: settings, kits, bug reports, map pictures, the log…
```

Everything DropLaunch keeps for itself is in `DropLaunch-data` next to the exe: `settings.json`,
the kits (`Kits\`, item pictures in `ItemIcons\`), bug reports (`Playtest\`), map pictures
(`Thumbs\`), added languages, themes and start files, the console history, Rust's maps put aside,
`droplaunch.log`, and the window's own storage (`WebView\`, WebView2's: the layout and the other
choices the window keeps, and its cache). Nothing goes anywhere else, but the notifications' name
in the registry (see Windows notifications). So the folder is all of it: moved or copied with its
`DropLaunch-data`, DropLaunch comes along as it was (paths inside the folder are kept relative to
it). An exe on its own (new, sent to someone, or copied elsewhere) starts like a new DropLaunch:
default settings, the welcome screen, and only the SteamCMD, server and maps folders it finds next
to itself (else the default ones there, which setup downloads into). Two DropLaunch folders share
nothing: not the owner, options, history, kits or bug reports, and Dropped assets only lists what
was dropped on that folder.
Settings are written to `settings.json.<process id>.tmp` first and then renamed; one that a
DropLaunch ended halfway through a save left behind is removed at the next start (once it's more
than a minute old).
Where DropLaunch can't write next to the exe (Program Files, say), its data goes into the user's
app data, `%LOCALAPPDATA%\DropLaunch`, with one settings entry per folder (an entry whose folder is
gone is removed, but not while its drive, a USB stick or a network share, isn't there).
**Older versions** kept it all in the user's app data: `%LOCALAPPDATA%\DropLaunch` (a settings
entry per folder DropLaunch ran from, the rest shared by them all) and the window's storage in
`%LOCALAPPDATA%\gg.droplaunch.desktop`. The first start of this version in a folder moves its
settings into its `DropLaunch-data`, with a copy of the shared kits, bug reports, map pictures,
languages, themes and the rest. Rust's maps put aside and the window's storage go with the first
folder (the window's storage is moved whole; where it can't be, on another drive, the window
starts with its defaults). When no other folder with a DropLaunch exe in it is left, the last one
moves the rest and both old folders are removed. A folder that never ran DropLaunch takes nothing.
Before that, `droplaunch.json` next to the exe held the settings: it's moved in on the first start
and removed. (`DROPLAUNCH_DATA` keeps a dev build's data in a folder of its own, shared like the
app data, and takes nothing from the app data; with only `DROPLAUNCH_HOME`, the data folder is in
there.)

A fresh DropLaunch first shows a welcome screen ("Rust server setup and custom map testing made
easy"): **Set up a server** with what it takes (download SteamCMD, download the Rust server files;
SteamCMD shows as there already when it's found), and "DropLaunch will create 3 folders" with the
count in green (hovering it names them: SteamCMD, Server_Files, Maps; only those not there yet). Run
from a drive's root, the Desktop, Downloads, Documents or the user's own folder (Windows' own
locations for them, OneDrive included), a yellow line says "It's recommended to run DropLaunch
from its own folder, not from your desktop" (or your root folder, Downloads, …), since it creates
folders and downloads files next to itself. Then **Show me around** (the guide, below). **Set up**
starts the downloads right away and opens the setup window, where the options can be picked while
the files download; in one of those busy places it only opens the setup window, so other folders
can be picked first. There's no "not now" button: a click
next to the welcome (or Esc) asks **Skip setting up?**, saying DropLaunch needs SteamCMD and the
server files before any map can start (**Set up** carries on, **Skip for now** leaves the Maps page's
Setup needed bar). It shows at every start until setup is done (SteamCMD and the server files are
there), also after it was skipped or didn't finish; a `.map` dropped on the exe of a fresh install
skips it.

**Download sizes** say whether they fit: wherever DropLaunch shows one before downloading (the
welcome screen, the setup window's SteamCMD and server rows, adding a branch, the guide's tips),
it's green when its drive has room and red when it doesn't, then with how much is free ("about
6 GB, only 3.1 GB free"); the tooltip names the drive. The server files count as fitting with
6.5 GB free, SteamCMD with 256 MB.

If SteamCMD or the server files are missing, a **setup window** explains what's needed and
**Fix everything** does it in one go (a `.map` dropped on the exe of a fresh install starts it right
away, no questions, and then starts that map; the mod framework, RustEdit and owner options can
still be changed while the files download): SteamCMD, the server files (branch of your choice), Carbon or
Oxide plus the RustEdit extension, `start_procgen_server.bat` + `update_server.bat`, optionally
makes you the server owner, and optionally starts the server. The two scripts go into the server
files folder before the download starts, so if SteamCMD gets stuck, `update_server.bat` can finish
the download by hand and `start_procgen_server.bat` starts the server after. When Steam answers
slowly (SteamCMD then says `Info request for AppId 7 returned error Timeout` and `Failed to load
platform info`), DropLaunch tries again by itself, up to three times (Cancel also works during the
pause in between). The same goes for a SteamCMD that says nothing for 4 minutes before it has
signed in (15 once it downloads). The leftovers SteamCMD makes
when it updates itself (`steamcmd.exe.old`, `steamcmd.exe.1.delete`, `crashhandler.dll.old`) are
removed before each run. A click on the SteamCMD or server
files folder picks another one (an existing SteamCMD or server is found there, an empty folder gets
the download). The window has three numbered steps, with what works without mods first and as
little text as possible (what each switch does is behind its ⓘ, on hover or focus; a click there
doesn't switch it):
- **1 Downloads**: SteamCMD and the server files with their folders and sizes, and the branch;
  while it runs, how far each part is.
- **2 Options**: **Make me the server owner** (admin on every test server) and **Run test map
  server** (the procedural map: if it works and a map later doesn't, it's the map). Backing up maps
  before they're removed from Rust's cache is on by default and set in Settings → Servers.
- **3 Mods**: None, Carbon (marked Recommended) or Oxide as three big choices. With Carbon or Oxide
  the options they make possible show under them: the RustEdit extension, **Add DropLaunch
  Plugin** (the bug report plugin), **Whitelist the server** (only once the owner is on: on by
  default, only the owner and the players added in Settings can join) and, with Carbon,
  **Enable Carbon profiler**. With None they're hidden, and come back as they were.

While it downloads, the steps show how far each part is and the options stay open to change. The
window has no Cancel button: **Hide** keeps it going in the background (it then doesn't wait for
Next), and the Maps page's Cancel stops it. **Continue when done** (on the right, unticked at every
start) decides what happens once the downloads are done. Unticked, setup waits: the checkbox goes,
**Next** takes its place, and the options (the owner too) can still be changed. Only Next installs
Carbon or Oxide, makes the start file, applies the owner and starts the test server, with the
options as they are then; the window shows those last steps, then **DropLaunch is ready** (centred
on top, the steps under **Completed**, no result box under them) with **Continue** to close it. Ticked, it goes on by itself
and closes 5 seconds after it's ready (the Maps page shows the server starting). With nothing to
download it goes straight on. Esc closes it at any point, and the Maps page then says how it went.
A setup that failed or was cancelled says so at once, with **Try again** (and the branch picker).

When a dropped map is waiting (a `.map` dropped on a fresh install:
the title is then **Getting DropLaunch Ready**), **Run test map server** starts it instead, with **Start it in
prefab test mode** under it for the map's first start. **Carbon's
profiler** shows with Carbon only and starts unticked: once on, Carbon tracks every call of Rust's
code, the plugins and extensions from the server's start (a little slower, and it colours
performance numbers), so it's only for when you want to record. The bug report plugin is only
added when it's switched on. Before anything is
downloaded DropLaunch checks the drive: the server files (about 6 GB) need 6.5 GB free (minus what
a download that didn't finish left there). With less, the server row's size is red with how much
is free, and **Fix everything** says so and offers **Choose another folder** instead of starting.

**Server owner**: **Detect my Steam IDs** reads who plays on this PC from Steam's own files (the
registry for the Steam folder and the signed-in account, `config/loginusers.vdf` for the SteamID64
and name, `config/avatarcache` for their pictures; no Steam API, no network), only when pressed,
and shows the accounts as cards to pick the owner (admin) of every test server from. It adds
`ownerid <steamid> "<name>" "added by DropLaunch"` to `server/<identity>/cfg/users.cfg`, which Rust
reads at startup, so double-clicked start files have it too; a running server gets it over RCON.
A users.cfg that can't be written doesn't stop the others; DropLaunch names it (that server takes
the owner again when DropLaunch starts it). A
Steam64 ID or `steamcommunity.com/profiles/…` link can be typed instead. The box is never filled in
before that: an owner saved earlier is only named under it, and stays the owner while it's left
empty (untick it to remove the owner).

DropLaunch opens in a **simple view** at its smallest window size, with just the map list: start a
map from its row (play, or the flask for prefab test mode), by double-clicking it or from its
right-click menu. While a server runs, a card under the list shows its boot progress, Join, Restart
and Stop (while it boots Restart and Stop sit in the card's top line, between the mods and the
time, so the server's output starts right under the progress); drag the bar above it to make it
taller and it shows the server's output too.
A strip above the list only shows up when the server files need something (setup, an update with
**Update newest**, a repair, Oxide) or while SteamCMD works. **More options** widens the window (to 1240, or the screen's width) and
adds the tabs, the server panel, the console, the Server files page, mods, scripts and folders.

**Guide** (for people new to hosting servers and making maps): on with **Show me around** on the
first start's welcome screen (ticked by default), or **Show tips** in **Settings → Guide** (it turns it off again too;
the tab also shows how far Getting started is, and **Start over**).
- **Tips**: when a step comes up, a tip points at what it's about and says what it is, what to do
  and why: the setup window (the two downloads or the download running first, then the owner, the
  mod framework, Fix everything), the map list, starting a map, booting, Ready and Join, being on
  the server, Stop, a start that failed, More options, a server update, Give items (with someone
  on the server) and Bug reports (once there are some). One at a time, once
  each (**Got it**, or doing what it's about); **Turn off tips** in every tip. A tip waits while a
  window covers what it points at, and follows it when things move.
- **Getting started** (top of the Maps page, the side column with more options): install the
  server, start a map, join it in Rust, send a test bug report, give yourself items (the built-in
  Basic Build Kit). Steps tick themselves off when they happen (also with the guide off); **Show
  me** goes there and points at it (for Give items and Bug reports it switches to more options and
  unfolds the card). The chevron shows every step; **Start over** shows every tip and step again; the ✕ turns the
  guide off.
- Saved in the settings (`guide`: on, tips read, steps done).

**Messages at the top** (toasts): one about something you can go to has an arrow and is a button
(a click or Enter): it goes there and closes, and the place it led to is outlined for a moment. It
stays while the mouse is on it.
- Settings: add-ons found at the start (→ Add-ons, the first found one), an add-on turned off or a
  script error of one you're making (→ its row in Add-ons), a tester ignored (→ Servers, **Take
  ignored testers' reports again**), the guide turned off (→ Guide), a start file kept for later (→
  Dropped assets › Start files), a language or theme added (→ Language / Visuals).
- The window: a new bug report (→ Bug reports on that report), the whitelist not working (→ the
  console, at its end), a server ready (→ its Join button), a boot that looks stuck (→ the hint with
  the prefab test mode restart), a kit saved in the game or dropped (→ Give items on that kit), an
  add-on added (→ its tab or card), an add-on's own toast (→ the page that said it), SteamCMD busy
  or setup skipped (→ the bar above the maps).
- Files: a saved bug report, profile, theme or language file, or a start file made (→ Explorer, on
  the file).

### Maps page

- **The list**: three sections, each one folds away: **Built in** (the procedural map), the
  **Active folder** (every `.map` in the active maps folder and its subfolders, newest first or by
  name, with search) and the **History** of started maps (kept in the settings; a start you
  call off when DropLaunch asks about the running server doesn't go in).
- **Watched folder** (like v1): DropLaunch watches the active maps folder, and only that one. Maps
  added, removed or renamed there show up right away, and when one is saved (a RustEdit save or
  export) or added, its row in **Active folder** is marked (**saved** / **new**) with **Start** (or
  **Restart with it** when that map is running) and opens into view. When DropLaunch is in the
  background the taskbar button flashes and a Windows notification does the same with one click,
  like v1 (its **Prefab test mode** button starts it in prefab test mode). Both can be switched off
  under the active maps folder in Folders. Maps DropLaunch unpacks from a `.zip` don't count as saves.
  A maps folder that's deleted, moved away or made again while DropLaunch runs is watched again
  (checked every 5 seconds).
- **Start a server**: double-click a map, press its play button, or select it and press Start.
  **Start in prefab test mode** (the flask button) is the same map for unfinished maps.
  **Drop** `.map` files, `.zip` files with maps or folders on the window, or on `DropLaunch.exe`
  (it's single-instance: a drop on the exe goes to the open window). Dropped maps are used where
  they are, like v1, so a re-export is picked up on the next start; maps in a `.zip` are unpacked
  into `Maps\<zip name>\`. A `.zip` with a map that would unpack to more than 2 GB, or that needs
  more room than the drive has (keeping 256 MB free), is refused before anything is unpacked, and
  a file that unpacks to more than the zip says is stopped there. The same zip again uses what's
  there. When something in it differs from what's in that folder (a new version, or a map you
  edited), the folder stays as it is and the zip goes to `Maps\<zip name> (2)\`, with a message.
  Two maps with the same name in one zip keep the zip's folders. What else the zip holds is used
  too: a kit file is added to the kits, a DropLaunch theme or language file is added (not switched to; Settings has it), and a start file (a .bat or
  .sh that runs RustDedicated) is put next to the map, where its settings go into the map's own
  start files (other files stay in the zip). A start file dropped on its own (`.bat`, `.cmd` or
  `.sh`, like one from droplaunch.gg's generator) is kept to choose (see Start files below); any
  other file is "Not a supported file", pointing at Settings → Dropped assets.
- **The game's map cache** (v1's client cleanup): Rust keeps every map it loaded from a server in
  `<Rust>\maps\` as `<name>_<number>.map` and never removes any, so a map saved again under the
  same name can be loaded from an old copy. Before a map starts, DropLaunch removes the game's
  copies of it (the console says how many; v1 tried this with the exact file name, which never
  matched; switched in Settings). **Rust Game Maps** on the Server files page shows the cache's size and clears all of it
  (Rust downloads or builds a map again when it needs it). Where Rust is comes from Steam's
  `libraryfolders.vdf` and `appmanifest_252490.acf`.
- **Start files**: the first start of a map writes two files, `Server_Files\start_<map>.bat` and
  `start_<map>_prefab.bat`, so every server also starts with a double-click, without DropLaunch.
  DropLaunch runs the one you picked and gives it 3 minutes to start RustDedicated (a first start
  on a slow drive, or one an antivirus scans first, can take a while); a start file that ends
  without starting it is reported at once. Each start loads the current map file into a fresh world (the
  server keeps its own copy of the map, which would otherwise go stale). DropLaunch reads the file
  back before starting it: your edits (ports, password, max players…) are kept, and it's only
  rewritten when the map moved or it came from an older DropLaunch. A start file that came with the
  map (next to it, like one from the same `.zip`: named after the map, or the only one there) adds
  its settings: every `+setting value` DropLaunch doesn't set itself (max players, decay, PvE…; not
  the map, name, ports, RCON or log, and only plain values) replaces DropLaunch's own or is added
  (`rem Also uses the settings of start.bat`); prefab test mode keeps its own. Newer than the map's
  start files, it has them rewritten once. Such a file is used without asking and may be a
  stranger's, so it only brings settings of the game. Left out: anything without a dot in its
  name (Rust runs those as console commands: `+ownerid <id>` would make that player the owner),
  `global.`, `oxide.`, `o.`, `carbon.`, `c.`, `harmony.`, `app.` and `rcon.` settings, `server.ip`,
  `server.secure`, `server.encryption`, `server.eac`, `server.url`, `server.headerimage`,
  `server.logoimage`, `server.official`, `server.stats`, and any value that is a web address, a
  path or a command itself (it starts with `+`, or with `-` and a letter). The console names
  what was left out when the map starts, and a start file an older
  DropLaunch wrote with one of them is written again without it.
- **Your start files**: a start file dropped on the window or the exe, or found in a dropped `.zip`
  (one that runs RustDedicated with `+server.` settings), is copied to `StartFiles\` in the data
  folder under a safe name, as text (`my_start.bat.txt`: only its settings are used, and scripts
  written to an app's data folder look like malware to virus scanners; the same name dropped again
  replaces it) and tagged by what it's for: **Custom maps** when it has `+server.levelurl`, else
  **Procedural map**. In a `.zip` with maps, a start file belongs to those maps (its settings go
  into their start files) unless it sets a level, seed or size of its own. A start file of yours
  keeps its own choices (its web address, EAC, the Rust+ port), but never brings an owner, a
  moderator, a ban or kick (`+ownerid` and the like), Oxide's folder (`+oxide.directory`), a
  Harmony mod or a network path: it may be one someone else made.
  - A **procedural map's** goes in the map list under **Your start files** (a ringed file icon and
    a "your start file" tag, so it doesn't look like a map) and is selected. Started from there it
    gets a file of its own, `start_procgen_<name>.bat` with the identity `droplaunch_procgen_<name>`,
    with every plain `+setting value` of it: its level, seed and size too. The row's x or the menu's
    Remove this start file takes it off the list and out of Settings.
  - A **custom map's** asks whether to use its settings for custom maps from now on.
  - One of each kind can be chosen in Settings → Dropped assets → Start files (`procgenStartFile` /
    `mapsStartFile` in the settings); DropLaunch's own files then take every plain `+setting value`
    from it (port, name, players, decay…), but not the map, the procedural map's level, seed and
    size, the identity (world folder), RCON or the log, which DropLaunch keeps setting itself: the
    procedural map keeps its seed and size, every custom map loads its own map. The file says so
    (`rem Uses the settings of my_start.bat, your start file.`) and is rewritten when another one is
    chosen, none any more, or the chosen one is dropped again. The procedural map's row shows its
    seed and size and the file's name.
- **Prefab test mode** (v1's prefab start file): no events, cargo ship, boat paths, ocean patrols or
  terrain protection. Some maps hang for many minutes on ocean patrol paths without it. Both files
  share the server identity, so either one gives the same fresh world; each has its own log.
- **Server panel**: boot progress read live from the server's log, as a path (server started →
  game files → Carbon/Oxide → RCON connected → map → entities → checks → ready, in the console's
  colours), then players, fps, entities and uptime over WebRCON, **Join in Rust**, **Copy connect**,
  **Restart** (same start file) and **Stop** (`quit` over RCON so it saves, ending it only if
  needed). Another map while one runs: DropLaunch asks, stops it, starts the new one. Another map
  started in the moment a restart has stopped the server but not started it again comes instead
  of the restart (the console says so). A server that
  restarts itself (e.g. the RustEdit extension updating) is started again. Port 28015/28016 already
  taken: DropLaunch says so instead of starting a broken server.
- **The right Rust game**: a client only joins a server of its own build. Rust (app 252490) joins
  public and release servers (and `last-month`, with Rust set to that beta in Steam); staging
  and Facepunch's other test branches (aux01-03, debug) need **Rust - Staging Branch** (app
  700580, free for Rust owners, its own folder `RustStaging`). Both run as `RustClient.exe`; the
  folder tells them apart. The button says which one it opens (**Join in Rust** / **Join in Rust
  Staging**). When the other game is open, Join offers **Close it and start …** (straight into
  the server); when the right one isn't installed, **Install it in Steam** (`steam://install`);
  when Rust is set to another beta than the server (public vs last-month), a note says which to
  pick under Properties → Betas. **Join automatically** (Settings) starts the right game too, and says in
  the console what it did: opening Rust, or what to press when another Rust is open or the right
  one isn't installed. The map cache cleanup covers both games' caches.
- **Join in Rust**: with Rust closed, DropLaunch starts it with `+connect 127.0.0.1:28015`
  (`steam://run`, no server query involved). With Rust open it asks: **Restart Rust and join**
  (closes Rust like its X button, waits until it's gone, starts it again straight into the server)
  or **Switch to Rust** (brought to the front, press F1 and paste). Rust only takes a server to
  join when it starts; `steam://connect` can't move a running Rust to a server on the same PC:
  Steam asks the server which game it runs first, and that fails (127.0.0.1 or the network
  address, game port 28015 or query port 28017) with "app id specified by server is invalid". The
  F1 command is copied every time, as the sure way in.
- **Simple view**: the server card's title line has the F1 command on the right
  (`F1 → client.connect 127.0.0.1:28015`). The splitter under the maps shares the height with the
  server card; made taller, the server card shows the server's output. Double-click the splitter
  to go back to the default.
- **Stuck boots**: Rust prints a world step only once it's done, so DropLaunch knows which step is
  running. When the ocean patrol paths take more than 30 s (normally a few seconds; some maps hang
  there for many minutes) the server shows as **Stuck?**: an amber banner with **Keep waiting** and
  a pulsing **Restart in prefab test mode** next to it (also in the simple view), an amber progress
  bar, a "stuck?" chip on the map (after **Keep waiting** the prefab test mode restart stays, left of
  Restart), a toast, and a flashing taskbar button when DropLaunch is in the background. Cargo ship
  or event errors and antihack terrain kicks in the log get a quieter note with the same offer,
  since prefab test mode turns those off. Other steps get a note after 3 minutes.
- **A server that stops by itself** once it was ready (not with Stop, `quit`, or by closing its
  window) says so in the console (in red) and on the server card, with its exit code (Windows' crash
  codes in hex, like `0xC0000005`) and the last line of its log.
- **Bug reports (playtest)**: testers type `/bug <what's wrong>` in Rust's chat, and the report
  shows up in DropLaunch right away, pinned on a picture of the map where they stood. **Bug
  reports** on the server card opens the page (with how many are open):
  - **The map**: drawn from the .map file itself (terrain, biomes, water, roads, rails and
    monuments, like the in-game map; the procedural map once the server built it), with Rust's
    grid (the plugin measures where Rust puts it: 146 m squares from the corner), zoom (wheel,
    +/-) and drag, double-click for the whole map. Pins are red (open) or green (fixed); a
    selected report shows which way the tester looked. Testers on the server are live dots with
    their names (every 2 s, click one to teleport to them); **Where testers went** draws every spot
    they walked through this run. **Right-click** a spot on the map to teleport one tester or
    everyone there (the plugin puts them on the ground, a roof or the water there; several players
    land side by side).
  - **The list**: newest open reports first: what they wrote, who, the grid square, when, which way
    they looked and what at (the prefab or "terrain" their view ended on, and how far). **Teleport**
    takes you (the server owner, in the game) to the spot, facing the same way; **Fixed** /
    **Reopen**; delete, or **Delete and ignore <name>** for a tester who floods the list: their
    reports are left out from now on, and their open ones from the last hour go too (Settings →
    Servers takes them again). The same text again within 15 m of an open report isn't a new
    report: that one counts it ("Reported 3 times here, also by …") and the tester hears its
    number in chat. A tester can send 30 reports an hour (the plugin tells them in chat
    and DropLaunch keeps to the same); a map keeps 500, and past that the oldest fixed report goes
    first, then the oldest of whoever sent the most. Reports are kept per map across its versions (`Map_v19.map` and
    `Map_v20.map` share one list, in `DropLaunch-data\Playtest\<map>.json`; without a space,
    `_`, `-` or `.` in front the `v` has to follow a name of 3 letters or more, so `RaceDownv19`
    is a version of RaceDown but `Dev1` is a map of its own) and say
    which version they were reported on and fixed in. A new report while DropLaunch runs: a toast,
    a Windows notification in the background, and the tester gets "bug #3 is on the host's list"
    in chat. **Export report** saves one web page with the map, the pins and the list.
  - How: DropLaunch puts a small plugin (**DropLaunch**, `DropLaunchPlaytest.cs`, in Carbon's or Oxide's plugins
    folder) in the server while **Bug reports on** is ticked; both frameworks load it by
    themselves, also while the server runs. It prints each report to the server's log
    (`[DropLaunch] DLBUG1 <key> {json}`, which DropLaunch already reads, so reports logged while
    DropLaunch was closed are picked up when it finds the server again). The key is new at every
    start and only in the server's folder (`data/DropLaunch/key.json` in Carbon's or Oxide's
    folder; the plugin reads it each time it prints), so nobody in the game knows it: chat, or a
    player name, made to look like the plugin's line isn't taken for a report, and neither is a
    line without the key (it shows in the console as it is). A server that was already running
    when DropLaunch was updated gets the new plugin and a key within a second. The plugin also
    answers `droplaunch.players`,
    `droplaunch.tp`, `droplaunch.tpto`, `droplaunch.tell`, `droplaunch.items` and `droplaunch.givekit`
    (Kits, below) over RCON; those only work from the
    server's console and RCON, not for players. It needs Carbon or Oxide (the page says so otherwise).
    Other plugins can work with it (the top of the plugin file shows how): the hook
    `CanDropLaunchReport(player, text)` stops a report when it returns anything but null,
    `OnDropLaunchReport(player, text, position, grid)` hears each one, and calling its
    `DropLaunchReport(player, text)` sends one for a player, as a button or a sign would.
    It's only added when chosen: in
    setup, with **Add DropLaunch Plugin** in the Mods card, or **Bug reports on** on its page
    (put straight into the server folder, not only at the next start). Bug reports are on exactly
    while the plugin file is in the server folder (the running server's, else the one in use):
    a plugin that's there, put in by hand or for the whitelist, turns them on, one that's gone turns
    them off. While the whitelist is on they can't be turned off (it uses the same plugin).
  - **Monument names**: the plugin also tells the names the in-game map shows
    (`droplaunch.monuments`, once per server run); they're kept with the map's reports (per
    version of the map) and drawn on the map (switch **Monument names**), on the playtest page and in
    the map viewer. The map file itself only has the monuments' prefab ids, so there are no names
    (and no dots) before the map ran with bug reports on.
- **Server performance** (more options): under the server's numbers, a live graph of the last 5
  minutes: **All** (every line on its own scale), FPS, network in and out, memory (the server
  process) or players (`serverinfo` every 2 s). Under each graph: which colour is which, with the
  latest values; the mouse shows the values at any moment.
- **Carbon's profiler** (Carbon only; **Enable Carbon profiler** in setup, or **Carbon's profiler** in the Mods card): switches
  on Carbon's built-in Mono profiler (`carbon/config.profiler.json`, read at server start; it then
  watches Rust's own code, every plugin and every extension, so the RustEdit extension too). With
  more options the server card gets **Record 30 s** / **Record 2 min** (`c.profile <seconds> -c -t`:
  calls with their timings) and **Stop and save**. Carbon takes a few seconds more than asked to
  finish; DropLaunch waits for that (`c.profilestatus`, asked quietly), saves it
  (`c.profiler.print`, which answers with the file) and shows **Show profile**. **Profiles** opens
  `carbon/profiles` (the `.cprf` files), **Profiler Panel** Carbon's viewer at
  carbonmod.gg/tools/profiler-panel (load a `.cprf` there).
  It starts folded to its title line; the arrow opens it (kept between starts).
- **Map pictures**: a map's icon in the list is a picture of it, drawn from the .map file in the
  background (once per version of the file, kept in `DropLaunch-data\Thumbs`: a new version
  replaces the old picture, and pictures not shown for 30 days are removed when DropLaunch starts;
  the procedural map's once a server has built it). Click it for the big map: zoom, drag, the grid, and
  the bug reports kept for that map as pins. One picture at a time (a big map takes a few hundred
  MB while it's read), and only the parts of the file a picture uses are unpacked (heights, ground
  types, water, roads/rivers/rails: about 60% of it), so a 6K map's icon takes ~50 ms the first time.
- **Console**: the server's log as it's written, plus commands over RCON. Each line is tagged and
  lightly coloured by who wrote it: the Rust server, map loading, Carbon or Oxide (and their
  plugins), RustEdit, RCON or DropLaunch (SteamCMD's output likewise). The bar between the maps and
  the console sets how the space is shared; the console and the SteamCMD output go full screen
  (Esc to go back). In the simple view the server card shows the console and its command line
  once it's dragged taller.
  - **Autocomplete**: typing shows the matching commands with what they do (`se` → `server.seed`,
    `server.save`, …; `seed` finds `server.seed` too), and the commands typed before. Tab takes
    the first (or the one picked with ↑/↓), Enter sends, Esc closes the list; while typing the
    arguments the command's description stays above the line. The list comes from the installed
    server itself, nothing is kept up to date by hand: Rust's generated command table
    (ConsoleGen) keeps every command's name, full name and description as string literals in
    `RustDedicated_Data/Managed/Assembly-CSharp.dll`, which DropLaunch reads from the .NET
    metadata (the #US heap; about 2,400 commands and settings, ~15 ms, cached per build). Carbon's
    come from its command attributes (#Blob heap of `carbon/managed/Carbon.Common.dll` and its
    modules, ~150), Oxide's from its DLLs plus its well-known permission and plugin commands. So
    each branch and each framework gets its own list.
  - **History**: ↑/↓ go through the commands typed before (newest first), kept between sessions in
    `DropLaunch-data\console-history.txt` (the last 200; a repeat moves to the top).
- **Resizing**: DropLaunch opens at 640 × 950 (its smallest width), tall enough for the setup window with every option ticked and for Settings, Rent a server without scrolling (smaller on a smaller screen, so it always fits); the
  cards use the whole window, full screen too
  (the side column grows with big windows until it's dragged). With more options, the bar between
  the main column and the side column sets the side's width (one width for both pages;
  double-click to reset). In the simple view the server card shows the server's output as soon as
  it's dragged taller than its own part (room for the command line first, the lines as it grows).
- **Server files page**: the Rust server files card starts folded (its line says the build,
  branch and size; the buttons, and what a running job does, stay) so SteamCMD's output gets the
  rest of the page; the chevron shows the tiles. The Mods & scripts, Rust Game Maps and Folders
  cards fold too (the chevron; remembered). The side column gives way there when it was dragged wide on the Maps page, so the
  server files' buttons stay on one line.
- **Room for what's shown**: when a card grows (an update's progress, a hint about the server)
  it takes the room it needs from the map list (or SteamCMD's output) instead of
  getting a scroll bar, also when the bars were dragged; it gives the room back when it shrinks.
  The map list itself scrolls.
- **Windows notifications** while DropLaunch is in the background: a map was saved (click: start
  it) and the server is ready (click: join it). Switch them off in Settings. DropLaunch registers its name and icon for them under
  `HKCU\Software\Classes\AppUserModelId\gg.droplaunch.desktop` (no installer or Start menu
  shortcut needed; Windows only looks for it there); the icon file goes into `DropLaunch-data`.
- Servers keep running when DropLaunch closes. When it opens again, or a start file is
  double-clicked, DropLaunch finds the running server and follows it again.

### Server files page

- **Detected build** (an available update shows in the same tile), **Update server files** (only
  when there's an update; **Repair server files** when needed), **Check for server updates**,
  **Verify files**, with live progress, and the SteamCMD output as it's printed.
- **Missing files**: Carbon deletes three of Rust's own DLLs (`Microsoft.CodeAnalysis.dll`, its
  CSharp part, `System.Collections.Immutable.dll`) every time its server starts (it says so in
  `carbon/logs/Carbon.Startup.log`). A plain update of the next Rust build then stops with
  "Missing game files" (`state is 0x426`), because it can't patch files that aren't there, and Steam
  marks the install *Files Missing*. Only from then on does checking every file (`validate`) get
  them back: with an update waiting, `validate` on the first run does nothing (SteamCMD skips the
  check and still plans to patch the missing file). So an update or repair that fails because files
  are missing always runs once more with `validate` (the console says why, naming Carbon when it's
  installed), which downloads them again; the update scripts do the same when Steam's manifest
  doesn't say fully installed (StateFlags 4) after their first run.
- **Branches side by side**: every branch gets its own folder, so testing a map on public and on
  staging needs no download in between. The server folder holds the branch installed first;
  another branch goes next to it as `Server_Files_<branch>` (`branchDirs` in the settings remembers
  where each one is; folders named like that are found too). Picking a branch that's installed
  (the Branch dropdown here, or **Branch** in the Maps card, shown once two are installed) switches
  right away: servers start from that folder, with its own start files, mods, `update_server.bat`
  and server identity. Picking a new one asks, then opens the setup window as **Add the …
  branch** (same mod framework as the one in use, the download goes to its own folder). **Hide**
  keeps it going in the background (the Maps page shows the progress, **Show** brings the window
  back): the branch in use stays in use until the new one is installed, so its servers can be
  started meanwhile; cancelled or failed, nothing changes. **Installed branches** lists them with
  their build, whether an update is out, the folder and **Use**. Updates, repairs and the free
  space check are per branch, and only a server from that branch's own folder holds them up (one
  SteamCMD job at a time, and starting a server waits only while SteamCMD changes its folder). A
  server from any branch's folder is found and followed; the server card says which branch it
  runs. Restart (and a restart the server asks for itself) starts it again from its own folder;
  to try the map on the other branch, pick that branch and start the map.
- **Carbon / Oxide with server updates**: when an update brings a new Rust build, DropLaunch then
  installs the newest Carbon (or Oxide) over the old one (a new Rust build usually needs it; plugins,
  their configs and Carbon's profiler setting stay, since the release only holds Carbon's own
  files). The Maps page's update card asks with **Also update Carbon** next to **Update server
  files**; it's the same switch as **Settings → Servers → Update Carbon or Oxide with every server
  update**, on by default (`updateFramework`). Not for verify/repair or when the build didn't change.
  The update scripts follow the same switch (below).
- **Oxide**: an update or verify puts Rust's original files back, which switches Oxide off. DropLaunch
  re-applies it right after; the warning and **Re-apply** button cover updates done elsewhere, and
  starting a server with Oxide switched off asks first. The update scripts do the same check
  (`findstr` for Oxide's patch, then `curl` + `tar`, both built into Windows).
- **Updating without DropLaunch**: `update_rust_server.bat` in the SteamCMD folder updates every
  server folder (each installed branch's, one `set "DIR=..." & set "BRANCH=..." & call :update`
  line each) the way DropLaunch does: SteamCMD, once more with `validate` when the update didn't go
  through, then the newest Carbon or Oxide when Rust's build changed and **Update Carbon or Oxide
  with every server update** is on (`UPDATE_FRAMEWORK=1` at the top), otherwise Oxide put back
  when the update replaced its files. A folder that isn't there is skipped, not downloaded again.
  `update_rust_server.bat validate` checks every file. `update_server.bat` in each server folder
  does the same for that folder only (setup writes it before the download, so a stuck download can
  be finished with it). DropLaunch writes both at start, after setup and updates, and when a folder
  or that setting changes, each only when its text changed; paths inside DropLaunch's folder are
  relative, so the folder can be moved. Stop the servers first: files in use can't be updated.
  Both are listed under **Mods & scripts**.
- **SteamCMD update command** (**Settings → Servers**, `steamcmdUpdate`): the arguments SteamCMD
  gets for downloads, updates and verify/repair, in DropLaunch (setup too) and in both update
  scripts. DropLaunch's own: `+@ShutdownOnFailedCommand 1 +@NoPromptForPassword 1
  +force_install_dir %DIR% +login anonymous +app_update 258550 -beta %BRANCH% %VALIDATE% +quit`.
  `%DIR%` is the server folder, `%BRANCH%` its branch, `%VALIDATE%` becomes `validate` when every
  file is checked (and in the second run after an update that didn't go through). A changed command
  must keep `+force_install_dir %DIR%`, `+app_update 258550`, `%BRANCH%` and `%VALIDATE%`, and end
  with `+quit`; it can only have letters, numbers, spaces, `+ - _ . @ / \ : = ,` and quotes around
  an argument with spaces, so it can't break the .bat files (`steamcmd/command.rs`). Saving it
  writes both scripts again; **Use DropLaunch's own** (or an empty box) goes back, and a stored
  command that can't be used falls back to DropLaunch's own (the log says so). An update with your
  own command says so in its log.
- **Mods & scripts**, **Rust Game Maps** (the game's map cache, see above) and **Folders** (one
  **Server files · <branch>** row per installed branch, each with its own change and open buttons;
  moving the first branch's folder keeps the others where they are).

### Kits

**Give items** is a card under the server card (with more options; the simple view has no kits or
bug reports), and **Bug reports** one under that; all three fold to their title line with the
arrow on the right (kept between starts; the server card keeps Start, or Restart and Stop).
Give items holds just a kit to pick and **Give to** (or **Make a kit** when there are none): a
small window with the players on the server, each with **Give**, and **Give to all (N)** under
them (Esc or a click elsewhere closes it).
Its expand button takes it full screen (Back at the top left, or Esc, brings it back), laid out
for the window: the kits, the chosen one's contents and who gets it side by side when it's wide,
stacked when it isn't:
- **Your kits**, each with **Edit** and **Give** (the Give to window) between its name and the
  pictures of what's in it (as many as fit). A click picks a kit; clicking the picked kit's name
  renames it (Enter keeps it, Esc doesn't). The chosen one's contents like Rust shows an
  inventory: **Wear** (7 slots), **Belt** (6) and **Inventory** (24, up to its last used row), each
  item with its amount. Edit, duplicate, delete. **Basic Build Kit** comes with DropLaunch (added
  to the Kits folder once, `builtin-kits.txt` remembers it, so a deleted one stays gone).
- **Give to**: the players on the server (Rust's own `playerlist`, which DropLaunch asks for every
  3 s while the console is connected and shares with add-ons; the card reads it every 5 s while
  it's open and on screen, and again when the Give to list opens), each with **Give**, and **Give
  to all (N)**.
- **New kit** / edit opens the editor in the same full screen: Rust's items by category (All,
  Weapons, Ammunition, Attire, Medical, Food, Tools, …) on the left; the search looks in the chosen
  category (each category says how many it finds, and **Show all N found** when the chosen one
  has none) and picking a category keeps the search. A click asks how many (×1, ×10, ×100 fill in
  the box for **Add to kit**; a full stack and **Stack (99999)**, for anything that stacks, go in
  right away) and puts it in its usual place (clothes in Wear, weapons, tools and medical on the Belt, the rest in the
  Inventory), or drag it onto a slot of the kit and it asks how many and goes right there (what
  was there moves to a free slot). The kit on the right: drag items between slots (only clothing
  and armour can be worn), click one to change its amount or remove it. **Save kit** puts it in
  the list. A slider next to the search sets the size of the item pictures (kept). **Back** (top
  left, or Esc) leaves the editor for the kits (asking first when something changed), then leaves
  full screen. Dragging uses pointer events: the window takes the system's drag and drop for
  dropped files (.map), which keeps the page's own HTML drag and drop from ever starting.

**/droplaunch kit** (or `/droplaunch kit Raid kit`) in Rust's chat saves what that player wears,
has in the belt and in the inventory as a kit (admins only, like the server owner; the plugin
prints `DLKITSAVE1 <key> {json}` to the log, with the same key as bug reports, DropLaunch adds it to the Kits folder once, named "<player>'s
inventory" when no name was typed, picks it in Give items and says so).

How it's given, over RCON: with the DropLaunch plugin loaded, `droplaunch.givekit <steamid>
w:0:metal.facemask:1;b:0:rifle.ak:1;m:0:ammo.rifle:128` puts every item in its own slot as one
stack of the whole amount, like `inventory.giveto` (99999 wood is one stack, above Rust's stack
size; a taken slot or a full inventory falls back to Rust's own placement, dropping at their feet
when there's no room). Without it, Rust's
`inventory.giveto <steamid> <item> <amount>` per item (Rust picks the slots, so clothes land in the
inventory; the drawer says so). Each kit is a file of its own, `Kits/<name>.json` in
DropLaunch's data folder (`"droplaunchKit": 1`, the kit's id, name, wear, belt, main; the old
`kits.json` moves over once): send one to share it, and dropping a kit file on DropLaunch or its
exe adds it (the same id replaces that kit). A kit file copied into the Kits folder while
DropLaunch is open shows up when you come back to its window; saving, renaming or deleting a kit
only touches that kit's file. The **Bug reports** card shows how reports stand
(live, off with **Turn on**, needs Carbon or Oxide), the open count and the newest three open
reports (a click opens the page on that report); its expand button and **Open bug reports** open
the page.

Rust's item list (1,134 items with names, categories and stack sizes) is built in
(`ui/kits/items.json`, read from a server with `droplaunch.items`); with the plugin loaded the
running server's own list is used and kept (`items.json` in the data folder), so new items show
after a Rust update. Item pictures come from a public Rust wiki the first time they're shown
(`wiki.rustclash.com`, `cdn.rusthelp.com` as backup; Facepunch's artwork) and are kept in
`ItemIcons/` in the data folder, so they work offline after; an item without a picture shows its
initials in its category's colour.

### Rent a server

**Settings → Rent a server** shows the hosting companies to rent a Rust server from, for testing
with friends on a server that's always online:
**BisectHosting** on top (featured, in its colour, **Rent a server**), then GameServerKings,
GameServers.com, GTX Gaming, Host Havoc, Hostinger, Shockbyte and ZAP-Hosting as logo cards (their
colour comes up on hover). A click opens the host in the browser. They're DropLaunch's affiliate
links, the same as v1's, and the tab says so. The logos are v1's (`ui/hosts/`, transparent
borders trimmed); the list is in `ui/rent.js`.

### Settings

The gear at the end of the top bar opens **Settings**: a page over the whole window that slides
down from the top (**Back** at the top left, or Esc, slides it away: every page over the window
is left the same way, like the bug reports page: Settings, Kits, the map viewer, Licenses). It
opens over everything, a full-screen card like Give items too, and its Esc closes only Settings.
Tab stays inside Settings, and inside the other windows over the page (welcome, setup, update, map
viewer, About, questions). Each opens with the keyboard focus inside it (its main button, or else
its first control: the welcome's Set up card), and closing one puts the focus back where it was. Tabs on the left (Servers, Notifications, Guide, Dropped assets, Add-ons, Language, Visuals, Advanced, then Rent a server and About), each in its own colour (just
their icons in a narrow window; up/down arrows move between them), and the tab's page on the right,
which scrolls: settings in a column in the middle, Rent a server across the whole width (all seven
hosts in one row when there's room). On/off settings are switches; rows that do something (open a folder, a window) end
in an icon saying what.
- **Language**: a tile per language (built in / next to DropLaunch.exe / added; a click switches),
  how to add one, **Languages folder** and **Save the English file…** (see below).
- **Visuals**: a tile per theme, each with a little window in its colours (the one in use has a
  check on it; a click switches, right away), how to add one, **Save this theme as a file…** and
  **Themes folder** (see Themes below).
- **Servers**: **Join automatically when a server is ready** (was on the server card); **Before a
  map starts, remove Rust's old copies of it** (was on Rust Game Maps, whose note now says which
  way it's set); **Back up maps before removing them** (those copies, and Clear Rust's map cache,
  move to `ClientMapBackups\<date>\` in the data folder instead, kept for 30 days: older days'
  folders are removed when DropLaunch starts and before maps are backed up; **Map backups**
  opens it);
  **Update Carbon or Oxide with every server update** (see Server files). **Who can join**:
  **Whitelist** and its list: the owner (always), the players added (a Steam64 ID or profile link,
  each with a remove button). Rust has no whitelist of its own: DropLaunch writes
  `<carbon|oxide>/data/DropLaunch/whitelist.json` in every server folder and the DropLaunch plugin
  (put in while the whitelist is on, also without bug reports) reads it at every login
  (`CanUserLogin`), so changes count right away; anyone else is told the server is whitelisted.
  Off, or without an owner, everyone can join. The whitelist is only as good as the plugin: when
  it doesn't answer within 90 seconds of the server being ready (it didn't compile after a Rust
  update, Carbon or Oxide didn't start), the console says in red that the whitelist isn't working
  and anyone can join, with a toast and a notification, and says so again when it works. The file
  is written whole (through `whitelist.json.part`), and a file the plugin can't read doesn't open
  the server: the list from the last login counts, and without one nobody gets in until it can
  be read. **Bug reports**: **Clear bug reports…** (says how many
  are kept, over how many maps; asks first) puts every map's reports aside in
  `Playtest\Cleared\<date>\` in the data folder (this PC's local date, like the map backups') and their numbering starts at #1 again (Reset
  everything does the same). Reports are numbered per map (all versions of a map share them, the
  procedural map has its own), and a map with no reports left (all deleted) starts at #1 again.
  **Take ignored testers' reports again** shows while testers are ignored (Delete and ignore on a
  report) and takes theirs again from then on.
- **Notifications**: offer to start maps saved in the maps folder, Windows notifications (both were
  under the maps folder in Folders).
- **Guide**: **Show tips**, the Getting started steps (which are done) and **Start over**.
- **Dropped assets**: everything dropped on DropLaunch or its exe, by kind (the lead says what
  DropLaunch takes): **Maps**, **Zips** (with the maps they held), **Language files**, **Start
  files** and **Kits**, each with how many. What comes with DropLaunch has a **Built in** tag: DropLaunch's own start file settings, English and Basic Build Kit (also in Settings → Language and in Give items). **Start files** first lists, for the
  **Procedural map** and then **Custom maps** (each a tag), DropLaunch's settings and the start
  files dropped on it (seed and size, players, port; hover one for the settings it gives): the one
  marked **In use** is what that kind starts with, click another to use it, the x removes
  DropLaunch's copy (the dropped file stays). Below, **In the server folders**: the start_*.bat
  there by their settings: files that only start another map are one row ("Map start file · 3
  maps: …"), different settings (port, players, prefab test mode, your own changes) make another;
  hover one for its files and settings; a prefab one starts with its play button, as does one whose
  map the list doesn't show. Click one of the other kinds to use it: a map (or a zip's) is selected
  in the map list, a language is switched to, a kit is picked in Give items; the chosen one is
  marked **In use**. Row buttons: start a server with a map, show it in Explorer, take it off the
  list (the file stays). Kept in `dropped.json` in the data folder (newest first, 300);
  maps started from outside the Maps folder count as dropped too. The settings themselves stay
  where they were (Language, Give items, …).
- **Add-ons**: pages other people made for DropLaunch, as a tab or a card (how to make one:
  `addons/README.md`). Drop a `.dladdon` (or a folder you're making) on DropLaunch: the dialog
  lists what it may do and the sites it opens without asking. A `.dladdon` lying next to
  DropLaunch.exe or in the Add-ons folder (not in folders below them) is listed at the top under
  **Found, not added yet**, with **Add** (the same dialog), **Show in Explorer** and **Hide** (until
  the file changes; kept in `Add-ons\hidden.json`); one that's added shows there again only when
  its version is newer. At the start a toast says when there are some. Nothing is added by itself. An update marks what it may do that
  the old one couldn't (**New:**) and says so when its name or maker changed, since it gets what
  the old one saved. A folder you're making has to be outside the Add-ons folder (DropLaunch says so).
  Each has its switch and **Remove**. A page that hasn't started 5 seconds after
  it loaded shows "didn't start" with **Reload**; a folder you're making shows its script errors as
  toasts. One that misbehaves: its link question has **Turn this add-on off**, and
  `DropLaunch.exe --no-addons` starts with every add-on off for that run. An add-on with **Config
  files** may read (and with **Change config files**, write) only the config files of the server
  folders: `server/<identity>/cfg`, Carbon's or Oxide's own settings, the plugins' configs and
  Carbon's modules'. Nothing else in the folder, no link out of it, no file it didn't read first
  (a file that changed since isn't written over), nothing new but a server.cfg.
- **Advanced** (`advanced` in the settings): what keeps DropLaunch working when something it
  relies on changes before there's a new DropLaunch for it. Nothing here needs changing as it is.
  - **Download links** for SteamCMD, Carbon, Oxide and the RustEdit extension. Each box shows
    the link in use, tagged **DropLaunch's own** or **Your own**. Save (or Enter) takes yours,
    **Use DropLaunch's own** goes back. A link has to be https and fit the update .bat files (one
    line, no spaces, quotes or `< > | ^ \ $ ( ) ;`). Setup, server updates, putting Oxide back, the
    RustEdit extension and both update .bat files use them; the .bat files are written again when a
    link changes. A download is unpacked by what it is (its first bytes), so a link without a
    file name works too.
  - **The RustEdit extension follows Carbon and Oxide.** Whenever DropLaunch updates Carbon or
    Oxide, or puts Oxide back, a server that has `Oxide.Ext.RustEdit.dll` gets it again, from
    the link above. This also happens in the update .bat files, after a framework update. So a
    server set up long ago doesn't keep an extension from before RustEdit 2. A download that fails
    leaves the old one in place.
  - **Server log**:
    - **The server is ready** and **RCON is up**: the log lines DropLaunch waits for. Rust's own
      are `Server startup complete` and `WebSocket RCON Started`. A text of yours (4 to 120
      characters) is looked for anywhere in a line, and Rust's own line still counts.
    - If the RCON line never comes, the console connects 60 s after the start anyway, or as soon
      as the server is ready. The client keeps retrying quietly until the server takes it.
  - **Start arguments, For every server**: `+name value` arguments added to every start file
    DropLaunch makes, last, so they win over a start file's own. An example is
    `+rustedit.key "your key"`, which encrypted RustEdit maps need.
    - Values have to be plain: none of `" % $ \` ^ & | < > !`, and no `+` at the start (Rust would
      run it as a command).
    - DropLaunch's own arguments can't go here: the map, the world folder, RCON, the log, and the
      procedural map's level, seed and size.
    - The text is saved tidied up. Start files carry a hash of these arguments (a `rem` line) and
      are written again when they change, like when another start file of yours is chosen.
  - **Watched folder**:
    - **Another folder to watch**: one more folder watched for map saves, besides the maps
      folder. Use it for maps kept elsewhere, like RustEdit 2 scenes, whose **Export Map** writes
      the .map next to the .scene.
    - Its maps show in the map list as a **Watched folder** group, below the active folder. A
      map saved there gets the same notice and Start as one in the maps folder.
    - **Stop watching it** takes it out. A folder inside the maps folder is watched anyway.
  - **Plugin and your scripts**:
    - **The DropLaunch plugin.** DropLaunch writes `DropLaunchPlaytest.cs` with a last line
      holding a hash of the rest. A file you changed no longer matches its hash, and it's kept
      as it is. A file from an older DropLaunch, without that line, is replaced as before.
    - While the plugin is out (bug reports and the whitelist off), a changed one waits as
      `DropLaunchPlaytest.cs.yours`, which Carbon and Oxide don't load. It goes back in with the
      plugin.
    - **Put DropLaunch's plugin back** asks first, then replaces yours in every server folder.
    - **Your scripts.** If `before_start.bat` and `after_update.bat` are in the server folder,
      DropLaunch runs them once you've OK'd them; it never makes them. The rows say whether
      they're there, whether they're new or changed since you OK'd them, and how the last run went
      (when, its exit code, how many lines it printed).
    - **OK it** asks first, then remembers the script as it is now (a fingerprint in
      `DropLaunch-data\hook-scripts.json`, outside the server folder, so whatever can write there
      can't OK its own). A script that's new or changed doesn't run: a start from the map list asks
      first (**Show it**, **Run it and start**); a restart, or a server restarting itself, isn't
      started and the console says why; after an update in DropLaunch it's left out and the update
      log says so. The update .bat files you run yourself can't check this: they run
      `after_update.bat` as they find it.
    - **Run now** runs an OK'd script to try it (not while a server runs from that folder, and with
      `DROPLAUNCH_MAP` empty) and shows what it printed.
    - `before_start.bat` runs before a server starts, hidden, from the server folder, with
      `DROPLAUNCH_SERVER_DIR`, `DROPLAUNCH_MAP` (empty for the procedural map) and
      `DROPLAUNCH_TITLE` set. What it prints goes into the server console. If it ends with an
      error, or takes more than 2 minutes, the server isn't started and the console says why.
    - `after_update.bat` runs after a server update in DropLaunch, with `DROPLAUNCH_BRANCH` set.
      Its output goes into the update log, it gets up to 10 minutes, and a failure is added to the
      summary. The update .bat files also run it for each folder after updating it, in a
      `cmd /c` of its own (so its `exit` doesn't end theirs).
    - A program a script starts and leaves running (`start "" MyTool.exe`) isn't waited for: once
      the script itself has ended, DropLaunch takes what it printed (a second at most for the
      rest) and goes on. Only the last 256 KB of its output are kept while it runs.
    - Write the variables in quotes (`"%DROPLAUNCH_MAP%"`): a map's name can hold an `&`, and
      without the quotes cmd runs what follows it. `DROPLAUNCH_MAP_NAME` is the map's name with
      only letters, digits, `-` and `_` (anything else becomes `_`), safe to print or use in a
      file name.
    - On Linux they're `before_start.sh` and `after_update.sh`.
- **Rent a server** (see above) and **About** (the version, look for a new DropLaunch when it
  starts, **Licenses**, and **Data folder**, which opens `DropLaunch-data` (its path under it): the
  settings, kits, bug reports and the rest, and `droplaunch.log`, where DropLaunch writes what went
  wrong in the background and its own crashes, in this PC's local time, 1 MB at most before it becomes `droplaunch.old.log`) are a group of
  their own at the bottom. About ends with **Reset everything…** (red, asks first): DropLaunch as it was when it was
  downloaded. Every setting back to its default (options, owner, also out of the servers' users.cfg,
  whitelist, bug reports, language, theme, guide, map history, and the window's own choices kept in the
  browser storage), the folders back to the defaults next to the exe and **nothing linked**
  (`linked: false`): no server, no maps folder, no start files, Start asks for setup, until setup
  has run again (it finds SteamCMD and the server files if they're still there, and links them).
  Nothing is deleted (a deleted Basic Build Kit comes back). The window reloads into the welcome
  screen.

Per-server things stay where they are (mods, the DropLaunch plugin, Carbon's profiler, the owner,
folders). With Windows' animation effects off the page still slides in, just quicker (nothing else
in it moves). In a narrow window with **More options**, the top bar's DropLaunch name makes room
(the logo stays), and with **Update DropLaunch** showing too the tabs keep only their icons.

### Themes

DropLaunch's colours are a theme. Four come with it (`ui/themes/*.json`, built into the exe):
**Default** (DropLaunch's own dark blue-grey, the colours it always had), **Light** (light grey and
white), **Grey** (in between: lighter than Default) and **Vibrant** (deep indigo with brighter
colours). Settings → Visuals switches between them without a reload; the window's title bar goes
light or dark with the theme. A theme file:

```json
{
  "theme": { "name": "Sunrise", "mode": "light" },
  "colors": { "accent": "#d9480f", "accent-hover": "#c13f0b" }
}
```

- **mode** is `dark` (the default) or `light`. A file only needs the colours it changes: the rest
  come from Default, or from Light for a light theme.
- Colours are `#rrggbb` (or `#rrggbbaa`, see-through, as `line` and `line-strong` are; `#rgb` works
  too), named as in `ui/themes/default.json`: backgrounds (`bg`, `bg-deep`, `card`, `inset`,
  `console`, `popup`, `tip`), lines, `overlay` (laid thinly over surfaces for hovers and chips) and
  `shadow`, the text colours, `accent`, `on-accent` (text on accent buttons) and `on-bright` (text on
  bright chips), `ok` / `warn` / `danger`, the tab colours (`violet`, `orange`, `cyan`, `pink`,
  `mint`, `coral`) and the console's line colours (`src-…`). Anything else (a name it doesn't know,
  `url(…)`, a colour name) isn't taken: a wrong value says which colour, a name it doesn't know is
  left out.
- **Drop** a theme file on the window or on `DropLaunch.exe`: it's added (copied into
  `DropLaunch-data\Themes\` as `<its name>.json`; a newer file with the same name
  replaces it) and used. In a `.zip` with maps it's only added. Added themes have an x on their tile
  that takes DropLaunch's copy out (Default again if it was in use).
- **Save this theme as a file…** writes the theme in use with every colour: the start of your own.
- In styles.css every colour is a variable (`--accent`, …) and its `-rgb` triplet for see-through
  shades (`rgb(var(--accent-rgb) / 0.2)`); its `:root` holds Default's values (a test keeps them the
  same as default.json). theme.js puts the chosen theme's on the page, and keeps a copy in the
  browser storage that index.html puts on before anything shows, so a light theme doesn't start
  dark. The maps (bug reports, map viewer) keep the game's own colours in every theme.

### Languages

Every text DropLaunch shows is in one language file: `ui/lang/en.json`, built into the exe (nothing
extra is needed to start). That covers the window's labels, buttons, tips and messages, and the
backend's too (errors, setup and update lines, the server console's own lines, notifications);
change a text there and rebuild, and it changes everywhere. The format:

```json
{
  "language": { "code": "en", "name": "English", "about": "how to translate" },
  "strings": {
    "maps.title": "Maps",
    "maps.count.one": "{n} map in {dir}",
    "maps.count.other": "{n} maps in {dir}",
    "setup.rustedit.note": "(needed by maps that use <a href=\"rustedit\">RustEdit features</a>)"
  }
}
```

- Keys are grouped by where they show (`topbar.`, `setup.`, `maps.`, `server.`, `job.`, `error.`,
  …), with a blank line between groups.
- `{placeholders}` are filled in by DropLaunch; keys ending in `.one` / `.other` are counts (other
  languages can add their own plural forms: `.few`, `.many`, …).
- A few tags work: `<b>`, `<strong>`, `<em>`, `<code>`, `<br>` and `<a href="name">` (the address
  comes from DropLaunch, never from the file: rustedit, steamcmd, carbon, oxide). They're turned into
  elements one by one, never read as HTML, so a language file can't put anything else on the page.
- **Other languages**: a language file next to `DropLaunch.exe` is used by itself (unless another
  language was picked in Settings); one dropped on the exe or on the window is added (copied into
  `DropLaunch-data\Languages\`, a newer file with the same code replaces it), and DropLaunch asks
  (in the language in use) whether to switch to it now, since every button's text comes from it
  from then on. Settings lists them all (built in / next to DropLaunch.exe / added). A file only
  needs the lines it changes: the rest stays English. A file with code `en` next to the exe changes
  the English texts themselves, without a rebuild.
- Switching reloads the window (servers and the console keep going; not while SteamCMD works,
  since its progress would be lost). Numbers follow the language ("18,4 MB"); dates in English
  follow Windows' own format, in other languages that language's.
- **Settings → Save the English file…** writes the built-in file somewhere to start a translation.
- Not in the language file: start files and `update_server.bat` (scripts on disk; they stay
  English), what SteamCMD and the Rust server print, names (Rust, Steam, Carbon, Oxide, the hosts),
  and the bug reports' stored data.
- `src-tauri/tests/lang.rs` keeps the file and the code in step: every key the code uses (`t!` in
  Rust, `t()` / `tn()` / `rich()` in the UI, `data-t…` in index.html) must be in en.json, every
  placeholder in a Rust message's text must be filled in where the code uses it (an extra value
  the text doesn't use passes), and every line in the file must be used.

### Updates

DropLaunch looks for a new version on GitHub a few seconds after it starts (and every 6 hours while
it's open; Settings switches it off: `updateCheck`). What else goes online on its own is listed
under [Privacy](../README.md#privacy). A new version opens a window with its notes, **Later** and
**Update DropLaunch**; **Don't show this again** skips the window for that version
(`skippedUpdate`), and the **Update DropLaunch** button in the top bar opens it
again. Updating downloads it next to `DropLaunch.exe` with a progress bar, checks it, puts it in
place (the old one becomes `DropLaunch.exe.old`, removed once the new one has its window up;
if the new one doesn't start, rename `DropLaunch.exe.old` back to `DropLaunch.exe`) and starts it. A running server keeps running and the new DropLaunch finds it again. When the
folder isn't writable
(e.g. under Program Files) DropLaunch says so and links to the download page.

Every release has `latest.json` next to `DropLaunch.exe`: version, notes, size, the exe's BLAKE3
hash and an Ed25519 signature over version, size and hash. The public half of the release key is
built into DropLaunch (`updater.rs`), so a release changed on GitHub without the private key is
refused (the manifest at the check, the exe after the download). Only the maintainer holds the
release key.

### Third-party notices

The libraries compiled into DropLaunch ask for their notices and license texts to go along with
it, so the exe carries them: **About** (the version tag in the top bar, or **Licenses** in the
footer) lists every one (216 now) with its version, license and the license files it ships,
searchable. The list is `ui/licenses.json`, made from the Windows build's dependencies:

```
cd src-tauri
cargo run --example notices
```

Run it whenever a dependency changes: the `third_party_notices_are_up_to_date` test fails until
it's done, and also when a library has no license text. A few packages leave their license files
out; `src-tauri/notices-extra/<name>/` has those from the projects' repositories (including
Microsoft's license for the WebView2 loader that's linked into the exe). Build-only libraries and
proc macros aren't in the list (they aren't in the exe). SteamCMD, the Rust server, Carbon, Oxide
and the RustEdit extension aren't part of DropLaunch: they're downloaded from their makers when
chosen, under their own terms, and are never bundled or mirrored (Carbon is GPL-3.0, the RustEdit
extension has no license).
