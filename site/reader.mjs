import {docs, indexManual, inlineMarkup, manualLink, manualSection, search} from "./manual.mjs";

const get = id => document.getElementById(id);
const entries = get("entries"), query = get("query"), topic = get("topic");

function element(tag, text = "", className = "") {
  const node = document.createElement(tag);
  node.textContent = text;
  if (className) node.className = className;
  return node;
}

function link(text, href, className) {
  const node = element("a", text, className);
  node.href = href;
  return node;
}

function image(label, src, dimensions) {
  const img = element("img");
  img.alt = label;
  img.loading = "lazy";
  if (dimensions) {
    img.style.aspectRatio = dimensions[0] + " / " + dimensions[1];
    img.style.width = dimensions[0] + "px";
  }
  img.src = src;
  return img;
}

function exampleLinks(item) {
  const links = element("div", "", "example-links");
  links.append(element("code", item.label), link("画廊", "gallery/#gallery/" + item.slug + "/" + item.id),
               link("在线编译", "gallery/#play/" + item.id));
  if (item.table) {
    const table = link(item.table.split("/").at(-1), item.table);
    table.download = "";
    links.append(table);
  }
  return links;
}

function illustration(item) {
  const figure = element("figure");
  const canvas = element("div", "", "illustration");
  canvas.style.setProperty("--figure-ratio", item.width + " / " + item.height);
  canvas.style.setProperty("--figure-width", item.width + "px");
  window.HelixFigures.watch(canvas, item, svg => {
    // The observer has already selected this image for immediate display.
    const img = element("img");
    img.alt = item.name;
    img.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg);
    canvas.append(img);
  });
  const caption = element("figcaption");
  caption.append(exampleLinks(item));
  figure.append(element("pre", item.source), canvas, caption);
  return figure;
}

async function load() {
  const [catalog, reference] = await Promise.all(["catalog", "reference"].map(async name => {
    const response = await fetch(name + ".json");
    if (!response.ok) throw new Error(name + ".json: HTTP " + response.status);
    return response.json();
  }));
  const chapters = indexManual(reference);
  const examples = new Map(catalog.map(item => [item.id, item]));
  const groups = new Set(Array.from(chapters.values(), chapter => chapter.topic));
  for (const group of groups) topic.add(new Option(group, group));

  // Render only the structures used in docs/. Source and prose stay text nodes.
  function inline(node, text, file) {
    let start = 0;
    for (const match of text.matchAll(inlineMarkup)) {
      node.append(text.slice(start, match.index));
      const {code, label, href, bold, image: isImage} = match.groups;
      if (code) node.append(element("code", code));
      else if (bold) node.append(inline(element("strong"), bold, file));
      else {
        const dest = manualLink(chapters, file, href);
        if (isImage) node.append(image(label, dest, reference[file].preview));
        else node.append(inline(link("", dest), label, file));
      }
      start = match.index + match[0].length;
    }
    node.append(text.slice(start));
    return node;
  }

  function renderBlock(block, file) {
    if (block.type === "code") return element("pre", block.text);
    if (block.type === "example") return illustration(examples.get(block.id));
    if (block.type === "table") {
      const wrapper = element("div", "", "table");
      const table = element("table");
      if (file === "FUNCTIONS.md" && block.rows[1]?.[0].startsWith("`@plot:")) {
        table.className = "plot-functions";
      }
      for (const [i, cells] of block.rows.entries()) {
        const row = table.insertRow();
        for (const cell of cells) row.append(inline(element(i ? "td" : "th"), cell, file));
      }
      wrapper.append(table);
      return wrapper;
    }
    const node = element(block.type);
    if (block.items) {
      for (const text of block.items) node.append(inline(element("li"), text, file));
    } else inline(node, block.text, file);
    return node;
  }

  function read(id) {
    const file = id.split("#")[0];
    const chapter = chapters.get(file);
    if (!chapter || !chapter.sections.some(section => section.id === id)) {
      entries.append(element("p", "未找到所选小节。"), link("返回手册目录", "#manual"));
      return;
    }
    document.title = chapter.title + " · HelixLang";
    const page = element("article", "", "reader");
    const nav = element("nav", "", "chapter-tools");
    const jump = element("select");
    jump.setAttribute("aria-label", "跳转到本篇小节");
    jump.add(new Option("本篇目录", ""));
    jump.onchange = () => {
      if (jump.value) location.assign("#manual/" + jump.value);
      jump.value = "";
    };
    nav.append(link("← 手册目录", "#manual"), jump, link("GitHub 原文 ↗", docs + file));
    page.append(nav);
    for (const section of chapter.sections) {
      const heading = element("h" + section.level, section.title);
      heading.id = "manual/" + section.id;
      heading.tabIndex = -1;
      if (section.level > 1) {
        jump.add(new Option("　".repeat(section.level - 2) + section.title, section.id));
        const anchor = link("#", "#" + heading.id, "permalink");
        anchor.setAttribute("aria-label", "链接到" + section.title);
        heading.append(anchor);
      }
      page.append(heading);
      for (const block of section.blocks) page.append(renderBlock(block, file));
    }
    page.append(link("↑ " + chapter.title, "#manual/" + file));
    entries.append(page);
    const target = get("manual/" + id);
    target.focus({preventScroll: true});
    if (id === file) window.scrollTo(0, 0);
    else target.scrollIntoView();
  }

  function lookup() {
    const results = search(chapters, catalog, query.value, topic.value);
    const total = results.chapters.length;
    const matches = get("matches");
    matches.replaceChildren();
    entries.replaceChildren();
    // A common function can occur in hundreds of drawings before the first article.
    function groupHeading(name, count) {
      const title = element("h2", name);
      title.tabIndex = -1;
      entries.append(title);
      const jump = element("button", count);
      jump.type = "button";
      jump.onclick = () => {
        title.focus({preventScroll: true});
        title.scrollIntoView();
      };
      matches.append(jump);
    }
    if (!query.value.trim()) {
      const n = catalog.filter(item =>
        !topic.value || chapters.get(item.section.split("#")[0]).topic === topic.value).length;
      matches.textContent = total + " 篇文章 · " + n + " 幅图例";
    } else if (!results.examples.length && !total) {
      matches.textContent = "没有匹配的文章或图例";
    }
    if (results.examples.length) {
      groupHeading("图例", results.examples.length + " 幅图例");
      const list = element("div", "", "examples");
      for (const item of results.examples) {
        const row = element("div");
        const explanation = link("", "#manual/" + item.section);
        explanation.append(element("small", item.topic + " · " + item.id), element("span", item.name));
        row.append(explanation, exampleLinks(item));
        list.append(row);
      }
      entries.append(list);
    }
    if (total) {
      if (query.value.trim()) groupHeading("手册", total + " 篇文章");
      const columns = element("div", "", "chapters");
      for (const group of groups) {
        const matches = results.chapters.filter(chapter => chapter.topic === group);
        if (!matches.length) continue;
        const section = element("section");
        section.append(element("h2", group));
        for (const chapter of matches) {
          const item = element("div");
          item.append(link(chapter.title, "#manual/" + chapter.file));
          for (const match of chapter.sections) {
            if (match.level > 1) item.append(link(match.title, "#manual/" + match.id));
          }
          section.append(item);
        }
        columns.append(section);
      }
      entries.append(columns);
    }
  }

  function update() {
    const params = new URLSearchParams();
    if (query.value) params.set("q", query.value);
    if (topic.value) params.set("topic", topic.value);
    history.replaceState(null, "", params.size ? "#search?" + params : "#manual");
    lookup();
  }

  function route() {
    window.HelixFigures.clear();
    entries.replaceChildren();
    const hash = location.hash;
    const reading = hash.startsWith("#manual/");
    get("lookup").hidden = reading;
    if (reading) {
      const id = decodeURIComponent(hash.slice(8));
      const target = manualSection(chapters, id);
      if (target !== id) history.replaceState(null, "", "#manual/" + target);
      read(target);
    } else {
      document.title = "HelixLang · 手册";
      const params = new URLSearchParams(hash.split("?")[1]);
      query.value = params.get("q") ?? "";
      topic.value = params.get("topic") ?? "";
      lookup();
      window.scrollTo(0, 0);
    }
  }

  query.addEventListener("input", update);
  topic.addEventListener("change", update);
  query.form.addEventListener("submit", event => event.preventDefault());
  window.addEventListener("hashchange", route);
  get("notice").hidden = true;
  route();
}

load().catch(error => {
  get("notice").hidden = false;
  get("notice").textContent = "Could not load the handbook: " + error.message;
});
