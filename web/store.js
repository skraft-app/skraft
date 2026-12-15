// The documents saved automatically, in the browser (docs/io/autosave.md;
// apps/skraft/src/system/autosave.rs): the page's private file system (OPFS), a folder per page
// under `autosave/`, held by a Web Lock while the page lives. A folder whose lock nobody holds is
// a page gone (closed, or its app dead): its files are offered back at the next launch.
// Every task runs in the order asked, one at a time; a failure is logged, never thrown (its
// promise gives undefined).

const ROOT = "autosave";
const lockName = (session) => `skraft.autosave.${session}`;

let queue = Promise.resolve();
const queued = (task) => (queue = queue.then(task).catch((err) => console.error("Skraft autosave:", err)));

const root = async (create) => (await navigator.storage.getDirectory()).getDirectoryHandle(ROOT, { create });
const folder = async (session, create) => (await root(create)).getDirectoryHandle(session, { create });

// This page's lock, held until it goes: no file is written before.
let holding = Promise.resolve();
// This page's session, once held.
let current = null;
// The browser asked once to keep the files, which it may otherwise drop under pressure.
let persisting = false;

window.skraftStore = {
  available: () => Boolean(navigator.storage?.getDirectory && navigator.locks?.request
    && globalThis.FileSystemFileHandle?.prototype.createWritable),
  hold: (session) => {
    current = session;
    return (holding = new Promise((held) => {
      navigator.locks.request(lockName(session), () => { held(); return new Promise(() => {}); });
    }));
  },
  // The app died (web/index.html, skraftCrashed): its report kept in this page's session, offered
  // back with its documents. How many documents it holds (0 without a session).
  crashed: (report) => queued(async () => {
    if (!current) return 0;
    await holding;
    const dir = await folder(current, true);
    const out = await (await dir.getFileHandle("crash.txt", { create: true })).createWritable();
    await out.write(report);
    await out.close();
    let documents = 0;
    for await (const name of dir.keys()) if (name.endsWith(".skraft")) documents += 1;
    return documents;
  }),
  write: (session, name, bytes) => queued(async () => {
    await holding;
    if (!persisting) {
      persisting = true;
      navigator.storage.persist?.().catch(() => {});
    }
    const file = await (await folder(session, true)).getFileHandle(name, { create: true });
    const out = await file.createWritable();
    await out.write(bytes);
    await out.close();
  }),
  remove: (session, names) => queued(async () => {
    const dir = await folder(session, false).catch(() => null);
    for (const name of dir ? names : []) await dir.removeEntry(name).catch(() => {});
  }),
  // The sessions nobody holds, but `session`, with their files: [{ session, files: [{ name, bytes }] }].
  orphans: (session) => queued(async () => {
    const held = new Set(((await navigator.locks.query()).held ?? []).map((lock) => lock.name));
    const top = await root(false).catch(() => null);
    const out = [];
    for await (const [name, handle] of top ? top.entries() : []) {
      if (name === session || handle.kind !== "directory" || held.has(lockName(name))) continue;
      const files = [];
      for await (const [file, entry] of handle.entries()) {
        if (entry.kind === "file") files.push({ name: file, bytes: new Uint8Array(await (await entry.getFile()).arrayBuffer()) });
      }
      out.push({ session: name, files });
    }
    return out;
  }),
  discard: (sessions) => queued(async () => {
    const top = await root(false).catch(() => null);
    for (const session of top ? sessions : []) await top.removeEntry(session, { recursive: true }).catch(() => {});
  }),
};
