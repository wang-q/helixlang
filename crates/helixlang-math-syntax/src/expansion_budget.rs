//! Cumulative allocation accounting for controlled macro builders.
//! Moving owned data does not consume this budget; it is not an RSS/CPU limit.
use std::cell::RefCell;
use std::fmt::{self, Write};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cost {
    pub tokens: usize,
    pub bytes: usize,
    pub nodes: usize,
}

impl Cost {
    pub(crate) fn checked_add(self, rhs: Self) -> Option<Self> {
        Some(Self {
            tokens: self.tokens.checked_add(rhs.tokens)?,
            bytes: self.bytes.checked_add(rhs.bytes)?,
            nodes: self.nodes.checked_add(rhs.nodes)?,
        })
    }
    pub(crate) fn checked_mul(self, n: usize) -> Option<Self> {
        Some(Self {
            tokens: self.tokens.checked_mul(n)?,
            bytes: self.bytes.checked_mul(n)?,
            nodes: self.nodes.checked_mul(n)?,
        })
    }
    pub(crate) fn token(text: &str) -> Self {
        Self {
            tokens: 1,
            bytes: text.len(),
            nodes: 0,
        }
    }
}

const DEFAULT_LIMITS: Cost = Cost {
    tokens: 100_000,
    bytes: 8 * 1024 * 1024,
    nodes: 100_000,
};

#[derive(Debug)]
pub(crate) struct ExpansionBudget(RefCell<State>);
#[derive(Debug)]
struct State {
    used: Cost,
    limits: Cost,
    calls: usize,
}

#[derive(Debug)]
pub(crate) struct ResourceExceeded {
    site: &'static str,
    used: Cost,
    requested: Option<Cost>,
    limits: Cost,
    calls: usize,
}
impl fmt::Display for ResourceExceeded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Macro expansion resource limit exceeded at {}: used={:?}, requested={:?}, limits={:?}, macro_calls={}",
            self.site, self.used, self.requested, self.limits, self.calls
        )
    }
}
impl std::error::Error for ResourceExceeded {}
impl From<ResourceExceeded> for crate::ParseError {
    fn from(e: ResourceExceeded) -> Self {
        Self::msg(e.to_string())
    }
}

impl Default for ExpansionBudget {
    fn default() -> Self {
        Self::new(DEFAULT_LIMITS)
    }
}
impl ExpansionBudget {
    pub(crate) fn new(limits: Cost) -> Self {
        Self(RefCell::new(State {
            used: Cost::default(),
            limits,
            calls: 0,
        }))
    }
    pub(crate) fn charge(
        &self,
        cost: Option<Cost>,
        site: &'static str,
    ) -> Result<(), ResourceExceeded> {
        let mut s = self.0.borrow_mut();
        if let Some(next) = cost.and_then(|c| s.used.checked_add(c))
            && next.tokens <= s.limits.tokens
            && next.bytes <= s.limits.bytes
            && next.nodes <= s.limits.nodes
        {
            s.used = next;
            return Ok(());
        }
        Err(ResourceExceeded {
            site,
            used: s.used,
            requested: cost,
            limits: s.limits,
            calls: s.calls,
        })
    }
    pub(crate) fn calls(&self, calls: usize) {
        self.0.borrow_mut().calls = calls;
    }

    pub(crate) fn text(&self, text: &str) -> Result<String, ResourceExceeded> {
        self.charge(
            Some(Cost {
                bytes: text.len(),
                ..Cost::default()
            }),
            "text copy",
        )?;
        Ok(text.to_owned())
    }
    // Count formatting without allocating, then reserve before writing any output.
    // Only internal, deterministic Display implementations (str/numbers) are used.
    pub(crate) fn format(
        &self,
        args: fmt::Arguments<'_>,
    ) -> Result<String, ResourceExceeded> {
        struct Counter(Option<usize>);
        impl Write for Counter {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                self.0 = self.0.and_then(|n| n.checked_add(s.len()));
                self.0.map(|_| ()).ok_or(fmt::Error)
            }
        }
        let mut count = Counter(Some(0));
        let _ = count.write_fmt(args);
        self.charge(
            count.0.map(|bytes| Cost {
                bytes,
                ..Cost::default()
            }),
            "formatted text",
        )?;
        let mut out = String::with_capacity(count.0.unwrap());
        out.write_fmt(args)
            .expect("internal formatting is infallible");
        Ok(out)
    }
}
