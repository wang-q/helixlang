# HelixTeX

Current release: unpublished

HelixTeX parses a mathematical subset of TeX into a Rust syntax tree. It uses
only the standard library. The caller handles fonts, layout and rendering.

## Parse a formula

For a sibling checkout, add `helixtex = { path = "../helixtex" }` to your
Cargo dependencies. Pass the formula without surrounding dollar signs.

```rust
use helixtex::{parse, ParseNode};

let nodes = parse(r"\frac{1}{\sqrt{x}}").unwrap();
assert!(matches!(nodes.as_slice(), [ParseNode::GenFrac { .. }]));
let error = parse(r"α+\unknown").unwrap_err();
assert!(error.contains("position 3"));
```

The parser checks commands before expanding built-in macros. It handles
scripts, fractions, roots, accents, operators, scalable delimiters and
matrix-like environments. It rejects document commands, user-defined macros,
chemistry extensions and unrecognized commands. Positions in diagnostics
are zero-based UTF-8 byte offsets when available.

## Run locally

```sh
cargo run --locked --example parse -- '\sum_{i=1}^n i'
cargo test --locked --offline
```

See [the guide](https://github.com/wang-q/helixtex/blob/main/docs/GUIDE.md) for syntax and error handling,
[the command list](https://github.com/wang-q/helixtex/blob/main/src/commands.txt) for letter commands, and
[NOTICE](https://github.com/wang-q/helixtex/blob/main/NOTICE) for attribution. HelixTeX is distributed under the MIT license.
