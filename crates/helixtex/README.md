# helixtex

Parse a mathematical subset of TeX into a Rust syntax tree. The crate uses
only the standard library. It does not load fonts, lay out formulas or run
a TeX installation.

```rust
use helixtex::{parse, ParseNode};

let formula = parse(r"\frac{1}{\sqrt{x}}").unwrap();
assert!(matches!(formula.as_slice(), [ParseNode::GenFrac { .. }]));
```

Pass a formula without dollar signs. The parser checks command names against
[src/commands.txt](src/commands.txt) before expanding built-in templates.
Unknown commands and unsupported environments return errors. Source positions
are byte offsets in the UTF-8 input.

Run `cargo test -p helixtex` in the workspace or `cargo test --offline` in
a standalone copy of this directory. See [NOTICE](NOTICE) for attribution.
