// Keep example and handbook links relative to the deployed project directory.
export const docs = "https://github.com/wang-q/helixlang/blob/main/docs/";
const site = "https://wang-q.github.io/helixlang/";
export const inlineMarkup = /`(?<code>[^`\n]+)`|(?<image>!)?\[(?<label>(?:`[^`\n]+`|[^\]`\n])+)\]\((?<href>[^)\n]+)\)|\*\*(?<bold>.+?)\*\*/gs;
const fence = /^(`{3,})[^\n]*\n(.*?)^\1[ \t]*$/gms;

export function manualLink(chapters, file, href) {
  const url = new URL(href, docs + file);
  if (url.protocol !== "https:") return "";
  if (url.href.startsWith(site)) {
    const path = url.href.slice(site.length);
    if (!path || path.startsWith("#")) return path || "#manual";
    return "./" + path;
  }
  if (url.href.startsWith(docs)) {
    const path = decodeURIComponent(url.href.split("#")[0].slice(docs.length));
    if (chapters.has(path)) return "#manual/" + path + decodeURIComponent(url.hash);
    if (/\.(png|tsv|hxs|toml)$/.test(path)) return "./" + path;
  }
  if (url.pathname.endsWith("/")) return url.href.replace("/helixlang/blob/main/", "/helixlang/tree/main/");
  return url.href;
}

// A long fence may quote headings, shorter fences and figure markers.
export function blocks(body) {
  const result = [];
  function prose(part) {
    for (const text of part.trim().split(/\n\n+/)) {
      if (!text) continue;
      const example = text.match(/^<!-- example ([\w.-]+) -->$/);
      if (example) result.push({type: "example", id: example[1]});
      else if (text.startsWith("|")) {
        const rows = text.split("\n").filter((_, i) => i !== 1).map(line =>
          line.slice(1, -1).split(/(?<!\\)\|/).map(cell => cell.trim().replaceAll("\\|", "|")));
        result.push({type: "table", text, rows});
      } else if (/^(-|\d+\.) /.test(text)) {
        const items = text.split(/^(?:-|\d+\.) /m).slice(1);
        result.push({type: text.startsWith("-") ? "ul" : "ol", text, items});
      } else if (text.startsWith("> ")) {
        result.push({type: "blockquote", text: text.replace(/^> ?/gm, "")});
      } else result.push({type: "p", text});
    }
  }
  let start = 0;
  for (const match of body.matchAll(fence)) {
    prose(body.slice(start, match.index));
    result.push({type: "code", text: match[2].replace(/\n$/, "")});
    start = match.index + match[0].length;
  }
  prose(body.slice(start));
  return result;
}

export function indexManual(reference) {
  const chapters = new Map();
  for (const [file, {topic, text}] of Object.entries(reference)) {
    const prose = text.replace(fence, match => " ".repeat(match.length));
    const headings = [...prose.matchAll(/^(#{1,6}) +(.+)$/gm)];
    const sections = headings.map((heading, i) => {
      const level = heading[1].length;
      const title = heading[2].trim().replace(inlineMarkup, (_, ...args) => {
        const {code, label, bold} = args.at(-1);
        return code ?? label ?? bold;
      }).replaceAll("`", "");
      const slug = title.toLowerCase().replace(/[^\p{L}\p{N}_ -]/gu, "").replaceAll(" ", "-");
      const id = level === 1 ? file : file + "#" + slug;
      const content = blocks(text.slice(heading.index + heading[0].length, headings[i + 1]?.index));
      return {id, level, title, blocks: content};
    });
    chapters.set(file, {file, topic, title: sections[0].title, sections});
  }
  return chapters;
}

// The first section and the table recipe can move to different headings.
const mergedStudies = new Map([
  ["topics/gaps.md", ["topics/windows.md", "缺失的二十七个起点", "生成数据表"]],
  ["topics/gc-distribution.md", ["topics/groups.md", "合并两组后的分布", "生成分布表"]],
  ["topics/synt.md", ["topics/intervals.md", "按区块编号配对", "生成区块配对表"]],
]);

function movedSections(file, anchor) {
  if (file === "HELIXLANG.md" && anchor === "25-文本与数学") {
    return [[file, "25-文本与公式"]];
  }
  if (file === "gallery/README.md") {
    return [["INTEGRATIONS.md", anchor || "在线编译"], ["maintenance/gallery.md", anchor]];
  }
  if (!file.startsWith("topics/")) return [];
  const paths = [[file.replace(/^topics\//, "charts/"), anchor]];
  const fromGuide = file === "topics/boxes.md" || file === "topics/histogram.md";
  const study = mergedStudies.get(fromGuide ? "topics/gc-distribution.md" : file);
  if (study) {
    const [path, first, recipe] = study;
    paths.push([path, anchor === "生成数据表" ? recipe : anchor || first]);
  }
  if (file === "topics/groups.md" && anchor) {
    paths.push([file, anchor.replace("窗口", "区间")]);
  }
  if (file === "topics/README.md") paths.push(["maintenance/figures.md", anchor]);
  return paths;
}

// Resolve bookmarks by looking for the original heading in its new chapter.
export function manualSection(chapters, id) {
  const [file, anchor] = id.split("#");
  if (chapters.get(file)?.sections.some(s => s.id === id)) return id;
  for (const [path, section] of movedSections(file, anchor)) {
    const chapter = chapters.get(path);
    if (!chapter) continue;
    if (!section || section === chapter.title) return path;
    const target = path + "#" + section;
    if (chapter.sections.some(s => s.id === target)) return target;
  }
  return id;
}

export function search(chapters, catalog, query, topic = "") {
  const term = query.trim().toLowerCase();
  const matches = value => value.toLowerCase().includes(term);
  const results = [];
  for (const chapter of chapters.values()) {
    if (topic && chapter.topic !== topic) continue;
    const whole = matches(chapter.title) || matches(chapter.file) || matches(chapter.topic);
    const sections = whole ? [] : chapter.sections.filter(section =>
      matches(section.title) || section.blocks.some(block => block.text && matches(block.text)));
    if (whole || sections.length) results.push({...chapter, sections});
  }
  const examples = term ? catalog.filter(item =>
    (!topic || chapters.get(item.section.split("#")[0]).topic === topic) &&
    [item.topic, item.name, item.label, item.id, item.source, item.table ?? ""].some(matches)) : [];
  return {chapters: results, examples};
}
