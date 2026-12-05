# Making a DropLaunch add-on

An add-on is a small web page that DropLaunch shows as a **tab** (next to Maps and Server files) or as a **card** in More options. It talks to DropLaunch through a script, `droplaunch.js`. With it, an add-on can read the server's state and console, send console commands, give kits, show the map and keep its own settings. What it may do is listed in its `addon.json`, and DropLaunch shows that list before anyone adds it.

The SDK (`_sdk/`) and `pack_addon.py` are MIT-licensed: copy them, change them, ship them with anything.

**Your add-on, your license.** DropLaunch is GPL-3.0 with an [add-on exception](../LICENSE): an add-on that works through the add-on API described here can use any license, closed-source and paid included. Only code copied from DropLaunch itself (outside this folder) would bring the GPL along.

## Start in five minutes

1. Make a folder of your own, for example `my-addon`, with an [`addon.json`](#addonjson) and the `index.html` it names (start from [The page](#the-page)). Or copy [`example`](example): a small add-on that works as it is (a card with the server and who's on). For a whole add-on to read, see [the Start file maker](#the-start-file-maker).
2. In DropLaunch: **Settings → Add-ons → Add a folder you're making**, and pick the folder.
   DropLaunch uses the folder where it is, so you can keep editing it.
3. After a change, press **Reload** on your add-on in Settings → Add-ons.
4. A call that fails rejects with an `Error` saying why. While you work, show those with `droplaunch.ui.toast(err.message, "error")`, and catch errors in your own code the same way: DropLaunch has no developer tools to show them. For a folder you're making, DropLaunch also shows your page's uncaught script errors as toasts (the SDK passes them on), and a page that hasn't loaded `droplaunch.js` 5 seconds after it loaded gets a "didn't start" note with **Reload** in its place. Load your own scripts with `crossorigin` (`<script src="main.js" crossorigin></script>`) or as `type="module"`: the page has no origin of its own, so without it the browser only says "Script error." instead of the message.

## The Start file maker

[`procgen-start`](procgen-start) is DropLaunch's own example add-on, made to use and to read: a tab that makes a start file for a procedural map (the map, the server, gameplay and the world in cards, any other Rust setting on top, and a preview of the file) and adds it to the map list. Get it in DropLaunch under **Settings → Add-ons → Add-ons to download**. It shows:

- a **tab** with its own icon, and the DropLaunch it needs (`"droplaunch": ">=2.1.1"`) in [`addon.json`](procgen-start/addon.json)
- **one permission**, `startfiles:write`, and its call `startfiles.add`, checked with `droplaunch.has` first
- **texts in a language file** (`lang/en.json`, read with `droplaunch.t`)
- **storage** keeping the draft and the files made with it (`droplaunch.storage`)
- **the SDK's look** (`droplaunch.css`) and the theme's colours, plus a colour per card for dark and light themes (`:root[data-mode="light"]` in `maker.css`)
- `droplaunch.ui.form`, `ui.confirm` and `ui.copy`

Its Rust settings are a list in `settings.js`: add one there (with its text in `lang/en.json`) and it shows in its card.

## addon.json

```json
{
  "id": "my-addon",
  "name": "My add-on",
  "version": "0.1.0",
  "author": "You",
  "description": "What it does, in a sentence or two.",
  "homepage": "https://github.com/you/your-addon",
  "droplaunch": ">=2.1.0",
  "api": 1,
  "permissions": ["server:read", "console:read", "rcon", "kits"],
  "ui": [{ "kind": "tab", "title": "My tab", "page": "index.html", "icon": "terminal" }],
  "network": [],
  "links": ["steamcommunity.com"]
}
```

| Field | |
|---|---|
| `id` | 2 to 40 small letters, numbers and dashes. An add-on with the same id replaces the old one (an update); what it saved stays. |
| `name`, `version` | Shown in the add dialog and in Settings. Name up to 60 characters. |
| `author`, `description`, `homepage` | Optional. The homepage must be `https://`. |
| `droplaunch` | The oldest DropLaunch it works with, like `">=2.1.0"`. Older DropLaunch versions refuse it. |
| `api` | `1`. |
| `permissions` | What it may do (below). Ask only for what you use: people see the list. |
| `ui` | Up to 4 pages. `kind`: `"tab"` or `"card"`. `title`: up to 40 characters. `page`: an .html file in the add-on's folder. `icon`: one of the icons below. `height`: a card's height in pixels (80 to 900, 260 when left out). |
| `network` | Websites the page may connect to, like `"https://api.example.com"` or `"wss://example.com:8080"` (up to 20). Needs the `network` permission. |
| `links` | Websites `droplaunch.ui.openLink` opens without asking first, like `"steamcommunity.com"` or `"*.example.com"`. People see this list in the add dialog and in Settings. Any other link is asked about. |

Icons: `terminal`, `users`, `wrench`, `server`, `map`, `star`, `shield`, `bell`, `sliders`, `gift`, `bug`, `globe`, `flask`, `history`, `search`, `info`, `puzzle`, `bulb`.

Tabs show in the expanded view. Cards go in More options' side column, below Bug reports, and are hidden in the simple view.

## Permissions

| Permission | Lets the add-on | Calls and events |
|---|---|---|
| `server:read` | See the server: map, port, phase, players, FPS | `server.status`, `players.list`, events `server`, `players` |
| `console:read` | Read the server console and chat as they come in | `console.lines`, events `console`, `chat` |
| `rcon` | Send any console command (full control of the server) | `rcon.send`, `rcon.ask` |
| `server:control` | Stop and restart the server | `server.stop`, `server.restart` |
| `kits` | See the kits and give them to players | `kits.list`, `kits.give` |
| `maps:read` | See the map list | `maps.list` |
| `maps:pictures` | See pictures of the maps, also ones not shared yet | `maps.picture` |
| `reports:read` | See the bug reports of the map on the server | `reports.list`, events `report`, `reports` |
| `reports:write` | Mark bug reports fixed, delete them, teleport you to one | `reports.setFixed`, `reports.delete`, `reports.teleport` |
| `configs:read` | Read the config files of the server, Carbon or Oxide, the plugins and Carbon's modules (they can hold passwords and keys) | `configs.list`, `configs.read` |
| `configs:write` | Change those config files (full control of the server's and the plugins' settings) | `configs.write` |
| `startfiles:write` | Add start files for procedural maps to the map list | `startfiles.add` |
| `network` | Connect to the websites in `network` | (fetch, WebSocket, images) |

Everything else (storage, toasts, the clipboard, links, notifications, the tab's badge) needs no permission. DropLaunch checks every call in its backend against `addon.json`, not only in the window.

Those free calls have limits, so one add-on can't take over the window:

- `ui.copy`, `ui.show` and opening a `links` site without a question only work while the person is in your page: they clicked or typed there last. Do them in answer to a click, not on a timer.
- `ui.toast`: 5 in 10 seconds. `ui.notify`: 3 a minute. `ui.copy`: 10 in 10 seconds. `links` sites: 5 a minute without a question.
- A link that's asked about: one question at a time. It has a **Turn this add-on off** button, and after two "no" in a minute further ones are refused for a while.
- All calls together: 40 a second per add-on (all its pages).
- A call over its limit rejects with code `busy` ("… asked for that too often").

`players.list` leaves out the players' IP addresses (`Address`) unless the add-on has `rcon`.

## The page

```html
<!doctype html>
<html>
  <head>
    <meta charset="utf-8" />
    <link rel="stylesheet" href="../_sdk/droplaunch.css" />
    <script src="../_sdk/droplaunch.js"></script>
    <script src="my-addon.js" defer crossorigin></script>
  </head>
  <body>
    <h3 data-t="title"></h3>
  </body>
</html>
```

```js
// my-addon.js
droplaunch.ready.then(async (info) => {
  // info: { addon, app: { version, api }, language, theme, visible, calls, events }
  const server = await droplaunch.server.status();
  droplaunch.on("server", (server) => console.log(server?.phase));
  // Something newer DropLaunch versions have: ask before you use it.
  if (droplaunch.has("chat")) droplaunch.on("chat", (m) => console.log(m.name, m.text));
});
```

`droplaunch.has(name)` says whether this DropLaunch has a call or event (`"reports.list"`, `"chat"`), so one add-on works with older and newer versions. `info.calls` and `info.events` are the whole lists.

`../_sdk/droplaunch.js` and `../_sdk/droplaunch.css` are served by DropLaunch itself: don't copy them into your add-on.

Each entry in `ui` is a page of its own. A tab and a card of the same add-on each load your scripts separately and share nothing in memory. They do share `droplaunch.storage`, and each hears what another one saved (the `storage` event).

## Calls

Every call returns a promise. A refused or failed call rejects with an `Error` whose message says why, in DropLaunch's language, and whose `code` says it for your code:

| `code` | |
|---|---|
| `denied` | The add-on lacks the permission, or is off |
| `noCall` | This DropLaunch doesn't have that call (check with `droplaunch.has`) |
| `invalid` | A bad argument: an empty command, a storage key over 200 bytes, storage full, a link that isn't `https://` |
| `busy` | Over a limit (above): try again later |
| `noServer` | No server runs, or its console isn't connected yet |
| `timeout` | The server didn't answer in time |
| `noPlugin` | DropLaunch's plugin isn't on the running server: **Bug reports** is off (`reports.teleport`) |
| `notFound` | That kit, report, player or map isn't there (anymore) |
| `notInUse` | Needs the person in your page (`ui.copy`) |
| `changed` | The file changed since you read it (`configs.write`): read it again |
| `exists` | There's a start file by that name already (`startfiles.add`): ask, then add it with `replace` |
| `failed` | Anything else: the message says what |

```js
try {
  await droplaunch.players.list();
} catch (err) {
  if (err.code === "noServer") showEmpty();
  else droplaunch.ui.toast(err.message, "error");
}
```

| Call | Answer |
|---|---|
| `droplaunch.app.info()` | `{ version, api, language }` |
| `droplaunch.server.status()` | The server (below), or `null` when none runs |
| `droplaunch.console.lines()` | The console lines DropLaunch keeps: `[{ text, kind, source, time, seq }]` |
| `droplaunch.players.list()` | Rust's `playerlist`, passed on as the game sends it. Today that's `[{ SteamID, OwnerSteamID, DisplayName, Ping, Address, ConnectedSeconds, VoiationLevel, CurrentLevel, UnspentXp, Health }]` (the game spells it "Voiation"; a Rust update can add fields). `Address` only with the `rcon` permission. DropLaunch keeps this list itself (it asks the server every 3 seconds), so calling it often costs the server nothing |
| `droplaunch.rcon.send(text)` | Sends a command like typed in DropLaunch's console: it shows there, with the server's answer |
| `droplaunch.rcon.ask(text, { timeout })` | Sends a command quietly and resolves with the server's answer (text), all of it, however long. `timeout` in ms, 1000 to 30000, 5000 by default |
| `droplaunch.server.stop(force)`, `.restart()` | Like the buttons in DropLaunch |
| `droplaunch.kits.list()` | `[{ id, name, wear, belt, main }]`. `wear`, `belt` and `main` are lists of `{ item, amount, slot }`: `item` is Rust's short name (`rifle.ak`), `slot` counts from 0 |
| `droplaunch.kits.give(kit, steamIds)` | `kit` is an id or a name. Resolves with `{ players, exact }` |
| `droplaunch.maps.list()` | DropLaunch's map list: `{ mapsDir, mapsDirExists, maps, watchedDir, watched, history, presets }` (below) |
| `droplaunch.maps.picture(map, { size })` | A map's picture as a PNG: `{ url, pixels, worldSize }`. See [The map](#the-map) |
| `droplaunch.reports.list()` | `{ map, reports, size, grid, monuments }`: the map on the server and its bug reports (below), with what's known of that map (see [The map](#the-map)) |
| `droplaunch.reports.setFixed(id, fixed)` | Marks a report fixed (`fixed` left out: `true`) or not |
| `droplaunch.reports.delete(id)` | Deletes a report |
| `droplaunch.reports.teleport(id)` | Teleports you (the server's owner, picked on Server files) in the game to where the report was made |
| `droplaunch.configs.list()` | `{ folders }`: each server folder (one per branch, the one a server runs from first) with `id` (its branch), `name`, `framework` (`"carbon"`, `"oxide"` or `"none"`), `running`, `identity` (the running server's), `identities` (every `server/<identity>` folder) and `files` (below) |
| `droplaunch.configs.read(path, folder)` | `{ path, text, modified, size }`. `folder` is a folder's `id`; left out, the first one |
| `droplaunch.configs.write(path, text, modified, folder)` | Writes a file you read, with the `modified` read gave you; resolves with `{ path, modified, size }`. If the file changed since, it isn't written over (code `changed`). A .json file has to be valid JSON. `modified` `null` makes a `server.cfg` in an identity folder that has none (nothing else is made) |
| `droplaunch.startfiles.add(name, text, { replace })` | Adds a procedural map's start file (its text, like a `.bat` with `RustDedicated` and `+server.` settings, no `+server.levelurl`) to **Your start files** in the map list, as if it was dropped on DropLaunch: it starts from there with its settings, checked like a dropped one (no owner or ban, only plain values; DropLaunch sets the RCON, the world folder and the log itself). `name` is made safe and gets `.bat`. Resolves with `{ name, replaced, inUse }` (`inUse`: it's the one chosen for the procedural map in Settings, so its new settings go in there too). One by that name is only changed with `replace: true` (else code `exists`). DropLaunch says it was added, in its own words. New in 2.1.1 |
| `droplaunch.storage.get(key, fallback)` | What the add-on saved under `key` (any JSON) |
| `droplaunch.storage.set(key, value)`, `.remove(key)`, `.keys()` | Kept in `DropLaunch-data\Add-on data\<id>.json`. 4 MB in all; `null` removes. Keys are 1 to 200 bytes. Sets made within 0.2 seconds are saved in one write (a slider that saves while it moves writes once), and `get` already sees them |
| `droplaunch.storage.flush()` | Saves the waiting sets now (they're also saved when the page goes) |
| `droplaunch.ui.toast(text, kind)` | A toast in DropLaunch, with your add-on's name in front. `kind`: `""`, `"ok"`, `"warn"`, `"error"`. A click on it shows your page (your tab, or your card) |
| `droplaunch.ui.copy(text, what)` | Copies to the clipboard and says so, with your add-on's name. Only while the person is in your page |
| `droplaunch.ui.openLink(url)` | Opens an `https://` link in the browser. Resolves with `true` when it opened. Asked first, unless its site is in `links` and the person is in your page |
| `droplaunch.ui.notify(title, body)` | A Windows notification |
| `droplaunch.ui.badge(text)` | A short text on the add-on's tab, like a count (up to 6 characters); `null` removes it |
| `droplaunch.ui.show()` | Shows the add-on's tab (`false` when the person isn't in one of your pages, a card say) |

The server (`server.status` and the `server` event) has `id`, `title`, `map` (the map file's path; `null` for a procedural map), `procgen`, `phase` (`"booting"`, `"ready"`, `"stopping"`, `"stopped"`, `"crashed"`), `rcon` (the console is connected), `port`, `connect`, `startedAt` and `readyAt` (milliseconds since 1970; `readyAt` is `null` until it's ready), and `info` (`null` until the server told it): `{ players, maxPlayers, joining, entityCount, framerate, uptime, memory, networkIn, networkOut }` (`uptime` in seconds, `memory` in MB, `networkIn` and `networkOut` in bytes a second). Commands work once `phase` is `"ready"` and `rcon` is `true`. It has a few more fields that DropLaunch uses itself; those can change, so use the ones listed here.

A console line (`console.lines` and the `console` event) has `text`, `kind`, `source`, `time` (milliseconds since 1970) and `seq`, which counts up: a line whose `seq` you've had is one you have. `kind` is `"log"`, `"warn"`, `"error"`, `"ok"` (something went well, like a report coming in), `"cmd"` (a command that was sent), `"reply"` (the server's answer to one) or `"app"` (DropLaunch's own note). `source` is `"server"`, `"map"` (loading or making the map), `"carbon"`, `"oxide"`, `"rustedit"`, `"rcon"` or `"droplaunch"`.

The map list (`maps.list`) has `maps` (the Maps folder, `mapsDir`), `watched` (the folder watched in Settings > Advanced, `watchedDir`, or `null`) and `history` (maps that were started, newest first). Each map is `{ path, name, folder, size, modified, startFile, prefabFile, outside }`: `folder` is its subfolder in the Maps folder (`""` at the top; the whole folder for a map from somewhere else), `size` is in bytes, `modified` in seconds since 1970, `startFile` and `prefabFile` are its start files once made, and `outside` means it was dropped from another folder. History entries also have `started` (seconds since 1970). `presets` are procedural maps' start files dropped on DropLaunch: `{ name, title, seed, size, copy, startFile, added }`, with `size` the world size as text and `added` in seconds since 1970.

A config file (`configs.list`) has `path` (inside the server folder, with `/`: what read and write take), `kind`, `name`, `identity`, `pluginFile`, `size` and `modified` (ms). The files there are:

| `kind` | Where | `name` |
|---|---|---|
| `server` | `server/<identity>/cfg/*.cfg` and `.json` (server.cfg, serverauto.cfg, users.cfg, bans.cfg) | the file's name; `identity` says whose |
| `framework` | `carbon/config*.json`, `oxide/*.json` | the file's name |
| `plugin` | `carbon/configs/*.json`, `oxide/config/*.json`, and one folder deeper (`carbon/configs/<plugin>/*.json`) | the plugin's (the file's name, or its folder's). `pluginFile` is its `.cs` in the plugins folder when there is one: reload it with `c.reload <name>` or `o.reload <name>` |
| `module` | `carbon/modules/<module>/config.json` | the module's (`c.loadmodule <name>` loads it again) |

Only those are listed, read or written: nothing outside them, no links or junctions that lead elsewhere, files up to 8 MB. A byte order mark at the start of a file is left out of `text` and kept when it's written. The server writes `serverauto.cfg` itself while it runs, and Carbon or Oxide read their own config at the start: say so in your page.

## Events

`droplaunch.on(name, handler)` returns a function that stops listening.

| Event | When | Data |
|---|---|---|
| `server` | Any change, including new numbers every few seconds | The server, or `null` |
| `players` | Someone joined or left (also the first list after the console connects, and everyone left when the server stops) | `{ players, joined, left }`: lists like `players.list` (without `Address`) |
| `console` | New console lines | `[{ text, kind, source, time, seq }]` |
| `chat` | A chat message on the server, one event each | `{ name, steamId, text, channel, time }`. `channel`: `"global"`, `"team"`, `"server"`, `"cards"`, `"local"`, `"clan"` or `"other"`; `time` in milliseconds since 1970. It comes from the server's own chat data, not from console lines, so a player can't fake one. A message that starts with `/` is a chat command: Carbon and Oxide take those, so they don't come as chat. To hear players, ask them to type a word without `/` |
| `report` | A new bug report came in | A report (below) |
| `reports` | The reports changed: one came in, was fixed or deleted, or the server runs another map (also when the map's size, grid or monuments became known) | `{ map, reports, size, grid, monuments }`, like `reports.list` |
| `storage` | Another page of your add-on (its tab, its card) saved or removed a key | `{ key, value }` (`value` `null`: removed) |
| `theme` | The theme changed (the SDK puts its colours on the page by itself) | `{ mode, vars }` |
| `visible` | Your page can now be seen, or not: a tab while it's in front, a card while it's unfolded and on screen. Neither while the window is minimised or Settings covers it. Poll less (or not at all) while hidden | `true` or `false` (also `info.visible`) |

A report has `id`, `n` (its number on the map: #1, #2…), `text`, `name` and `steamId` (the tester), `grid` (like `"G12"`), `x`, `y`, `z` (where they stood, in [world coordinates](#the-map)), `yaw` (which way they looked: degrees from north, clockwise) and `pitch` (up or down), `look` (what they looked at, like a prefab or `"terrain"`, or `null`), `lookAt` (`[x, y, z]` of that spot) and `lookDistance` (metres), `time` (milliseconds since 1970), `version` (the map file), `fixed` (`null`, or `{ time, version }`: when and on which map version it was marked fixed), and `repeats` with `also`: the same text sent again at the same spot (within 15 metres) while the report is open is counted on it instead of making a new one, with who sent it (`[{ name, steamId, time }]`, the last 20).

The `map` of `reports.list` is `{ key, title, version, procgen, saved }` (`saved`: when that version of the map file was saved, in milliseconds since 1970), or `null` before any server ran.

## The map

Positions (a report's `x`, `y`, `z`, the plugin's player positions below, monuments) are Rust's world coordinates in metres: `x` to the east, `z` to the north, `y` the height, with 0, 0 in the middle of the map. The world is `size` metres across, from `-size / 2` to `size / 2` both ways.

- `droplaunch.maps.picture(map, { size })` (permission `maps:pictures`) gives the map's picture: `{ url, pixels, worldSize }`. `url` is a PNG (a `data:` URL) for an `<img>` or a canvas, `pixels` wide and high, with north at the top. `map` is a `path` from `maps.list`; left out, it's the map on the server (or the one that ran last). Only maps in DropLaunch's list can be named. `size` makes it at most that many pixels wide (64 or more); left out, you get the full picture (1024 to 2048 pixels, a few MB for a big map), so ask for the size you show. Drawing a map's picture takes a few seconds the first time. It's new in DropLaunch 2.1.1: check `droplaunch.has("maps.picture")`, or ask for `">=2.1.1"` in `addon.json`.
- `droplaunch.maps.toPicture(x, z, worldSize)` gives `{ x, y }`: where a world spot is on the picture, from its top left, 0 to 1 across and down. Multiply by the size you show the picture at. `droplaunch.maps.toWorld(x, y, worldSize)` is the other way round and gives `{ x, z }`.
- `droplaunch.maps.gridName(x, z, worldSize, grid)` gives the grid square (`"G12"`) as the in-game map names it. Pass the `grid` from `reports.list`. Without it, Rust's usual 146 m squares from the top left are used: close, but the plugin measures them exactly.
- `reports.list` also has `size` (the world's size in metres), `grid` (`{ cell, cellZ, x0, z0, first }`: the squares' width and height in metres, the world position of the top left square's corner, and that square's name) and `monuments` (`[{ name, x, z }]`: the names the in-game map shows). They're `null` (or empty) until DropLaunch's plugin on the server told them (**Bug reports** on). For the picture, use its own `worldSize`: that one is always known.

```js
const pic = await droplaunch.maps.picture(undefined, { size: 1024 });
img.src = pic.url;
const { reports, grid } = await droplaunch.reports.list();
for (const r of reports) {
  const at = droplaunch.maps.toPicture(r.x, r.z, pic.worldSize);
  addPin(at.x * img.clientWidth, at.y * img.clientHeight, `${droplaunch.maps.gridName(r.x, r.z, pic.worldSize, grid)}: ${r.text}`);
}
```

## DropLaunch's plugin on the server

While **Bug reports** is on, DropLaunch puts its plugin (`DropLaunchPlaytest`) on a server with Carbon or Oxide. It adds console commands that an add-on with the `rcon` permission can send with `rcon.ask`. They only answer the server's console and RCON, not players. Without the plugin the server says it doesn't know the command, so check the answer (an answer that isn't JSON or doesn't start with `DLTP`/`DLKIT` means the plugin isn't there).

| Command | What it does and answers |
|---|---|
| `droplaunch.players` | Everyone on the server and where: `{ v, size, grid, players: [{ id, name, x, y, z, yaw, sleeping, dead }] }`. Read it with `droplaunch.parseJson`. `v` is the answer's version (1) |
| `droplaunch.tp <steamid> <x> <y> <z> [yaw]` | Teleports a player to that spot: `DLTP ok`, `DLTP not-found`, `DLTP dead` or `DLTP usage` |
| `droplaunch.tpto <steamid or *> <x> <z>` | Teleports a player, or everyone (`*`), to the ground (or water) at that spot of the map: `DLTP ok <how many>`, `DLTP not-found` or `DLTP usage` |
| `droplaunch.tell <steamid> <text>` | A chat message to one player, after "DropLaunch:". No answer |
| `droplaunch.monuments` | `{ monuments: [{ name, x, z }] }`: the monuments the in-game map names |
| `droplaunch.items` | `{ items: [{ s, n, c, st }] }`: every item's short name, English name, category and stack size |
| `droplaunch.givekit <steamid or *> <slots>` | Puts items in players' wear, belt and inventory. `slots` is like `w:0:hat.wolf:1;b:0:rifle.ak:1;m:3:ammo.rifle:128` (`w`, `b` or `m`, the slot, the short name, the amount). Answers `DLKIT ok <players> <items>`, `DLKIT not-found` or `DLKIT usage`. `kits.give` does this for DropLaunch's kits |

The plugin comes with DropLaunch, and these commands are what DropLaunch itself uses: they stay as they are within a version of the answer (`v`).

Other Carbon and Oxide plugins (not add-ons) can work with bug reports through the plugin's hooks; see the top of [`DropLaunchPlaytest.cs`](../src-tauri/src/playtest/DropLaunchPlaytest.cs).

## Helpers in the page

These run inside your page and need no permission:

- `droplaunch.ui.menu(x, y, items)`: a right-click menu. Items are `{ label, run, danger, disabled, items }` (`items` makes a submenu) or `"sep"` for a line.
- `droplaunch.ui.form({ title, text, fields, ok, cancel, danger })`: a dialog that resolves with `{ name: value }` or `null`. Fields are `{ name, label, type: "text" | "select" | "textarea", value, placeholder, options: [{ value, label }] }`.
- `droplaunch.ui.confirm({ title, text, ok, cancel, danger })` resolves with `true` or `false`, and `droplaunch.ui.prompt({ title, value })` with the text or `null`.
- `droplaunch.quote(value)`: one console argument in quotes (quotes inside become `'`). Use it for names and reasons: ``rcon.ask(`kick ${droplaunch.quote(id)} ${droplaunch.quote(reason)}`)``.
- `droplaunch.parseJson(text)`: `JSON.parse` for server answers. Numbers too long for JavaScript (SteamIDs) come back as text instead of being rounded.
- `droplaunch.t(key, vars)` and `data-t`, `data-t-title`, `data-t-placeholder` attributes: texts from `lang/en.json` (`{ "key": "Text with {name}" }`), and from `lang/<code>.json` when DropLaunch uses that language. Missing keys fall back to English.

`droplaunch.css` gives the page DropLaunch's look and theme colours: `.dl-btn` (`primary`, `danger`, `ghost`, `small`), `.dl-input`, `.dl-check`, `.dl-card`, `.dl-badge` (`ok`, `warn`, `danger`), `.dl-tabs`, `.dl-table-wrap` with `.dl-table` (`th[data-sort]` with `aria-sort`, `tr.selected`, `td.num`) and `.dl-empty`. The colours are CSS variables like `var(--accent)`, `var(--text-strong)` and `rgb(var(--danger-rgb) / 0.2)`.

## What a page can't do

The page runs in a sandboxed frame with its own strict content policy:

- No scripts except files from its own folder and `../_sdk/`: no inline `<script>`, no `eval`. Inline styles are fine.
- Connections only to its own files, plus the websites in `network` with the `network` permission.
- No `localStorage`, cookies or IndexedDB (use `droplaunch.storage`), no `alert`/`confirm`/`prompt` (use `droplaunch.ui`), no popups, no workers, no frames inside it. Its frame can't leave DropLaunch's add-on pages.
- No way into DropLaunch's window, Tauri, files or Windows: only the calls above.

What that does and doesn't promise: the sandbox keeps add-ons away from the PC and from the parts of DropLaunch they didn't ask for. It doesn't make every add-on harmless. With `rcon` an add-on can do anything on the server, and the browser engine can't fully stop a page from reaching the internet (WebRTC isn't covered by content policies). Add-ons are trusted code, like Carbon and Oxide plugins.

## Sharing it

```
py pack_addon.py my-addon
```

This makes `my-addon-<version>.dladdon`: a zip with `addon.json` at the top. People drop it on DropLaunch or its exe, or use Settings → Add-ons → Add an add-on. A `.dladdon` put next to DropLaunch.exe or in the Add-ons folder is listed in Settings → Add-ons to add (a newer version of one that's added, as an update). A `.dladdon` holds at most 2000 files and 64 MB.

**Add-ons to download.** Settings → Add-ons → Add-ons to download lists the add-ons in [`download`](download) on DropLaunch's GitHub page. Each one there is signed with DropLaunch's release key, like its updates: DropLaunch shows only what that key signed, downloads one only when asked, checks it's the signed file, and adds it with the same dialog as any other. Share your own as a `.dladdon` file.

To update it, raise `version` and share the new file. DropLaunch shows "Update … from 0.1.0 to 0.2.0?" and keeps what the add-on saved. What the new version may do that the old one couldn't (a permission, a `network` address, a `links` site) is marked **New:** in that dialog. When the `name` or `author` isn't the same as the installed one's, the dialog warns that it replaces that add-on and gets what it saved: keep both the same in your updates.
