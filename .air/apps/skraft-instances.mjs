// skraft-instances: a GenUI app of Air (.air/apps/skraft-instances.yaml) listing the Skraft apps
// running on this machine — one per worktree, launched by the user or by agent sessions — and
// acting on one of them by its pid: bring it to front, save its document, stop it, or launch a
// worktree's debug build on a free control port. Air runs it as a stdio MCP server, one JSON-RPC
// message per line; stdout is the protocol, logs go to stderr.
//
// It reads the apps' registry and calls their control channel as `scripts/control.sh` does
// (docs/control-protocol.md, « Registry of running apps »). Stopping an app refuses while one of
// its documents is modified or while it cannot be asked: an app is never killed with work in it.
import {spawn, execFile} from "node:child_process";
import {readFileSync, readdirSync, existsSync, statSync} from "node:fs";
import {createServer} from "node:net";
import {homedir} from "node:os";
import {basename, join} from "node:path";
import {createInterface} from "node:readline";

const A2UI = "ui://air/a2ui";
const CATALOG = "https://jetbrains.com/air/genui/v2";
const LAUNCHER = "Air · Instances";
// Ports this app gives to the apps it launches; agent sessions pick theirs by hand.
const PORTS = [7900, 7949];

function controlDir() {
  if (process.env.SKRAFT_CONTROL_DIR) return process.env.SKRAFT_CONTROL_DIR;
  if (process.platform === "darwin") return join(homedir(), "Library/Application Support/Skraft/control");
  if (process.platform === "win32") return join(process.env.APPDATA ?? join(homedir(), "AppData/Roaming"), "Skraft/control");
  return join(process.env.XDG_DATA_HOME ?? join(homedir(), ".local/share"), "Skraft/control");
}

const alive = (pid) => {
  try {
    process.kill(pid, 0);
    return true;
  }
  catch (e) {
    return e.code === "EPERM";
  }
};

// The live apps of the registry, the last started first.
function registry() {
  const dir = join(controlDir(), "instances");
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .filter((f) => f.endsWith(".json"))
    .flatMap((f) => {
      try {
        return [JSON.parse(readFileSync(join(dir, f), "utf8"))];
      }
      catch {
        return [];
      }
    })
    .filter((i) => Number.isInteger(i.pid) && alive(i.pid))
    .sort((a, b) => b.started - a.started);
}

// Claude Code session names by session id, from ~/.claude/sessions/<pid>.json.
function sessionNames() {
  const dir = join(homedir(), ".claude/sessions");
  const names = new Map();
  if (!existsSync(dir)) return names;
  for (const f of readdirSync(dir).filter((f) => f.endsWith(".json"))) {
    try {
      const s = JSON.parse(readFileSync(join(dir, f), "utf8"));
      if (s.sessionId && s.name) names.set(s.sessionId, s.name);
    }
    catch {}
  }
  return names;
}

// One call of an app's control channel; null when it does not answer in time.
async function call(port, method, params = null, timeoutMs = 2000) {
  let token;
  try {
    token = readFileSync(join(controlDir(), `${port}.token`), "utf8").trim();
  }
  catch {
    return {ok: false, error: "no token for its port"};
  }
  try {
    const r = await fetch(`http://127.0.0.1:${port}/call`, {
      method: "POST",
      headers: {
        "X-Skraft": "1",
        "Authorization": `Bearer ${token}`,
        // A header value is sent byte per char: give it the name's UTF-8 bytes, as the app reads them.
        "X-Skraft-Client": Buffer.from("air · instances").toString("latin1"),
        "Content-Type": "application/json",
      },
      body: JSON.stringify({method, params}),
      signal: AbortSignal.timeout(timeoutMs),
    });
    return await r.json();
  }
  catch (e) {
    return {ok: false, error: e.name === "TimeoutError" ? "no answer in time" : String(e.message ?? e)};
  }
}

const hhmm = (secs) => new Date(secs * 1000).toLocaleTimeString("fr-FR", {hour: "2-digit", minute: "2-digit"});

// The rows of the view: each live app with its documents when its channel answers.
async function instances() {
  const names = sessionNames();
  return Promise.all(registry().map(async (i) => {
    const b = i.build ?? {};
    const row = {
      pid: i.pid,
      port: i.port ?? "—",
      worktree: b.worktree ? basename(b.worktree) : "?",
      branch: b.branch ?? "",
      commit: b.commit ? b.commit + (b.dirty ? "*" : "") : "—",
      started: hhmm(i.started),
      by: i.claude_session ? names.get(i.claude_session) ?? i.claude_session.slice(0, 8) : i.launcher ?? "vous",
      state: "canal fermé",
      documents: "?",
    };
    if (i.port == null) return row;
    const docs = await call(i.port, "app.docs", {action: "list"});
    if (!docs.ok) {
      row.state = "ne répond pas";
      return row;
    }
    const list = docs.result.docs ?? [];
    row.state = list.some((d) => d.modified) ? "modifié" : "à jour";
    row.documents = list.length ? list.map((d) => d.name + (d.modified ? " •" : "")).join(", ") : "aucun";
    return row;
  }));
}

function worktrees() {
  return new Promise((resolve) => {
    execFile("git", ["worktree", "list", "--porcelain"], (err, out) => {
      if (err) return resolve([]);
      const list = [];
      let w = null;
      for (const line of out.split("\n")) {
        if (line.startsWith("worktree ")) list.push(w = {path: line.slice(9), branch: "(détaché)"});
        else if (line.startsWith("branch ") && w) w.branch = line.slice(7).replace("refs/heads/", "");
      }
      resolve(list.map((w) => {
        const exe = join(w.path, "target/debug/skraft");
        return {
          path: w.path,
          name: basename(w.path),
          branch: w.branch,
          build: existsSync(exe) ? new Date(statSync(exe).mtimeMs).toLocaleString("fr-FR", {dateStyle: "short", timeStyle: "short"}) : "pas de build",
        };
      }));
    });
  });
}

// A free port of PORTS: neither held by a live app nor bound by another process.
async function freePort() {
  const taken = new Set(registry().map((i) => i.port));
  for (let p = PORTS[0]; p <= PORTS[1]; p++) {
    if (taken.has(p)) continue;
    const free = await new Promise((resolve) => {
      const s = createServer().once("error", () => resolve(false)).once("listening", () => s.close(() => resolve(true)));
      s.listen(p, "127.0.0.1");
    });
    if (free) return p;
  }
  return null;
}

const find = (pid) => registry().find((i) => i.pid === Number(pid));

// --- The actions: each answers one line for the view's banner.

async function front(pid) {
  const i = find(pid);
  if (!i) return {tone: "warning", text: `Aucune app Skraft vivante de pid ${pid}.`};
  const script = `tell application "System Events" to set frontmost of (first process whose unix id is ${i.pid}) to true`;
  return new Promise((resolve) => execFile("osascript", ["-e", script], (err) => resolve(err
    ? {tone: "error", text: `Impossible de l'afficher : ${err.message.split("\n")[0]}`}
    : {tone: "success", text: `Skraft ${i.pid} est au premier plan.`})));
}

async function save(pid) {
  const i = find(pid);
  if (!i) return {tone: "warning", text: `Aucune app Skraft vivante de pid ${pid}.`};
  if (i.port == null) return {tone: "warning", text: `Skraft ${i.pid} a son canal fermé : enregistrez depuis sa fenêtre.`};
  const r = await call(i.port, "app.save", {}, 10000);
  return r.ok
    ? {tone: "success", text: `Skraft ${i.pid} : document actif enregistré.`}
    : {tone: "warning", text: `Skraft ${i.pid} n'a pas enregistré : ${r.error}.`};
}

async function stop(pid) {
  const i = find(pid);
  if (!i) return {tone: "warning", text: `Aucune app Skraft vivante de pid ${pid}.`};
  if (i.port == null) return {tone: "warning", text: `Skraft ${i.pid} a son canal fermé : impossible de vérifier ses documents, quittez-la depuis sa fenêtre.`};
  const r = await call(i.port, "app.docs", {action: "list"});
  if (!r.ok) return {tone: "warning", text: `Skraft ${i.pid} ne répond pas (${r.error}) : rien n'est arrêté.`};
  const modified = (r.result.docs ?? []).filter((d) => d.modified).map((d) => d.name);
  if (modified.length) return {tone: "warning", text: `Skraft ${i.pid} garde des modifications (${modified.join(", ")}) : enregistrez-les d'abord.`};
  process.kill(i.pid, "SIGTERM");
  return {tone: "success", text: `Skraft ${i.pid} (${basename(i.build?.worktree ?? "?")}) est arrêtée.`};
}

async function launch(path) {
  const w = (await worktrees()).find((w) => w.path === path);
  if (!w) return {tone: "warning", text: `${path} n'est pas un worktree du dépôt.`};
  const exe = join(w.path, "target/debug/skraft");
  if (!existsSync(exe)) return {tone: "warning", text: `${w.name} n'a pas de build debug : cargo build --workspace d'abord.`};
  const port = await freePort();
  if (port == null) return {tone: "error", text: `Aucun port libre entre ${PORTS[0]} et ${PORTS[1]}.`};
  const env = {...process.env, SKRAFT_CONTROL: "1", SKRAFT_CONTROL_PORT: String(port), SKRAFT_LAUNCHER: LAUNCHER};
  delete env.CLAUDE_CODE_SESSION_ID;
  const child = spawn(exe, [], {cwd: w.path, env, detached: true, stdio: "ignore"});
  child.unref();
  return {tone: "success", text: `Skraft lancée depuis ${w.name} (pid ${child.pid}, port ${port}).`};
}

// --- The view.

const TONES = {info: "info", success: "success", warning: "warning", error: "error"};

async function view(note) {
  const [rows, trees] = await Promise.all([instances(), worktrees()]);
  const status = note ?? {
    tone: "info",
    text: rows.length ? `${rows.length} app${rows.length > 1 ? "s" : ""} Skraft en cours.` : "Aucune app Skraft en cours.",
  };
  const pidAction = (tool) => ({functionCall: {"@call": "appTool", args: {name: tool, fromEvent: {pid: "item.pid"}}}});
  const components = [
    {id: "root", component: "Column", gap: "md", children: ["banner", "apps_card", "trees_card", "refresh"]},
    {id: "banner", component: "Callout", variant: {"@path": "/tone"}, title: "Instances Skraft", text: {"@path": "/status"}},
    {id: "apps_card", component: "Card", title: "Apps en cours", child: "apps"},
    {
      id: "apps", component: "Table", rows: {"@path": "/instances"}, rowKey: "pid",
      emptyText: "Aucune app Skraft ne tourne.",
      columns: [
        {field: "pid", label: "PID"},
        {field: "port", label: "Port"},
        {field: "worktree", label: "Worktree"},
        {field: "commit", label: "Commit"},
        {field: "by", label: "Lancée par"},
        {field: "started", label: "Depuis"},
        {field: "documents", label: "Documents"},
        {
          field: "state", label: "État",
          badges: {"à jour": "success", "modifié": "warning", "canal fermé": "neutral", "ne répond pas": "danger"},
        },
      ],
      rowActions: [
        {label: "Afficher", icon: "eye", variant: "borderless", action: pidAction("front")},
        {label: "Enregistrer", variant: "borderless", action: pidAction("save")},
        {label: "Arrêter", variant: "borderless", action: pidAction("stop")},
      ],
    },
    {id: "trees_card", component: "Card", title: "Lancer un worktree", child: "trees"},
    {
      id: "trees", component: "Table", rows: {"@path": "/worktrees"}, rowKey: "path",
      columns: [
        {field: "name", label: "Worktree"},
        {field: "branch", label: "Branche"},
        {field: "build", label: "Build debug"},
      ],
      rowActions: [
        {label: "Lancer", variant: "secondary", action: {functionCall: {"@call": "appTool", args: {name: "launch", fromEvent: {path: "item.path"}}}}},
      ],
    },
    {id: "refresh", component: "Button", label: "Actualiser", variant: "secondary", action: {functionCall: {"@call": "appTool", args: {name: "show"}}}},
  ];
  const dataModel = {tone: TONES[status.tone] ?? "info", status: status.text, instances: rows, worktrees: trees};
  return {
    title: "Instances Skraft",
    messages: [{version: "1.0", createSurface: {surfaceId: "skraft-instances", catalogId: CATALOG, components, dataModel}}],
  };
}

// --- MCP.

const pidArg = {type: "object", properties: {pid: {type: "integer", description: "The app's pid, from the view."}}, required: ["pid"]};
const ui = {ui: {resourceUri: A2UI}};
const tools = [
  {
    name: "show",
    description: "Shows the Skraft apps running on this machine (pid, port, worktree, commit, who launched them, their documents) and the worktrees to launch.",
    inputSchema: {type: "object", properties: {}},
    annotations: {readOnlyHint: true, destructiveHint: false},
    _meta: ui,
  },
  {
    name: "facts",
    description: "The running Skraft apps and the worktrees, as JSON.",
    inputSchema: {type: "object", properties: {}},
    annotations: {readOnlyHint: true, destructiveHint: false},
  },
  {
    name: "front",
    description: "Brings one Skraft app's window to the front.",
    inputSchema: pidArg,
    annotations: {readOnlyHint: false, destructiveHint: false},
    _meta: ui,
  },
  {
    name: "save",
    description: "Saves the active document of one Skraft app (app.save), to its file.",
    inputSchema: pidArg,
    annotations: {readOnlyHint: false, destructiveHint: false},
    _meta: ui,
  },
  {
    name: "stop",
    description: "Stops one Skraft app by its pid; refuses while one of its documents is modified or while it does not answer.",
    inputSchema: pidArg,
    annotations: {readOnlyHint: false, destructiveHint: true},
    _meta: ui,
  },
  {
    name: "launch",
    description: "Launches a worktree's debug build (target/debug/skraft) with its control channel on a free port.",
    inputSchema: {type: "object", properties: {path: {type: "string", description: "The worktree's path."}}, required: ["path"]},
    annotations: {readOnlyHint: false, destructiveHint: false},
    _meta: ui,
  },
];

const ACTIONS = {front, save, stop, launch};

async function callTool(name, args) {
  if (name === "facts") {
    const [rows, trees] = await Promise.all([instances(), worktrees()]);
    return {content: [{type: "text", text: JSON.stringify({instances: rows, worktrees: trees})}]};
  }
  if (name === "show") {
    const v = await view();
    return {content: [{type: "text", text: v.messages[0].createSurface.dataModel.status}], structuredContent: v};
  }
  const action = ACTIONS[name];
  if (!action) throw {code: -32602, message: `Unknown tool ${name}.`};
  const note = await action(name === "launch" ? args.path : args.pid);
  // A launched app writes its registry file a moment after it starts.
  if (name === "launch" || name === "stop") await new Promise((r) => setTimeout(r, 1500));
  return {content: [{type: "text", text: note.text}], structuredContent: await view(note)};
}

async function answer(method, params) {
  switch (method) {
    case "initialize":
      return {
        protocolVersion: params.protocolVersion ?? "2025-06-18",
        capabilities: {tools: {}},
        serverInfo: {name: "skraft-instances", version: "1"},
        instructions: "Call show to see the Skraft apps running on this machine and the worktrees. The user acts on them from the view; facts gives the same data as JSON.",
      };
    case "ping":
      return {};
    case "tools/list":
      return {tools};
    case "tools/call":
      return callTool(params.name, params.arguments ?? {});
    default:
      throw {code: -32601, message: `Unknown method ${method}.`};
  }
}

const send = (message) => process.stdout.write(`${JSON.stringify({jsonrpc: "2.0", ...message})}\n`);

createInterface({input: process.stdin}).on("line", async (line) => {
  if (line.trim() === "") return;
  let message;
  try {
    message = JSON.parse(line);
  }
  catch {
    send({id: null, error: {code: -32700, message: "The line is no JSON."}});
    return;
  }
  if (typeof message.method !== "string" || message.id === undefined) return;
  try {
    send({id: message.id, result: await answer(message.method, message.params ?? {})});
  }
  catch (error) {
    if (error instanceof Error) console.error(error);
    send({id: message.id, error: {code: error.code ?? -32603, message: error.message ?? String(error)}});
  }
});
