//! Aggregate independent expression budgets without changing their lifetimes.
use super::SourceIndex;
use crate::expr::{WorkBudget, imports::Graph};
use std::{collections::BTreeMap, sync::Arc};

/// Expression work for one input, including charges before an evaluation error.
#[derive(Default)]
pub struct WorkProfile {
    /// Number of independent evaluation budgets used.
    pub budgets: u64,
    /// Total charges across all budgets.
    pub charged: u64,
    /// Input loading and other charges outside known source sites.
    pub unattributed: u64,
    /// Source, one-based line and character column. A string entry uses "hxs".
    /// Embedded libraries use "std:" followed by the filename.
    pub sites: BTreeMap<(Arc<str>, u32, u32), SiteWork>,
}

/// Cumulative work at one source position.
#[derive(Default)]
pub struct SiteWork {
    /// Evaluation attempts, including failures.
    pub visits: u64,
    /// Work charged directly at this position.
    pub exclusive: u64,
    /// Work including nested expressions. Do not sum across sites.
    pub inclusive: u64,
}

impl WorkProfile {
    pub(super) fn record(
        &mut self,
        work: &WorkBudget,
        mut locate: impl FnMut(&Arc<str>, usize) -> Option<(u32, u32)>,
    ) {
        let charged = (WorkBudget::default().remaining() - work.remaining()) as u64;
        self.charged += charged;
        self.unattributed += charged;
        self.budgets += 1;
        for entry in work.sites() {
            let Some(id) = &entry.source_id else { continue };
            let Some((line, col)) = locate(id, entry.span.start) else {
                continue;
            };
            let site = self.sites.entry((id.clone(), line, col)).or_default();
            site.visits += entry.visits as u64;
            site.exclusive += entry.exclusive as u64;
            site.inclusive += entry.inclusive as u64;
            self.unattributed -= entry.exclusive as u64;
        }
    }

    pub(super) fn project(&mut self, work: &WorkBudget, graph: &Graph) {
        let mut indices = BTreeMap::new();
        self.record(work, |id, start| {
            if !Arc::ptr_eq(graph.source_id(id)?, id) {
                return None;
            }
            let index = indices
                .entry(id.clone())
                .or_insert_with(|| SourceIndex::new(graph.source(id).unwrap()));
            Some(index.position(start))
        });
    }
}
