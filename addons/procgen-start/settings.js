"use strict";
// What the page knows about Rust's settings. Labels and help are in lang/en.json (set.<name> and
// set.<name>.help). Every setting has a group (its card) and a type: bool (a switch), number, text
// or choice. `rust` is Rust's own value: a setting left at it stays out of the start file, so the
// file says only what differs. `basic` ones always show in their card; the others are added from
// the card's "More ... settings" list. Anything else can be added as your own setting.

/** The cards, in order. "map" and "more" are drawn by maker.js itself. */
const GROUPS = ["map", "server", "gameplay", "world", "more"];

const SETTINGS = [
  // Server: how it shows in Rust's server list.
  { name: "server.hostname", group: "server", type: "text", basic: true, rust: "", max: 64, wide: true },
  { name: "server.description", group: "server", type: "text", basic: true, rust: "", max: 200, wide: true, long: true },
  { name: "server.maxplayers", group: "server", type: "number", basic: true, rust: null, value: 10, min: 1, max: 500 },
  { name: "server.tags", group: "server", type: "text", rust: "", max: 100 },
  { name: "server.url", group: "server", type: "text", rust: "", max: 200, placeholder: "https://" },
  { name: "server.headerimage", group: "server", type: "text", rust: "", max: 200, placeholder: "https://" },
  { name: "server.logoimage", group: "server", type: "text", rust: "", max: 200, placeholder: "https://" },
  { name: "server.saveinterval", group: "server", type: "number", rust: 600, min: 30, max: 86400 },
  { name: "server.idlekick", group: "server", type: "number", rust: 30, min: 0, max: 1440 },
  { name: "server.globalchat", group: "server", type: "bool", rust: true },
  { name: "fps.limit", group: "server", type: "number", rust: 256, min: 10, max: 1000 },

  // Gameplay: how the game plays.
  { name: "server.pve", group: "gameplay", type: "bool", basic: true, rust: false },
  { name: "server.radiation", group: "gameplay", type: "bool", basic: true, rust: true },
  { name: "decay.scale", group: "gameplay", type: "choice", basic: true, rust: "1", choices: ["1", "0.5", "0"] },
  { name: "decay.upkeep", group: "gameplay", type: "bool", basic: true, rust: true },
  { name: "craft.instant", group: "gameplay", type: "bool", basic: true, rust: false },
  { name: "server.stability", group: "gameplay", type: "bool", basic: true, rust: true },
  { name: "antihack.enabled", group: "gameplay", type: "bool", basic: true, rust: true },

  // World: what happens on the map by itself.
  { name: "ai.think", group: "world", type: "bool", basic: true, rust: true },
  { name: "cargoship.event_enabled", group: "world", type: "bool", rust: true },
  { name: "bradley.enabled", group: "world", type: "bool", rust: true },
  { name: "baseboat.generate_paths", group: "world", type: "bool", rust: true },
  { name: "xmas.enabled", group: "world", type: "bool", rust: false },
];

// A card with just one more setting shows it with the others: a list of one is no use.
for (const group of GROUPS) {
  const more = SETTINGS.filter((s) => s.group === group && !s.basic);
  if (more.length === 1) more[0].basic = true;
}

/** "Quiet testing" (the World card): DropLaunch's prefab test mode, for a procedural map. */
const QUIET = [
  ["cargoship.event_enabled", "false"],
  ["baseboat.generate_paths", "false"],
  ["ai.ocean_patrol_path_iterations", "0"],
  ["server.events", "false"],
  ["antihack.terrain_protection", "0"],
];

/** The map's own: the Map card has them. */
const MAP_ARGS = ["server.level", "server.seed", "server.worldsize"];

/** DropLaunch sets these itself when it starts a start file of yours (it leaves the file's out). */
const DROPLAUNCH_ARGS = ["server.levelurl", "server.identity", "logfile"];
const DROPLAUNCH_GROUPS = ["rcon."];

/** No start file brings these (DropLaunch leaves them out): who's an admin, bans and kicks, and
 * where plugins load from. */
const NEVER = ["ownerid", "moderatorid", "removeowner", "removemoderator", "ban", "banid", "unban", "kick", "kickall", "quit", "restart", "oxide.directory"];
const NEVER_GROUPS = ["harmony."];
