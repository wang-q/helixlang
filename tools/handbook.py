"""Read handbook contents, headings and local links from the project Markdown."""

import re
from pathlib import Path
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parents[1]
# A four-backtick fence can contain a complete example with shorter fences.
BLOCK = re.compile(r"^(`{3,})[^\n]*\n.*?^\1[ \t]*$",
                   re.M | re.S)
HEADING = re.compile(r"^(#{1,6}) +(.+)$", re.M)
INLINE = re.compile(r"`([^`\n]+)`|\[((?:`[^`\n]+`|[^\]`\n])+)\]\(([^)\n]+)\)")


def links(text):
    for match in INLINE.finditer(BLOCK.sub("", text)):
        if match[3]:
            yield match[3]


def headings(text):
    """Keep source offsets so each drawing can use its enclosing section."""
    start = 0
    for block in BLOCK.finditer(text):
        yield from HEADING.finditer(text, start, block.start())
        start = block.end()
    yield from HEADING.finditer(text, start)


def title(heading):
    return INLINE.sub(lambda m: m[1] or m[2], heading[2]).replace("`", "").replace("**", "").strip()


def anchor(heading):
    return re.sub(r"[^\w -]", "", title(heading).lower()).replace(" ", "-")


def chapters(directory):
    """List each sibling chapter once, in its README's reading order."""
    home = directory / "README.md"
    ordered = [home]
    for href in links(home.read_text(encoding="utf-8")):
        url = urlsplit(href)
        path = Path(unquote(url.path))
        if url.scheme or path.parent != Path(".") or path.suffix != ".md":
            continue
        chapter = directory / path
        if not chapter.is_file():
            raise ValueError(f"Broken link in {home}: {href}")
        if chapter not in ordered:
            ordered.append(chapter)
    missing = sorted(set(directory.glob("*.md")) - set(ordered))
    if missing:
        raise ValueError(f"Missing chapter in {home}: {missing[0].name}")
    return ordered


def tutorial_source(chapter):
    """A tutorial can link to the single published copy in the examples collection."""
    sibling = chapter.with_suffix(".hxs")
    shared = chapter.parent.parent / "examples" / chapter.stem / sibling.name
    if sibling.is_file() == shared.is_file():
        raise ValueError(f"Expected exactly one drawing for {chapter}")
    return shared if shared.is_file() else sibling


def validate_links(docs, manual):
    """Require unique headings in the reader and check links in all Markdown."""
    fragments = {}
    for path in manual:
        text = path.read_text(encoding="utf-8")
        items = list(headings(text))
        if not items or items[0].start() or items[0][1] != "#":
            raise ValueError(f"Missing title in {path}")
        fragments[path] = set()
        for heading in items:
            key = anchor(heading)
            if not key or key in fragments[path]:
                raise ValueError(f"Duplicate or empty heading in {path}: {heading[2]}")
            fragments[path].add(key)
    for path in sorted(docs.rglob("*.md")):
        for href in links(path.read_text(encoding="utf-8")):
            url = urlsplit(href)
            if url.scheme:
                continue
            dest = (path.parent / unquote(url.path)).resolve() if url.path else path
            if not dest.is_relative_to(docs):
                # Links outside docs/ point at the source tree on GitHub.
                dest = ROOT / dest.relative_to(docs.parent)
            if not dest.exists():
                raise ValueError(f"Broken link in {path}: {href}")
            if url.fragment and dest.suffix == ".md":
                if dest not in fragments:
                    fragments[dest] = {anchor(h) for h in headings(dest.read_text(encoding="utf-8"))}
                if unquote(url.fragment) not in fragments[dest]:
                    raise ValueError(f"Broken section in {path}: {href}")
