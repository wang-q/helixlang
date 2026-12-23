//! Run upstream examples against the packaged module.
pub use helixlang::expr::*;

// Keep each reported snippet location relative to its source document.
#[cfg(doctest)]
mod guide {
    #[doc = include_str!("../README.md")]
    struct Readme;

    #[doc = include_str!("../docs/host/README.md")]
    struct GettingStarted;

    #[doc = include_str!("../docs/host/rows.md")]
    struct Rows;

    #[doc = include_str!("../docs/host/functions.md")]
    struct Functions;
}
