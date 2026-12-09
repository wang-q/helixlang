# HelixLang

A small declarative figure language. A `.hxs` file compiles to an IR and writes
SVG (or HTML); formulas go through [ratex](https://crates.io/crates/ratex-layout)
and become paths, so the output has no web-font or KaTeX dependency.

The crate knows nothing about any application. It has no window, no GPU and no
Bevy: geometry, text widths and line placement all come from the file's own
`let`s and from the data a caller passes in.

## Quick start

```console
$ hxs figures/tree.hxs                 # writes figures/tree.svg
$ hxs figures/tree.hxs -o out/tree.html -H
$ hxs figures/tree.hxs --font face.ttf # measure text in another face
$ hxs --help
```

As a library:

```rust
let vars = helixlang::Vars::new();
let figure = helixlang::compile(source, &vars)?;   // built-in face
let figure = helixlang::compile_with_font(source, &vars, &font)?; // your face
let svg = helixlang::svg::to_svg(&figure);
```

## What is in the box

- `src/parse.rs` — the DSL parser, `src/vars.rs` — `$( … )` arithmetic and
  sentence holes, `src/compile.rs` — IR building, `src/svg.rs` — the writer.
- `src/math.rs` — formulas through ratex; `src/newick.rs` / `src/tree.rs` —
  trees and their layout; `src/geom.rs` — paths and arrows.
- `figures/*.hxs` — worked examples; `tests/golden/*.svg` — byte-for-byte
  baselines for the layout and for the writer.

The grammar and the rules are in [`docs/HELIXLANG.md`](docs/HELIXLANG.md). The
examples in `figures/` are the shortest way to see each feature.

## Fonts

Text is measured from font bytes: `Font::from_bytes` reads `head` (units per
em), `hhea` (ascent and descent) and `cmap`/`hmtx` (advances). There is no
generated metrics table.

The built-in face is `assets/fonts/NotoSansSC-ascii.ttf`, a 95-glyph printable
ASCII subset of Noto Sans SC (SIL OFL 1.1, see `assets/fonts/OFL.txt`). A
character the face has no glyph for falls back to one em (0.55 em for ASCII),
which is what CJK ideographs measure anyway.

Kerning is not modelled: a run is the sum of advances, which is a few
thousandths of an em wider than a shaping renderer draws.

## Tests

```console
$ cargo test
```

`tests/golden` compares the rendered SVG byte for byte. If a change is meant to
move a baseline, regenerate it with `hxs` and say why in the commit.

## License

MIT. The bundled font is under the SIL Open Font License 1.1.
