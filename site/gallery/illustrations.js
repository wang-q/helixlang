// The reader and gallery share the compiler module with the live editor.
// One separate worker draws nearby examples in order, without delaying edits.
(function () {
  "use strict";

  const base = document.currentScript.src;
  const images = new Map();
  const tables = new Map();
  const waiting = new Map();
  const nearby = new Set();
  let modulePromise, worker, busy = false;
  // Share a failed download until the next view, too. Never retry once per card.
  let viewModule;

  async function fetchModule() {
    if (typeof WebAssembly === "undefined") throw new Error("WebAssembly is unavailable");
    const url = new URL("hxswasm.wasm?v=__WASM_VERSION__", base);
    if (url.protocol === "file:") throw new Error("Open the site over HTTP to load hxswasm.wasm");
    const response = await fetch(url);
    if (!response.ok) throw new Error("hxswasm.wasm returned " + response.status);
    if (WebAssembly.compileStreaming && response.headers?.get("content-type") === "application/wasm") {
      return WebAssembly.compileStreaming(response);
    }
    return WebAssembly.compile(await response.arrayBuffer());
  }

  function loadModule() {
    if (!modulePromise) {
      modulePromise = fetchModule().catch(error => {
        modulePromise = null;
        throw error;
      });
    }
    return modulePromise;
  }

  async function input(item) {
    if (item.data || !item.table) return item.data;
    const path = item.table;
    if (!tables.has(path)) {
      const response = await fetch(path);
      if (!response.ok) throw new Error(path + " returned " + response.status);
      tables.set(path, await response.text());
    }
    const name = path.split("/").pop().replace(/\.tsv$/, "");
    return {tables: {[name]: tables.get(path)}};
  }

  // Only one request is in flight. A failed worker can be replaced on the next job.
  function compile(module, item, data) {
    return new Promise((resolve, reject) => {
      const job = {type: "compile", id: item.id, text: item.code ?? item.source,
                   data: JSON.stringify(data), traced: false};
      const start = !worker;
      if (start) worker = new Worker(new URL("play-worker.js", base));
      function fail(error) {
        worker.terminate();
        worker = null;
        reject(new Error(error.message || "Illustration worker failed"));
      }
      worker.onerror = fail;
      worker.onmessage = ({data: message}) => {
        if (message.type === "ready") worker.postMessage(job);
        else if (message.type === "error") fail(message);
        else if (message.type === "result" && message.id === job.id) {
          const out = message.out;
          if (out.ok && out.has_drawing) resolve(out.svg);
          else reject(new Error(out.diagnostics.map(d => d.line + ": " + d.msg).join("\n") ||
                                "No drawing returned"));
        }
      };
      worker.postMessage(start ? {type: "init", module} : job);
    });
  }

  async function drawNearby() {
    if (busy) return;
    busy = true;
    while (nearby.size) {
      const [node] = nearby;
      nearby.delete(node);
      observer?.unobserve(node);
      const {item, paint} = waiting.get(node);
      try {
        let svg = images.get(item.id);
        if (!svg) {
          const module = await (viewModule ??= loadModule());
          if (!waiting.has(node) || !node.isConnected) continue;
          const data = await input(item);
          if (!waiting.has(node) || !node.isConnected) continue;
          svg = await compile(module, item, data);
          images.set(item.id, svg);
        }
        if (waiting.has(node) && node.isConnected) paint(svg);
      } catch (error) {
        if (waiting.has(node) && node.isConnected) {
          node.classList.add("figure-error");
          node.textContent = "Could not draw " + item.id + ": " + error.message;
        }
      } finally {
        node.removeAttribute("aria-busy");
        waiting.delete(node);
      }
    }
    busy = false;
  }

  const observer = typeof IntersectionObserver === "undefined" ? null :
    new IntersectionObserver(entries => {
      for (const {target, isIntersecting} of entries) {
        if (isIntersecting && waiting.has(target)) nearby.add(target);
        else nearby.delete(target);
      }
      drawNearby();
    }, {rootMargin: "320px 0px"});

  function watch(node, item, paint) {
    node.setAttribute("aria-busy", "true");
    waiting.set(node, {item, paint});
    if (observer) observer.observe(node);
    else {
      nearby.add(node);
      queueMicrotask(drawNearby);
    }
  }

  // A hidden panel is still live. Cancel only the nodes about to be replaced.
  function clear(container) {
    viewModule = null;
    for (const node of waiting.keys()) {
      if (!container.contains(node)) continue;
      observer?.unobserve(node);
      waiting.delete(node);
      nearby.delete(node);
    }
  }

  window.HelixFigures = {watch, clear, loadModule};
})();
