"use strict";
// Start file maker: a procedural map's start file from settings in groups (settings.js), with a
// live preview. "Add to map list" hands it to DropLaunch (startfiles.add), which keeps it in Your
// start files and starts it from there with its settings. The draft and the files made here are
// kept in the add-on's storage.

const $ = (id) => document.getElementById(id);
const t = (key, vars) => droplaunch.t(key, vars);

/** DropLaunch's own procedural map. */
const DEFAULT_SEED = 1184645116;
const DEFAULT_SIZE = 3000;
const MAX_SEED = 2147483647;
const MIN_SIZE = 1000;
const MAX_SIZE = 6000;
const SIZES = [
  ["small", 2000],
  ["medium", 3500],
  ["large", 4500],
];
const LEVELS = { procgen: "Procedural Map", barren: "Barren" };
/** One of Rust's grid squares, in metres. */
const CELL = 146.3;
/** What a start file's values can't have (DropLaunch leaves a value with them out). */
const BAD = /["%$`^&|<>!\r\n]/g;
const HAS_BAD = /["%$`^&|<>!\r\n]/;
/** A `+name value` argument, like DropLaunch reads them. */
const ARG = /(?:^|\s)\+([A-Za-z][A-Za-z0-9_.]*)[ \t]+(?:"([^"\r\n]*)"|([^\s"^]+))/g;
const MADE_KEPT = 12;

const known = (name) => SETTINGS.find((s) => s.name === name);

function fresh() {
  const basic = {};
  for (const s of SETTINGS) if (s.basic) basic[s.name] = s.value ?? s.rust;
  return { name: "", level: "procgen", seed: DEFAULT_SEED, size: DEFAULT_SIZE, quiet: false, basic, added: [] };
}

/** A saved draft, with anything missing (an older version of this page) filled in. */
function restore(saved) {
  const f = fresh();
  if (!saved || typeof saved !== "object") return f;
  const added = Array.isArray(saved.added) ? saved.added.filter((a) => a && typeof a.name === "string" && /^[a-z][a-z0-9_.]*$/.test(a.name)) : [];
  const basic = { ...f.basic, ...(saved.basic && typeof saved.basic === "object" ? saved.basic : {}) };
  // One added from a card's list that the card shows itself now goes in with the others.
  for (const a of added) if (known(a.name)?.basic) basic[a.name] = a.value;
  return {
    ...f,
    name: typeof saved.name === "string" ? saved.name : "",
    level: LEVELS[saved.level] ? saved.level : "procgen",
    seed: Number.isInteger(saved.seed) ? saved.seed : f.seed,
    size: Number.isInteger(saved.size) ? saved.size : f.size,
    quiet: !!saved.quiet,
    basic,
    added: added.filter((a) => !known(a.name)?.basic),
  };
}

let state = fresh();
/** Files made here, newest first: [{ file, state, time }]. */
let made = [];
const clone = (v) => JSON.parse(JSON.stringify(v));

// ---------------------------------------------------------------- small helpers

function el(tag, props = {}, ...kids) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (value == null || value === false) continue;
    if (key === "text") node.textContent = value;
    else if (key === "class") node.className = value;
    else if (key.startsWith("on")) node.addEventListener(key.slice(2), value);
    else node.setAttribute(key, value === true ? "" : String(value));
  }
  node.append(...kids.flat(Infinity).filter((k) => k != null && k !== false));
  return node;
}

const ICONS = {
  map: "M2 4.2 6 2.5l4 1.7 4-1.7v9.3L10 13.5l-4-1.7-4 1.7zM6 2.5v9.3M10 4.2v9.3",
  server: "M2.5 2.5h11v4.5h-11zM2.5 9h11v4.5h-11zM5 4.75h.01M5 11.25h.01M8 4.75h3M8 11.25h3",
  gameplay: "M8 1.8l5.2 2v3.9c0 3.2-2.2 5.4-5.2 6.5-3-1.1-5.2-3.3-5.2-6.5V3.8z",
  world: "M8 1.8a6.2 6.2 0 1 0 0 12.4A6.2 6.2 0 0 0 8 1.8zM1.8 8h12.4M8 1.8c1.8 1.7 2.6 3.8 2.6 6.2S9.8 12.5 8 14.2C6.2 12.5 5.4 10.4 5.4 8S6.2 3.5 8 1.8z",
  more: "M3 4h6M12 4h1M3 8h1M7 8h6M3 12h7M13 12h0M10.5 2.5v3M5.5 6.5v3M11.5 10.5v3",
  plus: "M8 3v10M3 8h10",
  close: "M4 4l8 8M12 4l-8 8",
  dice: "M3 3h10v10H3zM6 6h.01M10 6h.01M8 8h.01M6 10h.01M10 10h.01",
};

function icon(name) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", ICONS[name] ?? ICONS.more);
  svg.append(path);
  return svg;
}

/** Text a start file can have: the characters it can't are taken out (and said). */
function clean(text) {
  const raw = String(text ?? "");
  const gone = [...new Set(raw.match(BAD) ?? [])].filter((c) => c !== "\r" && c !== "\n");
  return { value: raw.replace(BAD, " ").replace(/\s+/g, " ").trim(), gone };
}

const plain = (value) => String(value).length <= 200 && !HAS_BAD.test(String(value));

/** DropLaunch's name for the file: letters, digits, '-' and '_' (startfile.rs `made_name`). */
function safeName(name) {
  let stem = String(name ?? "").trim().split(/[\\/]/).pop();
  const dot = stem.lastIndexOf(".");
  if (dot > 0) stem = stem.slice(0, dot);
  let out = "";
  for (const c of stem) {
    if (/[A-Za-z0-9-]/.test(c)) out += c;
    else if (!out.endsWith("_")) out += "_";
  }
  out = out.replace(/^_+|_+$/g, "").slice(0, 48);
  return `${out || "map"}.bat`;
}

function fileName() {
  const host = clean(state.basic["server.hostname"]).value;
  // Nothing typed and no server name: the map's seed and size (DropLaunch puts procgen_ before it).
  const map = `${state.level === "barren" ? "barren_" : ""}${clampSeed(state.seed)}_${clampSize(state.size)}`;
  return safeName(state.name.trim() || host || map);
}

/** The server folder (identity) DropLaunch runs it in, from the file's name (startfile.rs `key_for`). */
function folderName() {
  let key = `procgen_${fileName().replace(/\.bat$/, "")}`;
  if (key.toLowerCase() === "procgen_server" || key.toLowerCase().endsWith("_prefab")) key += "_file";
  return `droplaunch_${key}`;
}

/** Your own setting's value: true or false is a switch, anything else as typed. */
const ownValue = (value) => (/^(true|false)$/i.test(value) ? value.toLowerCase() === "true" : value);

function boolOf(value) {
  if (/^(1|true|yes|on)$/i.test(value)) return true;
  if (/^(0|false|no|off)$/i.test(value)) return false;
  return null;
}

function droplaunchSets(name) {
  return DROPLAUNCH_ARGS.includes(name) || DROPLAUNCH_GROUPS.some((g) => name.startsWith(g));
}

function never(name) {
  const command = name.startsWith("global.") ? name.slice(7) : name;
  return NEVER.includes(command) || NEVER_GROUPS.some((g) => name.startsWith(g));
}

// ---------------------------------------------------------------- the start file

/** The value a setting goes in the file with, or null (left out). `issues` gets why. */
function valueOf(s, value, explicit, issues) {
  const label = s.basic || known(s.name) ? t(`set.${s.name}`) : s.name;
  switch (s.type) {
    case "bool":
      if (typeof value !== "boolean") return null;
      return explicit || value !== s.rust ? String(value) : null;
    case "number": {
      if (value === "" || value == null) return null;
      const n = Number(value);
      if (!Number.isFinite(n) || (s.min != null && n < s.min) || (s.max != null && n > s.max)) {
        issues.push(t("issue.number", { field: label, min: s.min ?? "", max: s.max ?? "" }));
        return null;
      }
      return explicit || s.rust == null || n !== s.rust ? String(n) : null;
    }
    case "choice":
      return explicit || String(value) !== s.rust ? String(value) : null;
    default: {
      const { value: text, gone } = clean(value);
      if (gone.length) issues.push(t("issue.stripped", { field: label, chars: gone.join(" ") }));
      return text ? text : null;
    }
  }
}

/** The file's settings, in order: [[name, value, quoted]]. A later one takes an earlier one's place. */
function settings(issues = []) {
  const out = new Map();
  const put = (name, value, quoted = false) => out.set(name, [name, value, quoted]);
  put("server.level", LEVELS[state.level], true);
  put("server.seed", String(clampSeed(state.seed)));
  put("server.worldsize", String(clampSize(state.size)));
  for (const s of SETTINGS) {
    if (!s.basic) continue;
    const value = valueOf(s, state.basic[s.name], false, issues);
    if (value != null) put(s.name, value, s.type === "text");
  }
  if (state.quiet) for (const [name, value] of QUIET) put(name, value);
  for (const a of state.added) {
    const s = known(a.name) ?? { name: a.name, type: "own" };
    const value = valueOf(s, a.value, true, issues);
    // Text the page knows is quoted (names, links); your own are as you typed them (quoted when
    // they have a space).
    if (value != null) put(a.name, value, s.type === "text");
  }
  return [...out.values()];
}

const clampSeed = (n) => Math.min(MAX_SEED, Math.max(0, Math.round(Number(n) || 0)));
const clampSize = (n) => Math.min(MAX_SIZE, Math.max(MIN_SIZE, Math.round(Number(n) || DEFAULT_SIZE)));
const quote = (value, quoted) => (quoted || value === "" || /\s/.test(value) ? `"${value}"` : value);

/** Unquoted batch text (the window's title): the command characters escaped. */
const batBare = (text) => text.replace(/%/g, "%%").replace(/[\^&|<>]/g, "^$&");

function startFile(issues = []) {
  const args = settings(issues);
  const host = clean(state.basic["server.hostname"]).value || t("file.titleDefault");
  const level = LEVELS[state.level];
  // DropLaunch sets the identity itself; this one is the same folder, so it's the same world
  // without DropLaunch too.
  args.push(["server.identity", folderName(), true]);
  const lines = [
    "@echo off",
    `rem ${t("file.rem1", { level, seed: clampSeed(state.seed), size: clampSize(state.size) })}`,
    `rem ${t("file.rem2")}`,
    `rem ${t("file.rem3")}`,
    `title ${batBare(host)}`,
    'cd /d "%~dp0"',
    '"%~dp0RustDedicated.exe" -batchmode ^',
    ...args.map(([name, value, quoted], i) => ` +${name} ${quote(value, quoted)}${i < args.length - 1 ? " ^" : ""}`),
    "pause",
  ];
  // Names with letters outside ASCII need the UTF-8 code page (DropLaunch's own do the same).
  if (lines.some((l) => /[^\x00-\x7f]/.test(l))) lines.splice(1, 0, "chcp 65001 >nul");
  return { text: lines.join("\r\n") + "\r\n", count: args.length - 1 };
}

// ---------------------------------------------------------------- controls

function control(s, value, set, label) {
  switch (s.type) {
    case "bool": {
      const input = el("input", { type: "checkbox", role: "switch", "aria-label": label });
      input.checked = value === true;
      input.addEventListener("change", () => set(input.checked));
      return el("label", { class: "switch" }, input, el("span", { class: "track" }));
    }
    case "number": {
      const input = el("input", { class: "dl-input num", type: "number", min: s.min, max: s.max, "aria-label": label });
      input.value = value ?? "";
      input.addEventListener("input", () => set(input.value === "" ? "" : Number(input.value)));
      return input;
    }
    case "choice": {
      const select = el(
        "select",
        { class: "dl-input", "aria-label": label },
        s.choices.map((c) => el("option", { value: c, text: t(`choice.${s.name}.${c}`) })),
      );
      select.value = String(value);
      select.addEventListener("change", () => set(select.value));
      return select;
    }
    default: {
      const input = el(s.long ? "textarea" : "input", { class: "dl-input text", placeholder: s.placeholder, maxlength: s.max ?? 200, rows: s.long ? 2 : null, spellcheck: "false", "aria-label": label });
      input.value = value ?? "";
      input.addEventListener("input", () => set(input.value));
      return input;
    }
  }
}

function removeButton(name) {
  return el("button", { type: "button", class: "icon-btn", title: t("remove"), "aria-label": t("remove"), onclick: () => removeAdded(name) }, icon("close"));
}

/** A setting's row: what it is on the left, its control on the right. */
function row(s, value, set, { removable = false, label, help } = {}) {
  label ??= t(`set.${s.name}`);
  help ??= t(`set.${s.name}.help`);
  return el(
    "div",
    { class: `row${s.wide ? " wide" : ""}`, "data-name": s.name },
    el("div", { class: "what" }, el("div", { class: "label" }, el("span", { text: label }), el("code", { class: "name", text: s.name })), help ? el("div", { class: "help", text: help }) : null),
    el("div", { class: "control" }, control(s, value, set, label), removable ? removeButton(s.name) : null),
  );
}

function card(id, ...body) {
  return el(
    "section",
    { class: "dl-card group", "data-group": id },
    el("header", {}, el("span", { class: "group-icon" }, icon(id)), el("div", {}, el("h3", { text: t(`group.${id}`) }), el("p", { class: "blurb", text: t(`group.${id}.help`) }))),
    ...body,
  );
}

// ---------------------------------------------------------------- the cards

function mapCard() {
  const levelHelp = el("p", { class: "help level-help", text: t(`level.${state.level}.help`) });
  const levels = el(
    "div",
    { class: "dl-tabs", role: "tablist", "aria-label": t("level") },
    Object.keys(LEVELS).map((id) =>
      el("button", {
        type: "button",
        role: "tab",
        "aria-selected": String(state.level === id),
        text: t(`level.${id}`),
        onclick: (e) => {
          state.level = id;
          for (const b of levels.children) b.setAttribute("aria-selected", String(b === e.currentTarget));
          levelHelp.textContent = t(`level.${id}.help`);
          changed();
        },
      }),
    ),
  );

  const seed = el("input", { class: "dl-input num seed", type: "number", min: 0, max: MAX_SEED, "aria-label": t("seed") });
  seed.value = state.seed;
  seed.addEventListener("input", () => {
    state.seed = seed.value === "" ? 0 : Math.round(Number(seed.value));
    changed();
  });
  const random = el(
    "button",
    {
      type: "button",
      class: "dl-btn small",
      title: t("seed.random.title"),
      onclick: () => {
        state.seed = crypto.getRandomValues(new Uint32Array(1))[0] % MAX_SEED;
        seed.value = state.seed;
        changed();
      },
    },
    icon("dice"),
    el("span", { text: t("seed.random") }),
  );

  const range = el("input", { class: "size-range", type: "range", min: MIN_SIZE, max: MAX_SIZE, step: 50, "aria-label": t("size") });
  const number = el("input", { class: "dl-input num", type: "number", min: MIN_SIZE, max: MAX_SIZE, step: 50, "aria-label": t("size") });
  const info = el("div", { class: "size-info" });
  const chips = SIZES.map(([id, size]) => el("button", { type: "button", class: "chip", "data-size": size, onclick: () => setSize(size) }, el("b", { text: t(`size.${id}`) }), el("span", { text: String(size) })));
  function showSize() {
    const size = clampSize(state.size);
    range.value = size;
    if (document.activeElement !== number) number.value = state.size;
    const squares = Math.round(size / CELL);
    info.textContent = t("size.info", { km: (size / 1000).toFixed(1), squares });
    for (const c of chips) c.setAttribute("aria-pressed", String(Number(c.dataset.size) === size));
  }
  function setSize(size) {
    state.size = size;
    number.value = size;
    showSize();
    changed();
  }
  range.addEventListener("input", () => setSize(Number(range.value)));
  number.addEventListener("input", () => {
    state.size = number.value === "" ? DEFAULT_SIZE : Math.round(Number(number.value));
    showSize();
    changed();
  });
  number.addEventListener("change", () => setSize(clampSize(number.value)));
  showSize();

  return card(
    "map",
    el(
      "div",
      { class: "rows" },
      el("div", { class: "row wide" }, el("div", { class: "what" }, el("div", { class: "label" }, el("span", { text: t("level") }), el("code", { class: "name", text: "server.level" }))), el("div", { class: "control" }, levels, levelHelp)),
      el(
        "div",
        { class: "row" },
        el("div", { class: "what" }, el("div", { class: "label" }, el("span", { text: t("seed") }), el("code", { class: "name", text: "server.seed" })), el("div", { class: "help", text: t("seed.help") })),
        el("div", { class: "control" }, seed, random),
      ),
      el(
        "div",
        { class: "row wide" },
        el("div", { class: "what" }, el("div", { class: "label" }, el("span", { text: t("size") }), el("code", { class: "name", text: "server.worldsize" })), el("div", { class: "help", text: t("size.help") })),
        el("div", { class: "control size" }, el("div", { class: "size-line" }, range, number), el("div", { class: "size-line" }, el("div", { class: "chips" }, chips), info)),
      ),
    ),
  );
}

/** Server, Gameplay or World: its settings, the ones added to it, and the list to add more. */
function groupCard(id) {
  const rows = [];
  for (const s of SETTINGS.filter((s) => s.group === id && s.basic)) {
    rows.push(
      row(s, state.basic[s.name], (v) => {
        state.basic[s.name] = v;
        changed();
      }),
    );
  }
  if (id === "world") {
    const quiet = { name: "quiet", type: "bool" };
    const r = row(
      quiet,
      state.quiet,
      (v) => {
        state.quiet = v;
        changed();
      },
      { label: t("quiet"), help: t("quiet.help") },
    );
    r.querySelector(".name").textContent = t("quiet.what");
    r.querySelector("input").setAttribute("aria-label", t("quiet"));
    rows.push(r);
  }
  for (const a of state.added) {
    const s = known(a.name);
    if (s?.group !== id) continue;
    rows.push(row(s, a.value, (v) => setAdded(a.name, v), { removable: true }));
  }
  const left = SETTINGS.filter((s) => s.group === id && !s.basic && !state.added.some((a) => a.name === s.name));
  const picker = el(
    "div",
    { class: "picker", hidden: true },
    left.map((s) => el("button", { type: "button", class: "pick", onclick: () => addSetting(s.name, initial(s)) }, el("b", { text: t(`set.${s.name}`) }), el("code", { text: s.name }), el("small", { text: t(`set.${s.name}.help`) }))),
  );
  const more = left.length
    ? el(
        "button",
        {
          type: "button",
          class: "dl-btn ghost small more-btn",
          "aria-expanded": "false",
          onclick: (e) => {
            picker.hidden = !picker.hidden;
            e.currentTarget.setAttribute("aria-expanded", String(!picker.hidden));
          },
        },
        icon("plus"),
        el("span", { text: t(`more.${id}`) }),
      )
    : null;
  return card(id, el("div", { class: "rows" }, rows), more, picker);
}

/** Your own settings: anything Rust has that the cards don't. */
function moreCard() {
  const own = state.added.filter((a) => !known(a.name));
  const rows = own.map((a) => row({ name: a.name, type: typeof a.value === "boolean" ? "bool" : "own" }, a.value, (v) => setAdded(a.name, v), { removable: true, label: a.name, help: "" }));
  for (const r of rows) r.classList.add("own");
  const name = el("input", { class: "dl-input own-name", placeholder: t("own.name"), spellcheck: "false", maxlength: 80, "aria-label": t("own.name.label"), list: "known-names" });
  const value = el("input", { class: "dl-input own-value", placeholder: t("own.value"), spellcheck: "false", maxlength: 200, "aria-label": t("own.value.label") });
  const problem = el("p", { class: "problem", hidden: true });
  const add = () => {
    const n = name.value.trim().replace(/^\+/, "").toLowerCase();
    const v = value.value.trim();
    const why = ownProblem(n, v);
    problem.hidden = !why;
    problem.textContent = why;
    if (why) return;
    const s = known(n);
    // One the cards know goes in its card, with its own control.
    addSetting(n, s ? coerce(s, v) ?? initial(s) : ownValue(v));
  };
  for (const input of [name, value]) input.addEventListener("keydown", (e) => e.key === "Enter" && add());
  const names = el(
    "datalist",
    { id: "known-names" },
    SETTINGS.filter((s) => !s.basic).map((s) => el("option", { value: s.name, label: t(`set.${s.name}`) })),
  );
  return card(
    "more",
    rows.length ? el("div", { class: "rows" }, rows) : null,
    el("div", { class: "own-form" }, name, value, el("button", { type: "button", class: "dl-btn", onclick: add }, icon("plus"), el("span", { text: t("own.add") }))),
    problem,
    names,
  );
}

function ownProblem(name, value) {
  if (!/^[a-z][a-z0-9_.]*$/.test(name)) return t("own.badName");
  if (MAP_ARGS.includes(name)) return t("own.inMap");
  const basic = SETTINGS.find((s) => s.basic && s.name === name);
  if (basic) return t("own.above", { group: t(`group.${basic.group}`) });
  if (state.added.some((a) => a.name === name)) return t("own.twice");
  if (droplaunchSets(name)) return t("own.droplaunch");
  if (never(name)) return t("own.never");
  if (!value) return t("own.noValue");
  if (!plain(value)) return t("own.badValue");
  return "";
}

/** A setting added from a list starts at what you'd add it for: a switch the other way round. */
function initial(s) {
  if (s.type === "bool") return !s.rust;
  if (s.type === "number") return s.rust ?? s.min ?? 0;
  if (s.type === "choice") return s.rust;
  return "";
}

function coerce(s, value) {
  if (s.type === "bool") return boolOf(value);
  if (s.type === "number") return Number.isFinite(Number(value)) && value !== "" ? Number(value) : null;
  if (s.type === "choice") return s.choices.find((c) => Number(c) === Number(value)) ?? null;
  return String(value);
}

function addSetting(name, value) {
  state.added = state.added.filter((a) => a.name !== name);
  state.added.push({ name, value });
  renderForm();
  changed();
  // Where it went: a card above for one the page knows, this card for your own.
  const target = document.querySelector(`.row[data-name="${name}"]`);
  target?.classList.add("new");
  target?.scrollIntoView({ block: "nearest" });
  target?.querySelector("input, select, textarea")?.focus();
}

function setAdded(name, value) {
  const a = state.added.find((x) => x.name === name);
  if (a) a.value = value;
  changed();
}

function removeAdded(name) {
  state.added = state.added.filter((a) => a.name !== name);
  renderForm();
  changed();
}

function renderForm() {
  const form = $("form");
  const top = form.scrollTop;
  form.replaceChildren(
    el("div", { class: "intro" }, el("h2", { text: t("title") }), el("p", { text: t("intro") })),
    mapCard(),
    groupCard("server"),
    groupCard("gameplay"),
    groupCard("world"),
    moreCard(),
  );
  form.scrollTop = top;
}

// ---------------------------------------------------------------- the preview

let saveTimer = 0;

/** Something changed: the preview, the marks on changed settings, the draft. */
function changed() {
  const issues = [];
  const { text, count } = startFile(issues);
  showCode(text);
  const file = fileName();
  $("saved-as").textContent = t("file.savedAs", { name: file, folder: folderName() });
  $("summary").replaceChildren(
    el("span", { class: "dl-badge", text: t(`level.${state.level}`) }),
    el("span", { class: "dl-badge", text: t("summary.size", { km: (clampSize(state.size) / 1000).toFixed(1) }) }),
    el("span", { class: "dl-badge", text: t("summary.seed", { seed: clampSeed(state.seed) }) }),
    el("span", { class: "dl-badge ok", text: t("summary.count", { n: count }) }),
  );
  $("issues").replaceChildren(...issues.map((i) => el("li", { text: i })));
  $("issues").hidden = !issues.length;
  // The settings that go in the file (not at Rust's own value) get a mark.
  const inFile = new Set(settings().map(([name]) => name));
  for (const r of document.querySelectorAll(".row[data-name]")) {
    const name = r.dataset.name;
    r.classList.toggle("changed", name === "quiet" ? state.quiet : inFile.has(name) && !MAP_ARGS.includes(name));
  }
  $("status").hidden = true;
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => droplaunch.storage.set("draft", state), 300);
}

function showCode(text) {
  const lines = text.replace(/\r\n$/, "").split("\r\n");
  $("code").replaceChildren(
    ...lines.map((line) => {
      if (/^rem\b/.test(line) || line === "@echo off" || /^chcp\b/.test(line)) return el("div", { class: "rem", text: line });
      const div = el("div");
      let at = 0;
      for (const m of line.matchAll(/(\+[A-Za-z][A-Za-z0-9_.]*)|("[^"]*")/g)) {
        if (m.index > at) div.append(line.slice(at, m.index));
        div.append(el("span", { class: m[1] ? "arg" : "val", text: m[0] }));
        at = m.index + m[0].length;
      }
      div.append(line.slice(at));
      return div;
    }),
  );
}

function status(text, kind = "ok") {
  const s = $("status");
  s.textContent = text;
  s.className = `status ${kind}`;
  s.hidden = false;
}

// ---------------------------------------------------------------- actions

async function addToList() {
  const button = $("add");
  const { text } = startFile();
  const name = fileName();
  button.disabled = true;
  try {
    let result;
    try {
      result = await droplaunch.startfiles.add(name, text);
    } catch (err) {
      if (err.code !== "exists") throw err;
      const yes = await droplaunch.ui.confirm({ title: t("replace.title", { name }), text: t("replace.text", { name }), ok: t("replace.ok"), cancel: t("cancel") });
      if (!yes) return;
      result = await droplaunch.startfiles.add(name, text, { replace: true });
    }
    status([t(result.replaced ? "replaced" : "added", { name: result.name }), result.inUse ? t("added.inUse") : ""].filter(Boolean).join(" "));
    remember(result.name);
  } catch (err) {
    status(err.message ?? String(err), "error");
  } finally {
    button.disabled = false;
  }
}

function remember(file) {
  made = [{ file, state: clone(state), time: Date.now() }, ...made.filter((m) => m.file !== file)].slice(0, MADE_KEPT);
  droplaunch.storage.set("made", made);
  showMade();
}

function showMade() {
  const select = $("made");
  select.replaceChildren(el("option", { value: "", text: t("made.pick") }), ...made.map((m, i) => el("option", { value: String(i), text: m.file })));
  select.value = "";
  select.hidden = !made.length;
}

function openMade() {
  const m = made[Number($("made").value)];
  $("made").value = "";
  if (!m) return;
  load(restore(m.state));
  status(t("made.opened", { name: m.file }));
}

async function copy() {
  try {
    await droplaunch.ui.copy(startFile().text, t("copy.what"));
  } catch (err) {
    status(err.message ?? String(err), "error");
  }
}

/** A start file pasted in: its settings in their cards, the rest under your own. */
async function paste() {
  const answer = await droplaunch.ui.form({ title: t("paste.title"), text: t("paste.text"), fields: [{ name: "text", type: "textarea", placeholder: t("paste.placeholder") }], ok: t("paste.ok"), cancel: t("cancel") });
  if (!answer) return;
  const all = new Map();
  for (const m of answer.text.matchAll(ARG)) all.set(m[1].toLowerCase(), m[2] ?? m[3]);
  if (!all.size) return status(t("paste.none"), "error");
  if (all.has("server.levelurl")) return status(t("paste.customMap"), "error");
  const next = fresh();
  next.name = state.name;
  if (all.has("server.level")) next.level = /barren/i.test(all.get("server.level")) ? "barren" : "procgen";
  if (Number.isFinite(Number(all.get("server.seed")))) next.seed = clampSeed(all.get("server.seed"));
  if (Number.isFinite(Number(all.get("server.worldsize")))) next.size = clampSize(all.get("server.worldsize"));
  const mapRead = MAP_ARGS.filter((name) => all.has(name)).length;
  for (const name of MAP_ARGS) all.delete(name);
  if (QUIET.every(([n, v]) => all.get(n)?.toLowerCase() === v)) {
    next.quiet = true;
    for (const [n] of QUIET) all.delete(n);
  }
  const skipped = [];
  let read = 0;
  for (const [name, value] of all) {
    const s = known(name);
    if (droplaunchSets(name) || never(name)) {
      skipped.push(name);
    } else if (s && coerce(s, value) != null) {
      if (s.basic) next.basic[name] = coerce(s, value);
      else next.added.push({ name, value: coerce(s, value) });
      read++;
    } else if (plain(value) && !SETTINGS.some((x) => x.basic && x.name === name)) {
      next.added.push({ name, value: ownValue(value) });
      read++;
    } else {
      skipped.push(name);
    }
  }
  load(next);
  status([t("paste.done", { n: read + mapRead + (next.quiet ? QUIET.length : 0) }), skipped.length ? t("paste.skipped", { names: skipped.map((n) => `+${n}`).join(", ") }) : ""].filter(Boolean).join(" "));
}

async function reset() {
  const yes = await droplaunch.ui.confirm({ title: t("reset.title"), text: t("reset.text"), ok: t("reset.ok"), cancel: t("cancel") });
  if (yes) load(fresh());
}

function load(next) {
  state = next;
  $("file-name").value = state.name;
  renderForm();
  changed();
}

// ---------------------------------------------------------------- start

droplaunch.ready.then(async () => {
  const canAdd = droplaunch.has("startfiles.add");
  $("add").disabled = !canAdd;
  $("old").hidden = canAdd;
  $("add").addEventListener("click", addToList);
  $("copy").addEventListener("click", copy);
  $("paste").addEventListener("click", paste);
  $("reset").addEventListener("click", reset);
  $("made").addEventListener("change", openMade);
  $("file-name").addEventListener("input", (e) => {
    state.name = e.target.value;
    changed();
  });
  try {
    state = restore(await droplaunch.storage.get("draft", null));
    const saved = await droplaunch.storage.get("made", []);
    made = Array.isArray(saved) ? saved.filter((m) => m && typeof m.file === "string") : [];
  } catch {
    state = fresh();
  }
  $("file-name").value = state.name;
  showMade();
  renderForm();
  changed();
  $("app").hidden = false;
});
