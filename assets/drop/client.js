"use strict";
const el = id => document.getElementById(id);
let invite = location.hash.slice(1), key = "", previous = "", ended = false;
history.replaceState(null, "", "/");
const statusLine = msg => { el("status").textContent = msg; };
const request = (url, method = "GET", body) => fetch(url, {
  method, body, credentials: "omit", cache: "no-store",
  headers: { Authorization: "Bearer " + key }
});
const active = new Set();
function finish() {
  ended = true;
  key = "";
  el("connected").hidden = el("pair").hidden = true;
  for (const xhr of active) xhr.abort();
  for (const id of ["message","queue","files","code"]) el(id).replaceChildren();
  el("draft").value = "";
  previous = "";
  statusLine("Session ended. Scan a new QR code to reconnect.");
}
async function poll() {
  if (ended) return;
  try {
    const response = await request("/state");
    if (!response.ok) return finish();
    const state = await response.json();
    if (ended) return;
    if (state.ok) {
      el("pair").hidden = true;
      el("connected").hidden = false;
      el("uploads").hidden = !state.upload;
      el("message").textContent = state.text;
      el("copy").hidden = !state.text;
      if (previous !== JSON.stringify(state.files)) {
        previous = JSON.stringify(state.files);
        el("files").textContent = state.files.length ? "" : "Waiting for files from your PC.";
        for (const item of state.files) {
          const btn = document.createElement("button");
          const title = "↓ " + item.name + " · " + (item.size / 1048576).toFixed(2) + " MiB";
          btn.textContent = title;
          btn.onclick = async () => {
            btn.disabled = true;
            btn.textContent = "Downloading…";
            try {
              const res = await request("/file/" + item.id);
              if (!res.ok) throw Error();
              const blob = await res.blob();
              if (ended || blob.size !== item.size) throw Error();
              const a = document.createElement("a");
              a.href = URL.createObjectURL(blob);
              a.download = item.name;
              a.click();
              setTimeout(() => URL.revokeObjectURL(a.href), 60000);
              btn.textContent = title;
            } catch { btn.textContent = "Retry · " + title; }
            finally { btn.disabled = false; }
          };
          el("files").append(btn);
        }
      }
    }
    setTimeout(poll, state.ok ? 2200 : 900);
  } catch { finish(); }
}
el("join").onclick = async () => {
  el("join").disabled = true;
  try {
    key = invite;
    invite = "";
    const res = await request("/pair", "POST", "");
    if (!res.ok) throw Error();
    const result = await res.json();
    key = result.key;
    el("code").textContent = result.code;
    el("join").hidden = true;
    poll();
  } catch { finish(); }
};
if (!/^[a-f0-9]{48}$/.test(invite)) finish();
let chain = Promise.resolve();
function enqueue(file) {
  const box = document.createElement("div"), name = document.createElement("div");
  const bar = document.createElement("progress"), action = document.createElement("button");
  name.textContent = file.name;
  bar.value = 0;
  box.append(name, bar, action);
  el("queue").append(box);
  if (file.size > 256 * 1048576) {
    name.textContent += " · Exceeds 256 MiB";
    action.hidden = true;
    return;
  }
  let cancelled = false;
  action.textContent = "Cancel";
  action.onclick = () => { cancelled = true; box.remove(); };
  chain = chain.then(() => new Promise(resolve => {
    if (cancelled || ended) return resolve();
    const xhr = new XMLHttpRequest();
    active.add(xhr);
    xhr.open("POST", "/upload");
    xhr.setRequestHeader("Authorization", "Bearer " + key);
    xhr.setRequestHeader("X-Filename", encodeURIComponent(file.name));
    xhr.upload.onprogress = e => { if (e.total) bar.value = e.loaded / e.total; };
    action.onclick = () => xhr.abort();
    xhr.onloadend = () => {
      active.delete(xhr);
      if (xhr.status === 200) {
        bar.value = 1;
        name.textContent = "Saved · " + JSON.parse(xhr.responseText).name;
        action.hidden = true;
      } else {
        action.textContent = "Retry";
        action.onclick = () => { box.remove(); enqueue(file); };
      }
      resolve();
    };
    xhr.send(file);
  }));
}
el("pick").onchange = e => {
  Array.from(e.target.files).forEach(enqueue);
  e.target.value = "";
};
el("send").onclick = async () => {
  const value = el("draft").value;
  if (!value || new TextEncoder().encode(value).length > 8192) return statusLine("Enter 1–8192 bytes.");
  try {
    const res = await request("/text", "POST", value);
    statusLine(res.ok ? "Sent to PC." : "Could not send.");
  } catch { finish(); }
};
el("copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText(el("message").textContent);
    statusLine("Copied.");
  } catch { statusLine("Select the text to copy it manually."); }
};
el("stop").onclick = async () => {
  try { await request("/end", "POST", ""); } finally { finish(); }
};
