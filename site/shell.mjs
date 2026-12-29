// Both the handbook and the drawing tools use fragments relative to the site root.
export function route(hash) {
  const [head, slug = "", fig = ""] = hash.slice(1).split("/");
  if (!head || head === "manual" || head === "search" || head.startsWith("search?")) {
    return {view: "manual", hash};
  }
  if (head === "play") return {view: "play", fig: slug};
  if (head === "compare" || head === "size") return {view: head};
  if (head === "gallery") return {view: head, slug, fig};
  // Early gallery bookmarks used #paths or #paths/paths-47.
  return {view: "gallery", slug: head, fig: slug};
}

const version = new URL(import.meta.url).search;
const editor = () => Promise.all([
  import("./gallery/data.js" + version),
  import("./gallery/play.js" + version),
]);
const load = {
  manual: async () => (await import("./reader.mjs" + version)).load(),
  play: editor,
  gallery: async () => {
    await editor();
    await import("./gallery/app.js" + version);
  },
  compare: async () => {
    await import("./gallery/compare-data.js" + version);
    await import("./gallery/compare.js" + version);
  },
  size: async () => {
    await import("./gallery/size-data.js" + version);
    await import("./gallery/size.js" + version);
  },
};

export function start() {
  const links = document.querySelectorAll(".seg-btn");
  const panels = document.querySelectorAll(".view");
  const notice = document.getElementById("notice");
  const loaded = new Map(), render = new Map(), last = new Map();
  let active;
  history.scrollRestoration = "manual";
  window.HelixShell = {
    onChange(view, show) { render.set(view, show); },
    replace(hash) {
      history.replaceState(null, "", hash);
      active.hash = location.hash;
      updateLinks();
    },
    go(hash) {
      if (location.hash === hash) show();
      else location.hash = hash;
    },
  };

  // The top bar and history resume a visit. A link in the text or editor
  // points to a particular heading or card even if its URL was visited before.
  document.addEventListener("click", event => {
    if (event.defaultPrevented || event.button || event.ctrlKey || event.metaKey ||
        event.shiftKey || event.altKey) return;
    const link = event.target.closest('a[href^="#"]');
    if (!(link instanceof HTMLAnchorElement)) return;
    if (!link.classList.contains("seg-btn")) last.delete(route(link.hash).view);
    if (link.hash === location.hash && link.closest(".topbar")) window.scrollTo(0, 0);
  });

  function updateLinks() {
    for (const link of links) {
      const name = link.dataset.view;
      if (name === active.view) {
        link.setAttribute("aria-current", "page");
        link.href = name === "play" ? active.hash : "#" + name;
      } else {
        link.removeAttribute("aria-current");
        link.href = last.get(name)?.hash ?? "#" + name;
      }
    }
  }

  async function show() {
    const hash = location.hash || "#manual";
    const state = route(hash);
    const view = state.view;
    const switching = active && active.view !== view;
    if (switching && active.ready) {
      last.set(active.view, {hash: active.hash, y: window.scrollY, title: document.title});
    }
    active = state;
    active.hash = hash;
    document.body.dataset.view = view;
    document.documentElement.classList.toggle("is-locked", view === "play");
    const panel = document.getElementById("view-" + view);
    document.title = "HelixLang · " + panel.getAttribute("aria-label");
    for (const other of panels) other.hidden = true;
    updateLinks();
    if (switching) window.scrollTo(0, 0);
    try {
      if (!loaded.has(view)) {
        notice.textContent = "正在加载…";
        notice.hidden = false;
        loaded.set(view, load[view]().catch(error => {
          loaded.delete(view);
          throw error;
        }));
      }
      await loaded.get(view);
      // A slower response must never take focus or scroll from a newer visit.
      if (active !== state) return;
      notice.hidden = true;
      panel.hidden = false;
      const saved = last.get(view);
      const resume = switching && saved?.hash === hash;
      render.get(view)(state, resume);
      state.ready = true;
      if (resume) {
        document.title = saved.title;
        window.scrollTo(0, saved.y);
      }
    } catch (error) {
      if (active !== state) return;
      panel.hidden = true;
      notice.hidden = false;
      notice.textContent = "Could not open " + view + ": " + error.message;
    }
  }

  window.addEventListener("hashchange", show);
  return show();
}
