const $ = (id) => document.getElementById(id);
const bar = $("bar");
const statusEl = $("status");
const historyEl = $("history");

function setStatus(text) { if (statusEl) statusEl.textContent = text; }

function getTauriApi() {
  const t = window.__TAURI__;
  if (!t || !t.core || !t.event) throw new Error("Tauri API not found");
  return { invoke: t.core.invoke, listen: t.event.listen };
}

const HISTORY_KEY = "downloadHistoryV1";
let history = [];

function saveHistory() { localStorage.setItem(HISTORY_KEY, JSON.stringify(history.slice(0, 50))); }
function loadHistory() {
  try { history = JSON.parse(localStorage.getItem(HISTORY_KEY) || "[]"); } catch { history = []; }
}

function renderHistory(api) {
  if (!historyEl) return;
  if (!history.length) { historyEl.innerHTML = '<div class="item"><div class="t">暂无记录</div></div>'; return; }

  historyEl.innerHTML = history.map((h, idx) => `
    <div class="item" data-i="${idx}" title="双击打开文件，单击打开目录">
      <div class="t">${h.title || h.url}</div>
      <div class="m"><span>${h.time}</span><span>${h.status}</span><span>${h.output}</span></div>
    </div>
  `).join("");

  historyEl.querySelectorAll('.item').forEach(el => {
    const i = Number(el.getAttribute('data-i'));
    if (Number.isNaN(i)) return;
    el.addEventListener('click', async () => {
      try { await api.invoke('open_output_dir', { path: history[i].output }); } catch {}
    });
    el.addEventListener('dblclick', async () => {
      const fp = history[i].filePath;
      if (fp) {
        try { await api.invoke('open_path', { path: fp }); return; } catch {}
      }
      try { await api.invoke('open_output_dir', { path: history[i].output }); } catch {}
    });
  });
}

function addHistory(entry) {
  history.unshift(entry);
  saveHistory();
}

(async function init() {
  let api;
  try { api = getTauriApi(); } catch { setStatus("应用初始化失败，请重新安装最新版"); return; }

  try { $("output").value = await api.invoke("app_dir"); } catch { $("output").value = ""; }

  const autoOpen = $("autoOpen");
  autoOpen.checked = localStorage.getItem("autoOpenOutput") === "1";
  autoOpen.addEventListener("change", () => localStorage.setItem("autoOpenOutput", autoOpen.checked ? "1" : "0"));

  $("cookieMode")?.addEventListener("change", () => {
    $("cookieRow").style.display = $("cookieMode").value === "cookies.txt" ? "flex" : "none";
  });

  loadHistory();
  renderHistory(api);

  $("clearHistory")?.addEventListener("click", () => {
    history = [];
    saveHistory();
    renderHistory(api);
  });

  await api.listen("download-progress", (e) => {
    const p = Math.max(0, Math.min(100, e.payload?.percent || 0));
    if (bar) bar.style.width = p + "%";
    if (e.payload?.message) setStatus(e.payload.message);
  });

  await api.listen("download-finish", async (e) => {
    const output = $("output").value.trim();
    const url = $("url").value.trim();

    if (e.payload?.status === "ok") {
      if (bar) bar.style.width = "100%";
      setStatus("下载完成");

      let filePath = "";
      try { filePath = await api.invoke("latest_media_file", { dir: output }); } catch {}

      addHistory({
        url,
        title: filePath ? filePath.split('\\').pop() : url,
        time: new Date().toLocaleString(),
        status: "成功",
        output,
        filePath,
      });
      renderHistory(api);

      if (autoOpen.checked) {
        try { await api.invoke("open_output_dir", { path: output }); } catch {}
      }
    } else {
      setStatus(e.payload?.message || "下载失败");
      addHistory({
        url,
        title: url,
        time: new Date().toLocaleString(),
        status: "失败",
        output,
        filePath: "",
      });
      renderHistory(api);
    }

    $("start").disabled = false;
  });

  $("start")?.addEventListener("click", async () => {
    const url = $("url").value.trim();
    const cookie_mode = $("cookieMode").value;
    const cookie_file = $("cookieFile").value.trim();
    const output_dir = $("output").value.trim();

    if (!url) { setStatus("请先输入视频链接"); return; }

    $("start").disabled = true;
    if (bar) bar.style.width = "0%";
    setStatus("准备下载...");

    try {
      await api.invoke("start_download", { req: { url, cookie_mode, cookie_file: cookie_file || null, output_dir } });
      $("start").disabled = false;
    } catch (e) {
      setStatus(String(e || "下载失败"));
      addHistory({
        url,
        title: url,
        time: new Date().toLocaleString(),
        status: "失败",
        output: output_dir,
        filePath: "",
      });
      saveHistory();
      renderHistory(api);
      $("start").disabled = false;
    }
  });
})();
