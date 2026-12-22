//! Deterministic work counters for derivation performance gates.
//!
//! The repository gates derivation performance with machine-independent work
//! evidence instead of elapsed-time thresholds. These counters exist for test
//! builds: outside `cfg(test)` every `count` call compiles to nothing, so
//! shipped derivation carries no instrumentation cost.

/// One measurable unit of derivation work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorkCounter {
    /// Calls into `html_image_descriptors`.
    HtmlDescriptorPasses,
    /// Bytes examined by HTML tag lookahead, literal runs and raw-text searches.
    HtmlScanBytes,
    /// Anchor candidates generated while uniquifying headings.
    AnchorCandidates,
    /// Leaf visits while partitioning Visual Edit prose around nested images.
    VisualPartitionVisits,
}

#[cfg(test)]
use std::cell::Cell;

#[cfg(test)]
thread_local! {
    static HTML_DESCRIPTOR_PASSES: Cell<u64> = const { Cell::new(0) };
    static HTML_SCAN_BYTES: Cell<u64> = const { Cell::new(0) };
    static ANCHOR_CANDIDATES: Cell<u64> = const { Cell::new(0) };
    static VISUAL_PARTITION_VISITS: Cell<u64> = const { Cell::new(0) };
}

#[cfg(test)]
impl WorkCounter {
    fn key(self) -> &'static std::thread::LocalKey<Cell<u64>> {
        match self {
            WorkCounter::HtmlDescriptorPasses => &HTML_DESCRIPTOR_PASSES,
            WorkCounter::HtmlScanBytes => &HTML_SCAN_BYTES,
            WorkCounter::AnchorCandidates => &ANCHOR_CANDIDATES,
            WorkCounter::VisualPartitionVisits => &VISUAL_PARTITION_VISITS,
        }
    }
}

/// Record `amount` units of work. A no-op outside test builds.
#[inline]
pub(crate) fn count(counter: WorkCounter, amount: u64) {
    #[cfg(test)]
    counter
        .key()
        .with(|cell| cell.set(cell.get().saturating_add(amount)));
    #[cfg(not(test))]
    let _ = (counter, amount);
}

/// Read one counter and reset it. Test builds only.
#[cfg(test)]
pub(crate) fn take(counter: WorkCounter) -> u64 {
    counter.key().with(|cell| cell.replace(0))
}
