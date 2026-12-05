// An example add-on: a card with the server's state and who's on. It only reads (the
// `server:read` permission) and asks the server nothing itself: DropLaunch keeps the player list
// and sends the changes as events. Copy the folder, give it your own `id` in addon.json and add it
// in DropLaunch with Settings > Add-ons > Add a folder you're making.

const $ = (id) => document.getElementById(id);

/** The badge's colour for each phase. */
const BADGE = { booting: "warn", ready: "ok", stopping: "warn", stopped: "", crashed: "danger" };

function showServer(server) {
  $("none").hidden = !!server;
  $("server").hidden = !server;
  if (!server) return;
  $("title").textContent = server.title;
  $("phase").textContent = droplaunch.t(`phase.${server.phase}`);
  $("phase").className = `dl-badge ${BADGE[server.phase] ?? ""}`;
  // `info` comes once the server answered its first question.
  $("count").textContent = server.info ? droplaunch.t("count", { players: server.info.players, max: server.info.maxPlayers }) : "";
}

function showPlayers(players) {
  const rows = [...players]
    .sort((a, b) => String(a.DisplayName).localeCompare(String(b.DisplayName)))
    .map((player) => {
      const row = document.createElement("li");
      // textContent, never innerHTML: names are whatever the players typed.
      row.textContent = player.DisplayName;
      const ping = document.createElement("span");
      ping.textContent = droplaunch.t("ping", { ping: player.Ping });
      row.append(ping);
      return row;
    });
  $("players").replaceChildren(...rows);
  $("nobody").hidden = rows.length > 0;
}

droplaunch.ready.then(async () => {
  droplaunch.on("server", showServer);
  droplaunch.on("players", ({ players }) => showPlayers(players));
  showServer(await droplaunch.server.status());
  // Rejects while no server runs or its console isn't connected yet: the event brings the list.
  showPlayers(await droplaunch.players.list().catch(() => []));
});
