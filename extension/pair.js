const TEXT = {
  connected: "Connected. Your focus sessions now cover this browser.",
  offline: "Nudge isn't running on this computer. Open it and this will connect.",
  unpaired: "Load this extension from the folder Nudge shows you, or paste a pairing code from Settings, then Blocking.",
  denied: "That code didn't work. Copy a fresh one from Settings, then Blocking.",
};
const show = (s) => (document.getElementById("status").textContent = TEXT[s] ?? TEXT.offline);

chrome.runtime.onMessage.addListener((m) => {
  if (m.type === "status") show(m.status);
});
chrome.runtime.sendMessage({ type: "status?" }).then(show);

document.getElementById("pair").addEventListener("submit", async (e) => {
  e.preventDefault();
  const input = document.getElementById("token");
  // Removing first makes a retry with the same code count as a change.
  await chrome.storage.local.remove("token");
  await chrome.storage.local.set({ token: input.value.trim() });
  input.value = "";
});
