// Talks to the Nudge desktop app on this computer and nowhere else.
// Addresses are compared here; only one that matches a rule during a session is ever sent.
const APP = "ws://127.0.0.1:47821";

let socket = null;
let connecting = false;
let status = "offline"; // offline | unpaired | denied | connected
let session = { active: false, rules: [] };
let retry = 1000;

function setStatus(next) {
  status = next;
  chrome.action.setBadgeText({ text: next === "connected" ? "" : "!" });
  chrome.runtime.sendMessage({ type: "status", status }).catch(() => {}); // the popup may be closed
}

async function connect() {
  if (connecting || socket) return;
  connecting = true;
  const { token } = await chrome.storage.local.get("token");
  connecting = false;
  if (!token) return setStatus("unpaired");

  const ws = (socket = new WebSocket(APP));
  ws.onopen = () => ws.send(JSON.stringify({ type: "hello", token }));
  ws.onmessage = (e) => {
    let m;
    try {
      m = JSON.parse(e.data);
    } catch {
      return;
    }
    if (m.type === "ping") ws.send('{"type":"pong"}');
    if (m.type === "denied") setStatus("denied");
    if (m.type === "act") act(m);
    if (m.type === "state") {
      retry = 1000;
      session = m;
      if (status !== "connected") setStatus("connected");
      check();
    }
  };
  ws.onclose = () => {
    if (socket !== ws) return;
    socket = null;
    session = { active: false, rules: [] };
    if (status === "denied") return; // wait for a new code
    setStatus("offline");
    setTimeout(connect, retry);
    retry = Math.min(retry * 2, 30000);
  };
}

/** `host/path` without scheme, port, www or query. Null for anything that is not a website. */
function address(url) {
  try {
    const u = new URL(url);
    if (!/^https?:$/.test(u.protocol)) return null;
    return (u.hostname.replace(/^www\./, "") + u.pathname).replace(/\/+$/, "").toLowerCase();
  } catch {
    return null;
  }
}

// Mirrors site_matches in src-tauri/src/rules.rs, which has the final say.
function matches(pattern, addr) {
  const cut = (s) => (s.includes("/") ? [s.slice(0, s.indexOf("/")), s.slice(s.indexOf("/") + 1)] : [s, ""]);
  const [ph, pp] = cut(pattern);
  const [h, p] = cut(addr);
  return (h === ph || h.endsWith("." + ph)) && (!pp || p === pp || p.startsWith(pp + "/"));
}

function blocked(url) {
  const addr = url && address(url);
  if (!addr || !session.active) return null;
  const hits = session.rules.filter((r) => matches(r.pattern, addr));
  return hits.length && !hits.some((r) => r.allow) ? addr : null;
}

/** Looks at the one tab in front of the person. */
async function check() {
  if (!socket) return connect();
  if (!session.active || socket.readyState !== WebSocket.OPEN) return;
  const [tab] = await chrome.tabs.query({ active: true, lastFocusedWindow: true });
  const addr = blocked(tab?.url);
  if (!addr) return;
  const tabs = await chrome.tabs.query({ windowId: tab.windowId });
  socket?.send(JSON.stringify({ type: "hit", tabId: tab.id, address: addr, index: tab.index, count: tabs.length }));
}

async function act({ tabId, action }) {
  const tab = await chrome.tabs.get(tabId).catch(() => null);
  if (!tab || !blocked(tab.url)) return; // they already left
  if (action === "redirect") {
    await chrome.tabs.update(tabId, { url: chrome.runtime.getURL("reminder.html") });
    return;
  }
  // Removing the last tab would close the browser window.
  const tabs = await chrome.tabs.query({ windowId: tab.windowId });
  if (tabs.length === 1) await chrome.tabs.create({ windowId: tab.windowId });
  await chrome.tabs.remove(tabId).catch(() => {});
}

chrome.tabs.onActivated.addListener(check);
chrome.tabs.onUpdated.addListener((_id, change) => change.url && check());
chrome.windows.onFocusChanged.addListener((id) => id !== chrome.windows.WINDOW_ID_NONE && check());
chrome.storage.onChanged.addListener((change) => {
  if (!change.token) return;
  const old = socket;
  socket = null;
  old?.close();
  status = "offline";
  connect();
});
chrome.runtime.onMessage.addListener((m, _from, reply) => {
  if (m.type === "status?") {
    reply(status);
    connect();
  }
});
// Wakes a sleeping worker so it finds the desktop app again after a restart.
chrome.runtime.onInstalled.addListener(() => chrome.alarms.create("reconnect", { periodInMinutes: 1 }));
chrome.runtime.onStartup.addListener(() => chrome.alarms.create("reconnect", { periodInMinutes: 1 }));
chrome.alarms.onAlarm.addListener(connect);
connect();
