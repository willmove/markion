//! Conservative source-ranged incremental derivation for Visual Edit.
//!
//! Markdown has document-wide constructs, so this module only reuses regions
//! whose boundaries and source lineage are unambiguous. Full derivation stays
//! the correctness fallback.

use std::{
    cell::{OnceCell, RefCell},
    collections::HashMap,
    ops::Range,
    sync::Arc,
};

use crate::{
    Heading, InlineSpan, MarkdownDocument, MathSource, PreviewBlock, RichText, VisualBlock,
    VisualBlockEditor, VisualBlockPrefix, VisualEditorField, VisualInlineRun, VisualProjection,
    VisualRevealGroup, VisualStructuralEdit,
};

const MAX_PENDING_EDITS: usize = 32;
const MAX_PENDING_CHANGED_BYTES: usize = 256 * 1024;

/// One UTF-8-safe replacement over the previous source version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceEdit {
    pub old_range: Range<usize>,
    pub new_len: usize,
    pub old_version: u64,
    pub new_version: u64,
}

impl SourceEdit {
    pub fn new(
        old_source: &str,
        old_range: Range<usize>,
        new_len: usize,
        old_version: u64,
        new_version: u64,
    ) -> Option<Self> {
        (old_range.start <= old_range.end
            && old_range.end <= old_source.len()
            && old_source.is_char_boundary(old_range.start)
            && old_source.is_char_boundary(old_range.end)
            && new_version == old_version.wrapping_add(1))
        .then_some(Self {
            old_range,
            new_len,
            old_version,
            new_version,
        })
    }

    fn delta(&self) -> Option<isize> {
        let new_len = isize::try_from(self.new_len).ok()?;
        let old_len = isize::try_from(self.old_range.len()).ok()?;
        new_len.checked_sub(old_len)
    }

    /// Map a range only when the edit is wholly outside it. An insertion at a
    /// range start belongs to the suffix; an insertion at its end belongs to
    /// the prefix.
    pub fn map_unchanged_range(&self, range: &Range<usize>) -> Option<Range<usize>> {
        if range.end <= self.old_range.start {
            return Some(range.clone());
        }
        if range.start >= self.old_range.end {
            return shift_range(range, self.delta()?);
        }
        None
    }

    /// Map a range that may contain this edit. A wholly interior edit (including
    /// an insertion at the range start or end) expands the range by the edit
    /// delta. Overlap that crosses a range boundary returns `None`. Edits
    /// wholly outside behave like [`Self::map_unchanged_range`].
    pub fn map_containing_range(&self, range: &Range<usize>) -> Option<Range<usize>> {
        if self.old_range.start >= range.start && self.old_range.end <= range.end {
            return Some(range.start..shift_offset(range.end, self.delta()?)?);
        }
        if range.end <= self.old_range.start {
            return Some(range.clone());
        }
        if range.start >= self.old_range.end {
            return shift_range(range, self.delta()?);
        }
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PendingSourceEdits {
    Full,
    Incremental(Vec<SourceEdit>),
}

impl PendingSourceEdits {
    pub fn record(&mut self, edit: SourceEdit) {
        let Self::Incremental(edits) = self else {
            return;
        };
        let consecutive = edits
            .last()
            .map_or(true, |previous| previous.new_version == edit.old_version);
        let changed_bytes = edits.iter().try_fold(0usize, |total, current| {
            total
                .checked_add(current.old_range.len())?
                .checked_add(current.new_len)
        });
        if !consecutive
            || edits.len() >= MAX_PENDING_EDITS
            || changed_bytes
                .and_then(|total| total.checked_add(edit.old_range.len() + edit.new_len))
                .is_none_or(|total| total > MAX_PENDING_CHANGED_BYTES)
        {
            *self = Self::Full;
            return;
        }
        edits.push(edit);
    }

    pub fn reset_incremental(&mut self) {
        *self = Self::Incremental(Vec::new());
    }

    pub fn edits(&self) -> Option<&[SourceEdit]> {
        match self {
            Self::Full => None,
            Self::Incremental(edits) => Some(edits),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct DerivationCounters {
    pub parsed_regions: usize,
    pub reused_regions: usize,
    pub full_fallbacks: usize,
}

// A reused region travels as one pointer. Keeping text and headings in
// the same lifetime avoids three reference-count pairs per unchanged row.
type CachedRegion = Arc<RegionData>;

#[derive(Debug)]
struct RegionData {
    text: Box<str>,
    blocks: Arc<Vec<PreviewBlock>>,
    headings: Vec<Heading>,
}

#[derive(Debug, Clone)]
pub(crate) struct SourceMappedCache {
    pub version: u64,
    pub source: Arc<str>,
    punctuation_adjacent_bold: bool,
    regions: Vec<CachedRegion>,
    // Both facts belong to this immutable source version. Cache hits, including
    // caret-only frames, must not walk all lines or regions for diagnostics.
    full_parse: OnceCell<bool>,
    preview_count: usize,
    blocks: RefCell<Option<Arc<Vec<PreviewBlock>>>>,
    pub headings: Vec<Heading>,
    pub counters: DerivationCounters,
    // Shares the published flat allocation; region ranges are views into it,
    // not another retained copy of every visual payload.
    visual: Option<Arc<Vec<VisualBlock>>>,
    visual_regions: Vec<Range<usize>>,
}

impl SourceMappedCache {
    /// Observational retained-size estimate for the source-mapped cache.
    /// Region block Arcs that are uniquely owned here are counted; Arcs still
    /// shared with the document's top-level preview cache are left to that site.
    pub(crate) fn estimated_bytes(&self) -> (usize, usize) {
        use crate::document_memory::{headings_bytes, preview_blocks_bytes};

        let mut total = self.source.len() + std::mem::size_of::<Arc<str>>();
        for region in &self.regions {
            total += std::mem::size_of::<CachedRegion>();
            if Arc::strong_count(region) > 1 {
                continue;
            }
            total += region.text.len() + std::mem::size_of::<RegionData>();
            if Arc::strong_count(&region.blocks) == 1 {
                total += preview_blocks_bytes(&region.blocks);
            }
            total += headings_bytes(&region.headings);
        }
        total += headings_bytes(&self.headings);
        if let Some(blocks) = self.blocks.borrow().as_ref()
            && Arc::strong_count(blocks) == 1
        {
            total += preview_blocks_bytes(blocks);
        }
        total += self.visual_regions.capacity() * std::mem::size_of::<Range<usize>>();
        (total, self.regions.len())
    }

    pub fn derive_full(source: &str, version: u64, punctuation_adjacent_bold: bool) -> Self {
        let (blocks, headings) = MarkdownDocument::derive_preview_and_outline_with_bold(
            source,
            punctuation_adjacent_bold,
        );
        let mut cache = Self::from_cached_full(
            source,
            version,
            punctuation_adjacent_bold,
            Arc::new(blocks),
            headings,
        );
        cache.counters.parsed_regions = 1;
        cache.counters.full_fallbacks = 1;
        cache
    }

    pub fn from_cached_full(
        source: &str,
        version: u64,
        punctuation_adjacent_bold: bool,
        blocks: Arc<Vec<PreviewBlock>>,
        headings: Vec<Heading>,
    ) -> Self {
        let parts = split_regions(source);
        let regions = partition_full_derivation(&parts, &blocks, &headings).unwrap_or_else(|| {
            vec![Arc::new(RegionData {
                text: source.into(),
                blocks: blocks.clone(),
                headings: headings.clone(),
            })]
        });
        Self {
            version,
            source: Arc::from(source),
            punctuation_adjacent_bold,
            regions,
            full_parse: OnceCell::new(),
            preview_count: blocks.len(),
            blocks: RefCell::new(Some(blocks)),
            headings,
            visual: None,
            visual_regions: Vec::new(),
            counters: DerivationCounters {
                parsed_regions: 0,
                reused_regions: 0,
                full_fallbacks: 0,
            },
        }
    }

    pub fn update(previous: &Self, source: &str, version: u64, edits: &[SourceEdit]) -> Self {
        let punctuation_adjacent_bold = previous.punctuation_adjacent_bold;
        if edits.is_empty() && previous.version == version && previous.source.as_ref() == source {
            return previous.clone();
        }
        if !valid_edit_chain(previous, source, version, edits)
            || crate::frontmatter::split_front_matter(&previous.source)
                .map(|(_, end)| &previous.source[..end])
                != crate::frontmatter::split_front_matter(source).map(|(_, end)| &source[..end])
            || previous.needs_full_parse()
        {
            return previous.full_fallback(source, version, previous.counters);
        }
        // The one-line proof already identifies the only dirty region.
        // Use that index even with thousands of identical paragraphs.
        let (changed, parts) =
            if let Some((index, parts)) = unchanged_boundaries(previous, source, edits) {
                (Some(index), parts)
            } else {
                if requires_full_parse(source) {
                    let cache = previous.full_fallback(source, version, previous.counters);
                    cache.full_parse.get_or_init(|| true);
                    return cache;
                }
                (None, split_regions(source))
            };
        if parts.is_empty() {
            let mut cache = Self::from_cached_full(
                source,
                version,
                punctuation_adjacent_bold,
                Arc::new(Vec::new()),
                Vec::new(),
            );
            cache.counters.parsed_regions = 1;
            cache.counters.full_fallbacks = previous.counters.full_fallbacks;
            return cache;
        }

        let (prefix, suffix) = if let Some(index) = changed {
            (index, parts.len() - index - 1)
        } else {
            let matches =
                |(old, (_, new)): (&CachedRegion, &(usize, &str))| old.text.as_ref() == *new;
            let prefix = previous
                .regions
                .iter()
                .zip(&parts)
                .take_while(|&pair| matches(pair))
                .count();
            let suffix = previous.regions[prefix..]
                .iter()
                .rev()
                .zip(parts[prefix..].iter().rev())
                .take_while(|&pair| matches(pair))
                .count();
            (prefix, suffix)
        };

        let mut counters = previous.counters;
        let mut regions = Vec::with_capacity(parts.len());
        regions.extend_from_slice(&previous.regions[..prefix]);
        for &(_, part) in &parts[prefix..parts.len() - suffix] {
            regions.push(parse_region(part, punctuation_adjacent_bold));
        }
        regions.extend_from_slice(&previous.regions[previous.regions.len() - suffix..]);
        counters.reused_regions += prefix + suffix;
        counters.parsed_regions += parts.len() - prefix - suffix;
        let preview_count = match changed {
            Some(i) => {
                previous.preview_count - previous.regions[i].blocks.len() + regions[i].blocks.len()
            }
            None => regions.iter().map(|r| r.blocks.len()).sum(),
        };
        let mut headings = Vec::new();
        let heading_range = match changed {
            Some(i) if previous.headings.is_empty() => i..i + 1,
            _ => 0..regions.len(),
        };
        for (region, &(offset, _)) in regions[heading_range.clone()]
            .iter()
            .zip(&parts[heading_range])
        {
            for heading in region.headings.iter() {
                let mut heading = heading.clone();
                if shift_heading(&mut heading, offset as isize).is_none() {
                    return previous.full_fallback(source, version, counters);
                }
                headings.push(heading);
            }
        }

        // In test/debug builds, full derivation is the executable correctness
        // oracle. A mismatch is never published as an incremental mapping.
        #[cfg(debug_assertions)]
        {
            let Some((blocks, _)) = assemble_regions(&regions, &parts) else {
                return previous.full_fallback(source, version, counters);
            };
            let full = MarkdownDocument::derive_preview_and_outline_with_bold(
                source,
                punctuation_adjacent_bold,
            );
            if blocks != full.0 || headings != full.1 {
                let mut cache = Self::from_cached_full(
                    source,
                    version,
                    punctuation_adjacent_bold,
                    Arc::new(full.0),
                    full.1,
                );
                cache.counters.parsed_regions = 1;
                cache.counters.full_fallbacks = counters.full_fallbacks + 1;
                return cache;
            }
        }

        Self {
            version,
            source: Arc::from(source),
            punctuation_adjacent_bold,
            full_parse: OnceCell::from(false),
            preview_count,
            regions,
            blocks: RefCell::new(None),
            headings,
            counters,
            visual: None,
            visual_regions: Vec::new(),
        }
    }

    pub fn preview_count(&self) -> usize {
        self.preview_count
    }

    fn needs_full_parse(&self) -> bool {
        *self
            .full_parse
            .get_or_init(|| requires_full_parse(&self.source))
    }

    pub fn cached_blocks(&self) -> Option<Arc<Vec<PreviewBlock>>> {
        self.blocks.borrow().clone()
    }

    pub fn blocks(&self) -> Arc<Vec<PreviewBlock>> {
        if let Some(blocks) = self.cached_blocks() {
            return blocks;
        }
        let mut offset = 0;
        let parts: Vec<_> = self
            .regions
            .iter()
            .map(|region| {
                let start = offset;
                offset += region.text.len();
                (start, region.text.as_ref())
            })
            .collect();
        let blocks = assemble_regions(&self.regions, &parts)
            .map(|(blocks, _)| blocks)
            .unwrap_or_else(|| {
                MarkdownDocument::derive_preview_and_outline_with_bold(
                    &self.source,
                    self.punctuation_adjacent_bold,
                )
                .0
            });
        let blocks = Arc::new(blocks);
        *self.blocks.borrow_mut() = Some(blocks.clone());
        blocks
    }

    // update() reuses only a prefix and a non-overlapping suffix. Check the
    // actual allocation lineage, not text equality (duplicate paragraphs are
    // common). Everything between the two edges is reconciled as one slice.
    fn shared_edges(&self, previous: &Self) -> (usize, usize) {
        let shared = |(a, b): &(&CachedRegion, &CachedRegion)| Arc::ptr_eq(a, b);
        let prefix = self
            .regions
            .iter()
            .zip(&previous.regions)
            .take_while(shared)
            .count();
        let suffix = self.regions[prefix..]
            .iter()
            .rev()
            .zip(previous.regions[prefix..].iter().rev())
            .take_while(shared)
            .count();
        (prefix, suffix)
    }

    fn changed_visual_range(&self, prefix: usize, suffix: usize, total: usize) -> Range<usize> {
        let start_at = |i: usize| self.visual_regions.get(i).map_or(total, |r| r.start);
        start_at(prefix)..start_at(self.regions.len() - suffix)
    }

    pub fn reconcile_visual(
        &self,
        previous: &Self,
        old: &[VisualBlock],
        new: &mut [VisualBlock],
        edits: &[SourceEdit],
    ) -> usize {
        if self.visual_regions.len() != self.regions.len()
            || previous.visual_regions.len() != previous.regions.len()
        {
            return reconcile_visual_block_ids(&previous.source, &self.source, old, new, edits);
        }
        let (prefix, suffix) = self.shared_edges(previous);
        let old_range = previous.changed_visual_range(prefix, suffix, old.len());
        let new_range = self.changed_visual_range(prefix, suffix, new.len());
        reconcile_visual_block_ids(
            &previous.source,
            &self.source,
            &old[old_range],
            &mut new[new_range],
            edits,
        )
    }

    /// Reuse already-derived visual slices by region lineage. Only absolute
    /// source offsets are relocated; unchanged inline text is never reparsed.
    /// The public vector is shared with the document's per-version cache.
    pub fn build_visual(&mut self, previous: Option<&Self>) -> (Vec<VisualBlock>, usize, usize) {
        // An empty source has no regions to visit but still needs an insertion row.
        if self.source.is_empty()
            || self.needs_full_parse()
            || self
                .regions
                .iter()
                .skip(1)
                .any(|region| crate::frontmatter::split_front_matter(&region.text).is_some())
        {
            let blocks = crate::visual::build_visual_blocks(
                &self.source,
                &self.blocks(),
                self.punctuation_adjacent_bold,
                crate::VisualBlockId::fresh,
            );
            let rebuilt = blocks.len();
            return (blocks, rebuilt, 0);
        }
        let reuse = previous.and_then(|old| {
            if old.visual_regions.len() != old.regions.len() {
                return None;
            }
            let visual = old.visual.as_ref()?;
            let (prefix, suffix) = self.shared_edges(old);
            let delta = self.source.len() as isize - old.source.len() as isize;
            Some((visual, &old.visual_regions, prefix, suffix, delta))
        });
        let mut blocks = Vec::with_capacity(self.preview_count() * 2);
        let mut ranges = Vec::with_capacity(self.regions.len());
        let mut offset = 0;
        let mut rebuilt = 0;
        let mut reused = 0;
        for (index, region) in self.regions.iter().enumerate() {
            let start = blocks.len();
            let check_edges;
            if let Some((visual, ranges, prefix, suffix, shift)) = reuse
                && (index < prefix || index >= self.regions.len() - suffix)
            {
                // The whole suffix moves by the net document length change.
                let (old_index, delta) = if index < prefix {
                    (index, 0)
                } else {
                    (ranges.len() - (self.regions.len() - index), shift)
                };
                // A gap changes height only when the bytes change or it
                // crosses a real document edge. Reused interior gaps already
                // have the right signature, even after an offset shift.
                check_edges = (index == 0) != (old_index == 0)
                    || (index + 1 == self.regions.len()) != (old_index + 1 == ranges.len());
                let old_blocks = &visual[ranges[old_index].clone()];
                for old in old_blocks {
                    blocks.push(old.relocated_by(delta));
                }
                reused += old_blocks.len();
            } else {
                check_edges = true;
                let mut local = crate::visual::build_visual_blocks(
                    &region.text,
                    &region.blocks,
                    self.punctuation_adjacent_bold,
                    crate::VisualBlockId::fresh,
                );
                // Only the document's final region owns an EOF insertion row.
                if index + 1 < self.regions.len()
                    && local.last().is_some_and(|block| {
                        block.source_range.is_empty()
                            && block.source_range.start == region.text.len()
                    })
                {
                    local.pop();
                }
                rebuilt += local.len();
                for mut block in local {
                    shift_visual_block(&mut block, offset as isize).expect("region relocation");
                    blocks.push(block);
                }
            }
            if check_edges {
                // A local end is an artificial EOF. Check rebuilt rows
                // against the real source before publishing their metrics.
                for block in &mut blocks[start..] {
                    if let Some(old) = block.row_height_signature() {
                        let lines = crate::visual::whitespace_visible_line_count(
                            &self.source,
                            block.source_span(),
                        ) as u32;
                        if old != lines {
                            block.height_signature = Some(lines);
                        }
                    }
                }
            }
            ranges.push(start..blocks.len());
            offset += region.text.len();
        }
        // Retain the full construction as an executable oracle, including
        // visual whitespace and container metadata rather than just semantics.
        #[cfg(debug_assertions)]
        {
            let full = crate::visual::build_visual_blocks(
                &self.source,
                &self.blocks(),
                self.punctuation_adjacent_bold,
                crate::VisualBlockId::fresh,
            );
            let equivalent = blocks.len() == full.len()
                && blocks.iter().zip(&full).all(|(block, expected)| {
                    let mut expected = expected.clone();
                    expected.id = block.id;
                    // The diagnostic oracle must not populate the live row cache.
                    block.clone() == expected
                });
            if !equivalent {
                self.visual_regions.clear();
                let rebuilt = full.len();
                return (full, rebuilt, 0);
            }
        }
        self.visual_regions = ranges;
        (blocks, rebuilt, reused)
    }

    pub fn retain_visual(&mut self, blocks: Arc<Vec<VisualBlock>>) {
        self.visual = Some(blocks);
    }

    fn full_fallback(&self, source: &str, version: u64, counters: DerivationCounters) -> Self {
        let mut cache = Self::derive_full(source, version, self.punctuation_adjacent_bold);
        cache.counters.full_fallbacks = counters.full_fallbacks + 1;
        cache.counters.parsed_regions = counters.parsed_regions;
        cache.counters.reused_regions = counters.reused_regions;
        cache
    }
}

fn valid_edit_chain(
    previous: &SourceMappedCache,
    source: &str,
    version: u64,
    edits: &[SourceEdit],
) -> bool {
    let Some(first) = edits.first() else {
        return false;
    };
    if first.old_version != previous.version
        || edits.last().is_none_or(|last| last.new_version != version)
        || edits
            .windows(2)
            .any(|pair| pair[0].new_version != pair[1].old_version)
    {
        return false;
    }
    let mut len = previous.source.len();
    for edit in edits {
        if edit.old_range.end > len {
            return false;
        }
        let Some(next) = len
            .checked_sub(edit.old_range.len())
            .and_then(|value| value.checked_add(edit.new_len))
        else {
            return false;
        };
        len = next;
    }
    len == source.len()
}

fn parse_region(text: &str, punctuation_adjacent_bold: bool) -> CachedRegion {
    let (blocks, headings) =
        MarkdownDocument::derive_preview_and_outline_with_bold(text, punctuation_adjacent_bold);
    Arc::new(RegionData {
        text: text.into(),
        blocks: Arc::new(blocks),
        headings,
    })
}

fn partition_full_derivation(
    parts: &[(usize, &str)],
    blocks: &[PreviewBlock],
    headings: &[Heading],
) -> Option<Vec<CachedRegion>> {
    if parts.is_empty() {
        return Some(Vec::new());
    }
    let mut regions = Vec::with_capacity(parts.len());
    let mut block_index = 0;
    let mut heading_index = 0;
    for &(start, text) in parts {
        let end = start.checked_add(text.len())?;
        let mut local_blocks = Vec::new();
        while let Some(block) = blocks.get(block_index) {
            let range = block.source_range();
            if range.start >= end {
                break;
            }
            if range.start >= start && range.end <= end {
                let mut block = block.clone();
                shift_preview_block(&mut block, -(isize::try_from(start).ok()?))?;
                local_blocks.push(block);
            } else if range.start < end && range.end > start {
                return None;
            }
            block_index += 1;
        }
        let mut local_headings = Vec::new();
        while let Some(heading) = headings.get(heading_index) {
            if heading.offset >= end {
                break;
            }
            // Regions own [start, end). A heading at `end` belongs only to
            // the next region; retaining it here duplicates it on reuse.
            if heading.offset >= start && heading.offset < end {
                let mut heading = heading.clone();
                shift_heading(&mut heading, -(isize::try_from(start).ok()?))?;
                local_headings.push(heading);
            }
            heading_index += 1;
        }
        regions.push(Arc::new(RegionData {
            text: text.into(),
            blocks: Arc::new(local_blocks),
            headings: local_headings,
        }));
    }
    Some(regions)
}

fn assemble_regions(
    regions: &[CachedRegion],
    parts: &[(usize, &str)],
) -> Option<(Vec<PreviewBlock>, Vec<Heading>)> {
    let mut blocks = Vec::new();
    let mut headings = Vec::new();
    for (region, &(start, _)) in regions.iter().zip(parts) {
        let delta = isize::try_from(start).ok()?;
        for block in region.blocks.iter() {
            let mut block = block.clone();
            shift_preview_block(&mut block, delta)?;
            blocks.push(block);
        }
        for heading in region.headings.iter() {
            let mut heading = heading.clone();
            shift_heading(&mut heading, delta)?;
            headings.push(heading);
        }
    }
    Some((blocks, headings))
}

/// With no global syntax in the previous version, a single ordinary line
/// cannot change either scanner's state. Verify the entire unchanged byte
/// prefix and suffix, then adjust the length of just the containing region.
/// The changed region is still parsed normally (including headings).
fn unchanged_boundaries<'a>(
    previous: &SourceMappedCache,
    source: &'a str,
    edits: &[SourceEdit],
) -> Option<(usize, Vec<(usize, &'a str)>)> {
    let [edit] = edits else { return None };
    if previous.regions.len() < 2 {
        // A full parse may not have split cleanly at region boundaries.
        return None;
    }
    let old = previous.source.as_ref();
    let start = edit.old_range.start;
    let end = start.checked_add(edit.new_len)?;
    let prefix = old.get(..start)?;
    let suffix = old.get(edit.old_range.end..)?;
    if !source.starts_with(prefix)
        || !source.ends_with(suffix)
        || source.len() != end.checked_add(suffix.len())?
        || old.get(edit.old_range.clone())?.contains(['\r', '\n'])
        || source.get(start..end)?.contains(['\r', '\n'])
    {
        return None;
    }
    let line = prefix.rfind('\n').map_or(0, |i| i + 1);
    let tail = suffix.find('\n').unwrap_or(suffix.len());
    for raw in [
        old.get(line..edit.old_range.end + tail)?,
        source.get(line..end + tail)?,
    ] {
        let trimmed = raw.trim_start();
        // Neither opens nor closes a fence, continues a region, starts a
        // global reference or changes a blank separator, even inside a fence.
        if trimmed.is_empty()
            || trimmed.starts_with(['`', '~', '['])
            || starts_with_continuation(raw)
            || has_reference_use(raw)
        {
            return None;
        }
    }
    let mut parts = Vec::with_capacity(previous.regions.len());
    let mut prior = 0;
    let mut offset = 0;
    let mut found = None;
    for (index, region) in previous.regions.iter().enumerate() {
        let mut len = region.text.len();
        let next = prior + len;
        if prior <= line && line < next {
            if edit.old_range.end > next {
                return None;
            }
            len = len
                .checked_sub(edit.old_range.len())?
                .checked_add(edit.new_len)?;
            found = Some(index);
        }
        parts.push((offset, source.get(offset..offset + len)?));
        offset += len;
        prior = next;
    }
    (offset == source.len()).then_some((found?, parts))
}

fn split_regions(source: &str) -> Vec<(usize, &str)> {
    if source.is_empty() {
        return Vec::new();
    }
    let mut boundaries = vec![0usize];
    let mut offset = 0usize;
    let mut in_fence: Option<(char, usize)> = None;
    let mut pending_break = false;
    let front_matter_end = crate::frontmatter::split_front_matter(source).map_or(0, |(_, end)| end);
    for line in source.split_inclusive('\n') {
        let line_start = offset;
        offset += line.len();
        if line_start < front_matter_end {
            pending_break = true;
            continue;
        }
        let raw = line.trim_end_matches(['\n', '\r']);
        let trimmed = raw.trim_start();
        if let Some((marker, min_len)) = in_fence {
            if is_closing_fence(trimmed, marker, min_len) {
                in_fence = None;
            }
            continue;
        }
        if let Some(fence) = opening_fence(trimmed) {
            // An indented fence after a blank line is list-item content; only
            // an unindented fence may open a new region. Fence tracking itself
            // stays indentation-agnostic so closing detection is unchanged.
            if pending_break
                && raw.len() == trimmed.len()
                && line_start > *boundaries.last().unwrap()
            {
                boundaries.push(line_start);
            }
            pending_break = false;
            in_fence = Some(fence);
            continue;
        }
        if raw.trim().is_empty() {
            pending_break = true;
            continue;
        }
        if pending_break {
            if !starts_with_continuation(raw) && line_start > *boundaries.last().unwrap() {
                boundaries.push(line_start);
            }
            pending_break = false;
        }
    }
    boundaries
        .iter()
        .copied()
        .zip(
            boundaries
                .iter()
                .copied()
                .skip(1)
                .chain(std::iter::once(source.len())),
        )
        .map(|(start, end)| (start, &source[start..end]))
        .collect()
}

pub(crate) fn opening_fence(trimmed: &str) -> Option<(char, usize)> {
    let marker = trimmed.chars().next()?;
    if !matches!(marker, '`' | '~') {
        return None;
    }
    let count = trimmed.chars().take_while(|ch| *ch == marker).count();
    (count >= 3).then_some((marker, count))
}

pub(crate) fn is_closing_fence(trimmed: &str, marker: char, minimum: usize) -> bool {
    let count = trimmed.chars().take_while(|ch| *ch == marker).count();
    count >= minimum && trimmed[count..].trim().is_empty()
}

fn starts_with_continuation(raw: &str) -> bool {
    // Any leading whitespace can be container continuation: list-item
    // continuation indent equals the marker width (2 spaces for `- `, 3 for
    // `1. `), not the 4 spaces of an indented code block. A boundary inside a
    // container corrupts the standalone region parse, while merging an
    // ordinary indented paragraph into the previous region is merely less
    // incremental reuse.
    if raw.starts_with([' ', '\t']) {
        return true;
    }
    let trimmed = raw.trim_start();
    if trimmed.starts_with('>') || trimmed.starts_with('|') || trimmed.starts_with('<') {
        return true;
    }
    let bytes = trimmed.as_bytes();
    if bytes
        .first()
        .is_some_and(|byte| matches!(byte, b'-' | b'*' | b'+'))
        && bytes.get(1).is_none_or(|byte| matches!(byte, b' ' | b'\t'))
    {
        return true;
    }
    let digits = trimmed.chars().take_while(|ch| ch.is_ascii_digit()).count();
    digits > 0
        && trimmed
            .chars()
            .nth(digits)
            .is_some_and(|delimiter| matches!(delimiter, '.' | ')'))
}

fn requires_full_parse(source: &str) -> bool {
    let body_start = crate::frontmatter::split_front_matter(source).map_or(0, |(_, end)| end);
    let mut fence: Option<(char, usize)> = None;
    for line in source[body_start..].lines() {
        let trimmed = line.trim_start();
        if let Some((marker, minimum)) = fence {
            if is_closing_fence(trimmed, marker, minimum) {
                fence = None;
            }
            continue;
        }
        if let Some(open) = opening_fence(trimmed) {
            fence = Some(open);
            continue;
        }
        if trimmed.starts_with('<')
            || trimmed.starts_with("[^")
            || is_reference_definition(trimmed)
            || has_reference_use(trimmed)
        {
            return true;
        }
    }
    fence.is_some()
}

pub(crate) fn is_reference_definition(line: &str) -> bool {
    line.strip_prefix('[')
        .and_then(|rest| rest.find("]:").map(|close| close))
        .is_some_and(|close| close > 0)
}

fn has_reference_use(line: &str) -> bool {
    line.contains(']') && (line.contains("][") || line.contains("] []"))
}

pub(crate) fn map_range_through_edits(
    range: &Range<usize>,
    edits: &[SourceEdit],
) -> Option<Range<usize>> {
    edits.iter().try_fold(range.clone(), |current, edit| {
        edit.map_unchanged_range(&current)
    })
}

fn map_containing_range_through_edits(
    range: &Range<usize>,
    edits: &[SourceEdit],
) -> Option<Range<usize>> {
    edits.iter().try_fold(range.clone(), |current, edit| {
        edit.map_containing_range(&current)
    })
}

pub(crate) fn reconcile_visual_block_ids(
    old_source: &str,
    new_source: &str,
    old_blocks: &[VisualBlock],
    new_blocks: &mut [VisualBlock],
    edits: &[SourceEdit],
) -> usize {
    let mut candidates = 0usize;
    let mut by_range: HashMap<Range<usize>, Vec<usize>> = HashMap::with_capacity(new_blocks.len());
    for (index, block) in new_blocks.iter().enumerate() {
        by_range
            .entry(block.source_range.clone())
            .or_default()
            .push(index);
    }
    let mut claimed = vec![false; new_blocks.len()];
    let mut matched_old = vec![false; old_blocks.len()];
    for (old_index, old) in old_blocks.iter().enumerate() {
        let Some(mapped_range) = map_range_through_edits(&old.source_range, edits) else {
            continue;
        };
        let Some(old_slice) = old_source.get(old.source_range.clone()) else {
            continue;
        };
        let Some(new_slice) = new_source.get(mapped_range.clone()) else {
            continue;
        };
        if old_slice != new_slice {
            continue;
        }
        let Some(index) = by_range
            .get(&mapped_range)
            .and_then(|indices| indices.first())
            .copied()
        else {
            continue;
        };
        candidates += 1;
        if claimed[index] {
            continue;
        }
        // A regional cache can publish the old identity only after proving
        // source lineage and relocating every piece of its metadata.
        if old.id == new_blocks[index].id {
            claimed[index] = true;
            matched_old[old_index] = true;
            continue;
        }
        let Some(delta) = isize::try_from(mapped_range.start)
            .ok()
            .and_then(|new_start| {
                isize::try_from(old.source_range.start)
                    .ok()
                    .and_then(|old_start| new_start.checked_sub(old_start))
            })
        else {
            continue;
        };
        let quote_group_matches = match (&old.quote_context, &new_blocks[index].quote_context) {
            (None, None) => true,
            (Some(old_quote), Some(new_quote)) => {
                old_quote.group_source_range == new_quote.group_source_range
            }
            _ => false,
        };
        if delta == 0 && quote_group_matches {
            let fresh_id = new_blocks[index].id;
            new_blocks[index].id = old.id;
            if old == &new_blocks[index] {
                claimed[index] = true;
                matched_old[old_index] = true;
            } else {
                new_blocks[index].id = fresh_id;
            }
            continue;
        }

        let mut shifted = old.clone();
        if shift_visual_block(&mut shifted, delta).is_none() {
            continue;
        }
        if let (Some(shifted_quote), Some(candidate_quote)) = (
            shifted.quote_context.as_mut(),
            new_blocks[index].quote_context.as_ref(),
        ) {
            // The containing quote range may grow because of an edit in an
            // earlier sibling even when this leaf's own source is unchanged.
            // Group bounds are navigation metadata, not row identity; edge,
            // depth, marker, and leaf ranges must still match exactly.
            shifted_quote.group_source_range = candidate_quote.group_source_range.clone();
        }
        shifted.id = new_blocks[index].id;
        if shifted == new_blocks[index] {
            new_blocks[index].id = old.id;
            claimed[index] = true;
            matched_old[old_index] = true;
        }
    }

    for (old_index, old) in old_blocks.iter().enumerate() {
        if matched_old[old_index] {
            continue;
        }
        let Some(mapped_range) = map_containing_range_through_edits(&old.source_range, edits)
        else {
            continue;
        };
        let Some(indices) = by_range.get(&mapped_range) else {
            continue;
        };
        let mut matched = None;
        for &index in indices {
            candidates += 1;
            if claimed[index] || new_blocks[index].kind != old.kind {
                continue;
            }
            if matched.is_some() {
                matched = None;
                break;
            }
            matched = Some(index);
        }
        if let Some(index) = matched {
            new_blocks[index].id = old.id;
            claimed[index] = true;
        }
    }
    candidates
}

pub(crate) fn shift_range(range: &Range<usize>, delta: isize) -> Option<Range<usize>> {
    Some(shift_offset(range.start, delta)?..shift_offset(range.end, delta)?)
}

fn shift_offset(offset: usize, delta: isize) -> Option<usize> {
    if delta >= 0 {
        offset.checked_add(usize::try_from(delta).ok()?)
    } else {
        offset.checked_sub(delta.unsigned_abs())
    }
}

fn shift_math(math: &mut MathSource, delta: isize) -> Option<()> {
    math.source_range = shift_range(&math.source_range, delta)?;
    Some(())
}

fn shift_inline_span(span: &mut InlineSpan, delta: isize) -> Option<()> {
    if let Some(math) = span.math.as_mut() {
        shift_math(math, delta)?;
    }
    Some(())
}

fn shift_rich_text(text: &mut RichText, delta: isize) -> Option<()> {
    if delta == 0 || !text.spans.iter().any(|span| span.math.is_some()) {
        return Some(());
    }
    for span in &mut text.spans {
        shift_inline_span(span, delta)?;
    }
    Some(())
}

pub(crate) fn shift_preview_block(block: &mut PreviewBlock, delta: isize) -> Option<()> {
    match block {
        PreviewBlock::Heading {
            text, source_range, ..
        }
        | PreviewBlock::Paragraph {
            text, source_range, ..
        }
        | PreviewBlock::FootnoteDefinition {
            text, source_range, ..
        }
        | PreviewBlock::DefinitionTerm { text, source_range }
        | PreviewBlock::DefinitionDetail { text, source_range } => {
            *source_range = shift_range(source_range, delta)?;
            shift_rich_text(text, delta)?;
        }
        PreviewBlock::ListItem {
            text,
            source_range,
            subtree_end,
            ..
        } => {
            *source_range = shift_range(source_range, delta)?;
            *subtree_end = shift_offset(*subtree_end, delta)?;
            shift_rich_text(text, delta)?;
        }
        PreviewBlock::BlockQuote {
            children,
            source_range,
            ..
        } => {
            *source_range = shift_range(source_range, delta)?;
            for child in children {
                shift_preview_block(child, delta)?;
            }
        }
        PreviewBlock::CodeBlock { source_range, .. }
        | PreviewBlock::MathBlock { source_range, .. }
        | PreviewBlock::Html { source_range, .. }
        | PreviewBlock::Image { source_range, .. }
        | PreviewBlock::Rule { source_range }
        | PreviewBlock::TableOfContents { source_range } => {
            *source_range = shift_range(source_range, delta)?;
        }
        PreviewBlock::Table {
            source_range, rows, ..
        } => {
            *source_range = shift_range(source_range, delta)?;
            for cell in rows.iter_mut().flatten() {
                shift_rich_text(cell, delta)?;
            }
        }
    }
    Some(())
}

pub(crate) fn shift_heading(heading: &mut Heading, delta: isize) -> Option<()> {
    heading.offset = shift_offset(heading.offset, delta)?;
    Some(())
}

fn shift_run(run: &mut VisualInlineRun, delta: isize) -> Option<()> {
    run.source_range = shift_range(&run.source_range, delta)?;
    run.content_range = shift_range(&run.content_range, delta)?;
    if let Some(range) = run.link_target_range.as_mut() {
        *range = shift_range(range, delta)?;
    }
    if let Some(math) = run.math.as_mut() {
        shift_math(math, delta)?;
    }
    Some(())
}

fn shift_reveal_group(group: &mut VisualRevealGroup, delta: isize) -> Option<()> {
    group.source_range = shift_range(&group.source_range, delta)?;
    for range in &mut group.content_ranges {
        *range = shift_range(range, delta)?;
    }
    if let Some(range) = group.link_target_range.as_mut() {
        *range = shift_range(range, delta)?;
    }
    Some(())
}

fn shift_prefix(prefix: &mut VisualBlockPrefix, delta: isize) -> Option<()> {
    prefix.indentation_range = shift_range(&prefix.indentation_range, delta)?;
    prefix.source_range = shift_range(&prefix.source_range, delta)?;
    Some(())
}

fn shift_editor_field(field: &mut VisualEditorField, delta: isize) -> Option<()> {
    field.source_range = shift_range(&field.source_range, delta)?;
    Some(())
}

fn shift_block_editor(editor: &mut VisualBlockEditor, delta: isize) -> Option<()> {
    match editor {
        VisualBlockEditor::Code {
            opening_fence,
            payload,
            info_range,
            info,
            closing_fence,
        } => {
            *opening_fence = shift_range(opening_fence, delta)?;
            shift_editor_field(payload, delta)?;
            if let Some(range) = info_range {
                *range = shift_range(range, delta)?;
            }
            shift_editor_field(info, delta)?;
            *closing_fence = shift_range(closing_fence, delta)?;
        }
        VisualBlockEditor::Math {
            opening_delimiter,
            payload,
            closing_delimiter,
        } => {
            *opening_delimiter = shift_range(opening_delimiter, delta)?;
            shift_editor_field(payload, delta)?;
            *closing_delimiter = shift_range(closing_delimiter, delta)?;
        }
        VisualBlockEditor::Table { cells } => {
            for cell in cells {
                shift_editor_field(&mut cell.field, delta)?;
            }
        }
        VisualBlockEditor::Html { payload } | VisualBlockEditor::FrontMatter { payload } => {
            shift_editor_field(payload, delta)?;
        }
        VisualBlockEditor::Image {
            payload,
            data_uri_fingerprint: _,
        } => {
            shift_editor_field(payload, delta)?;
        }
    }
    Some(())
}

pub(crate) fn shift_visual_block(block: &mut VisualBlock, delta: isize) -> Option<()> {
    if delta == 0 {
        return Some(());
    }
    shift_visual_content(block.content_mut(), delta)
}

pub(crate) fn shift_visual_content(
    block: &mut crate::model::VisualBlockContent,
    delta: isize,
) -> Option<()> {
    block.source_range = shift_range(&block.source_range, delta)?;
    if let Some(end) = &mut block.list_subtree_end {
        *end = shift_offset(*end, delta)?;
    }
    if let crate::VisualBlockKind::Table { rows, .. } = &mut block.kind {
        for cell in rows.iter_mut().flatten() {
            shift_rich_text(cell, delta)?;
        }
    }
    for run in &mut block.editable_runs {
        shift_run(run, delta)?;
    }
    for group in &mut block.reveal_groups {
        shift_reveal_group(group, delta)?;
    }
    for range in &mut block.marker_ranges {
        *range = shift_range(range, delta)?;
    }
    if let Some(prefix) = block.block_prefix.as_mut() {
        shift_prefix(prefix, delta)?;
    }
    if let Some(quote) = block.quote_context.as_mut() {
        for range in &mut quote.marker_ranges {
            *range = shift_range(range, delta)?;
        }
        quote.leaf_source_range = shift_range(&quote.leaf_source_range, delta)?;
        quote.group_source_range = shift_range(&quote.group_source_range, delta)?;
    }
    if let Some(editor) = block.editor.as_mut() {
        shift_block_editor(editor, delta)?;
    }
    Some(())
}

#[allow(dead_code)]
pub(crate) fn shift_projection(projection: &mut VisualProjection, delta: isize) -> Option<()> {
    for segment in &mut projection.segments {
        segment.source_range = shift_range(&segment.source_range, delta)?;
    }
    for range in &mut projection.revealed_source_ranges {
        *range = shift_range(range, delta)?;
    }
    projection.source_anchor = shift_offset(projection.source_anchor, delta)?;
    Some(())
}

#[allow(dead_code)]
pub(crate) fn shift_structural_edit(edit: &mut VisualStructuralEdit, delta: isize) -> Option<()> {
    edit.range = shift_range(&edit.range, delta)?;
    edit.selection_after = shift_range(&edit.selection_after, delta)?;
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VisualBlockId;

    #[test]
    fn one_line_boundary_reuse_agrees_with_both_scanners() {
        let old = "# Intro\r\n\r\n第二段\r\n\r\n```rust\nsome code\n```\n\nend";
        let cache = SourceMappedCache::derive_full(old, 1, false);
        assert!(!cache.needs_full_parse());
        let mut reused = 0;
        for (start, ch) in old.char_indices().chain(std::iter::once((old.len(), '\0'))) {
            for replacement in ["x", "🙂", "", "\n", ">", "```", "[^", "][", "  ", "12. "] {
                for remove in [0, ch.len_utf8()] {
                    let end = start + remove;
                    if end > old.len() {
                        continue;
                    }
                    let mut next = old.to_owned();
                    next.replace_range(start..end, replacement);
                    let edit = SourceEdit::new(old, start..end, replacement.len(), 1, 2).unwrap();
                    if let Some((_, parts)) = unchanged_boundaries(&cache, &next, &[edit]) {
                        assert!(!requires_full_parse(&next), "{next:?}");
                        assert_eq!(parts, split_regions(&next), "{next:?}");
                        reused += 1;
                    }
                }
            }
        }
        assert!(reused > 100);
        let edit = SourceEdit::new(old, 0..0, 1, 1, 2).unwrap();
        assert!(unchanged_boundaries(&cache, &format!("{old}x"), &[edit]).is_none());
    }

    #[test]
    fn punctuation_adjacent_bold_keeps_quoted_and_ordinary_spans_separate() {
        let source = "开头\n\n的**精品独家漫剧**及**“真人+AI特效”混合剧**给予\n\n结束";
        let mut document = MarkdownDocument::from_text(source);
        document.set_punctuation_adjacent_bold(true);
        let preview = document.preview_blocks_shared();
        let PreviewBlock::Paragraph { text, .. } = &preview[1] else {
            panic!("expected a paragraph");
        };
        let expected = [
            ("的", false),
            ("精品独家漫剧", true),
            ("及", false),
            ("“真人+AI特效”混合剧", true),
            ("给予", false),
        ];
        assert_eq!(
            text.spans
                .iter()
                .map(|span| (span.text.as_str(), span.style.bold))
                .collect::<Vec<_>>(),
            expected
        );
        assert!(
            document.render_html_fragment().contains(
                "的<strong>精品独家漫剧</strong>及<strong>“真人+AI特效”混合剧</strong>给予"
            )
        );
        let visual = document.visual_blocks_shared();
        let paragraph = visual.iter().find(|b| b.reveal_groups.len() == 2).unwrap();
        assert_eq!(
            paragraph
                .editable_runs
                .iter()
                .map(|run| (run.visible_text.as_str(), run.style.bold))
                .collect::<Vec<_>>(),
            expected
        );
        let quoted = &paragraph.reveal_groups[1];
        assert_eq!(quoted.kind, crate::VisualRevealKind::Strong);
        let Range { start, end } = quoted.source_range;
        assert_eq!(&source[start..end], "**“真人+AI特效”混合剧**");
        assert!(paragraph.marker_ranges.contains(&(start..start + 2)));
        assert!(paragraph.marker_ranges.contains(&(end - 2..end)));

        let offset = source.find("真人").unwrap();
        document.insert(offset, "高清");
        assert_incremental_visual_matches_full(&document);
    }

    #[test]
    fn punctuation_adjacent_bold_keeps_exact_incremental_visual_ranges() {
        let source =
            "开头\n\n负责**模拟电路、PCIe / HBM 接口（PHY）**以及部分**SRAM 缓存**。\n\n结束";
        let mut document = MarkdownDocument::from_text(source);
        let disabled_preview = document.preview_blocks_shared();
        document.visual_blocks_shared();
        let version = document.version();
        document.set_punctuation_adjacent_bold(true);
        assert_eq!(document.version(), version);
        assert_eq!(document.text(), source);
        assert!(!document.is_dirty());
        assert_ne!(document.preview_blocks_shared(), disabled_preview);
        assert!(document.render_html_fragment().contains(
            "<strong>模拟电路、PCIe / HBM 接口（PHY）</strong>以及部分<strong>SRAM 缓存</strong>"
        ));

        let visual = document.visual_blocks_shared();
        let paragraph = visual
            .iter()
            .find(|block| block.reveal_groups.len() == 2)
            .unwrap();
        let group = &paragraph.reveal_groups[0];
        assert_eq!(group.kind, crate::VisualRevealKind::Strong);
        assert_eq!(
            &source[group.source_range.clone()],
            "**模拟电路、PCIe / HBM 接口（PHY）**"
        );
        assert_eq!(
            &source[group.content_ranges[0].clone()],
            "模拟电路、PCIe / HBM 接口（PHY）"
        );
        let closing = group.source_range.end - 2..group.source_range.end;
        assert!(paragraph.marker_ranges.contains(&closing));
        assert!(
            paragraph
                .editable_runs
                .iter()
                .any(|run| run.visible_text == "以及部分" && !run.style.bold)
        );

        let start = source.find("模拟电路").unwrap();
        document.replace_range(start..start + "模拟电路".len(), "高速 SerDes");
        assert_incremental_visual_matches_full(&document);
    }

    fn assert_incremental_visual_matches_full(document: &MarkdownDocument) {
        let incremental = document.visual_blocks();
        let full = document.clone().visual_blocks();
        assert_eq!(incremental.len(), full.len());
        for (mut block, expected) in incremental.into_iter().zip(full) {
            block.id = expected.id;
            assert_eq!(block, expected);
        }
        assert!(document.source_mapped_derivation_counters().reused_regions > 0);
    }

    #[test]
    fn intact_suffix_defers_relocation_and_keeps_snapshots_independent() {
        let source = "first paragraph\n\n".to_string()
            + &"正文 **bold** and `code`.\n\n".repeat(80)
            + "tail **final**!";
        let mut doc = MarkdownDocument::from_text(&source);
        let before = doc.visual_blocks_shared();
        let original = before.last().unwrap();
        for edit in ["甲", "🙂", "乙"] {
            doc.insert(1, edit);
            let blocks = doc.visual_blocks_shared();
            let last = blocks.last().unwrap();
            let delta = doc.text().len() - source.len();
            assert_eq!(original.id, last.id);
            assert!(Arc::ptr_eq(
                original.retained_contents().next().unwrap(),
                last.retained_contents().next().unwrap()
            ));
            assert_eq!(last.source_span().end, original.source_range.end + delta);
            assert!(last.touches_offset(last.source_span().start));
            assert!(!last.may_contain_images());
            let caret = 1;
            assert!(doc.visual_editor_edge_target(caret, false).is_none());
            assert!(
                doc.visual_editor_tab_target(&(caret..caret), true)
                    .is_none()
            );
            assert_eq!(last.retained_contents().count(), 1);
            let mut copy = last.clone();
            copy.marker_ranges.clear();
            assert_eq!(copy.source_span(), last.source_span());
            assert_eq!(last.source_range, last.source_span());
            assert_eq!(last.retained_contents().count(), 2);
            assert_incremental_visual_matches_full(&doc);
        }
        doc.replace_range(1..1 + "乙🙂甲".len(), "");
        assert_eq!(doc.text(), source);
        assert_eq!(doc.visual_blocks_shared().last().unwrap(), original);
        assert_eq!(original.retained_contents().count(), 1);
    }

    #[test]
    fn local_visual_edit_rebuilds_only_the_changed_region() {
        let text: String = (0..500)
            .map(|index| format!("Paragraph {index} with **bold** and 中文.\n\n"))
            .collect();
        let mut document = MarkdownDocument::from_text(&text);
        let old = document.visual_blocks_shared();
        let offset = text.find("Paragraph 250").unwrap() + "Paragraph ".len();
        document.insert(offset, "new ");
        let (actual, profile) = document.visual_blocks_shared_with_profile();
        assert!(profile.rebuilt_visual_blocks <= 4, "{profile:?}");
        assert!(profile.reused_visual_blocks >= 998, "{profile:?}");
        let fresh = MarkdownDocument::from_text(document.text()).visual_blocks_shared();
        assert_eq!(actual.len(), fresh.len());
        for (actual, fresh) in actual.iter().zip(fresh.iter()) {
            let mut fresh = fresh.clone();
            fresh.id = actual.id;
            assert_eq!(actual, &fresh);
        }
        assert_eq!(old[0].id, actual[0].id);
        assert!(Arc::ptr_eq(&actual, &document.visual_blocks_shared()));
    }

    #[test]
    fn stable_front_matter_does_not_make_body_edits_global() {
        let body: String = (0..300)
            .map(|index| format!("Paragraph {index} **内容**.\n\n"))
            .collect();
        let mut doc = MarkdownDocument::from_text(format!(
            "---\ntitle: Test\n\ncustom: value\n---\n\n{body}"
        ));
        let old = doc.visual_blocks_shared();
        let offset = doc.text().find("Paragraph 150").unwrap() + 10;
        doc.insert(offset, "new ");
        let (actual, profile) = doc.visual_blocks_shared_with_profile();
        assert!(profile.rebuilt_visual_blocks < 10, "{profile:?}");
        assert!(profile.reused_visual_blocks >= 590, "{profile:?}");
        assert_eq!(old[0].id, actual[0].id);
        let fresh = MarkdownDocument::from_text(doc.text()).visual_blocks_shared();
        for (actual, fresh) in actual.iter().zip(fresh.iter()) {
            let mut expected = fresh.clone();
            expected.id = actual.id;
            assert_eq!(actual, &expected);
        }
    }

    #[test]
    fn edit_chain_maps_utf8_safe_prefix_and_suffix_ranges() {
        let source = "alpha\n\n中间\n\nomega";
        let insertion = source.find("中").unwrap();
        let edit = SourceEdit::new(source, insertion..insertion, "新".len(), 4, 5).unwrap();
        assert_eq!(edit.map_unchanged_range(&(0..5)), Some(0..5));
        let suffix = source.find("omega").unwrap();
        assert_eq!(
            edit.map_unchanged_range(&(suffix..source.len())),
            Some(suffix + 3..source.len() + 3)
        );
        assert_eq!(
            edit.map_unchanged_range(&(insertion - 1..insertion + 3)),
            None
        );
        assert!(SourceEdit::new(source, insertion + 1..insertion + 1, 0, 4, 5).is_none());
    }

    #[test]
    fn containing_range_expands_interior_edits_and_rejects_boundary_overlap() {
        let source = "alpha\n\n中间\n\nomega";
        let insertion = source.find("中").unwrap();
        let edit = SourceEdit::new(source, insertion..insertion, "新".len(), 4, 5).unwrap();
        let block = (source.find("中").unwrap() - 1)..(source.find("间").unwrap() + 3);
        assert_eq!(
            edit.map_containing_range(&block),
            Some(block.start..block.end + 3)
        );
        assert_eq!(edit.map_containing_range(&(0..5)), Some(0..5));
        let suffix = source.find("omega").unwrap();
        assert_eq!(
            edit.map_containing_range(&(suffix..source.len())),
            Some(suffix + 3..source.len() + 3)
        );
        let overlap = SourceEdit::new("abcdefghij", 3..8, 2, 1, 2).unwrap();
        assert_eq!(overlap.map_containing_range(&(0..5)), None);

        let end_insert = SourceEdit::new(source, 5..5, 1, 1, 2).unwrap();
        assert_eq!(end_insert.map_containing_range(&(0..5)), Some(0..6));
        let start_insert = SourceEdit::new(source, 0..0, 1, 1, 2).unwrap();
        assert_eq!(start_insert.map_containing_range(&(0..5)), Some(0..6));
    }

    #[test]
    fn cached_region_outline_contains_each_source_heading_once() {
        for source in [
            "# One\n\n## Two\n",
            "# 根\n\n正文。\n\n## 末尾",
            "One\n===\n\nTwo\n---\n",
            "# Same\n\n## Same\n\n### Same",
            "#\n\n##\n",
            "# One\r\n\r\n## Two\r\n",
        ] {
            let parts = split_regions(source);
            let full = MarkdownDocument::derive_preview_and_outline(source);
            let cached_blocks = Arc::new(full.0);
            for cache in [
                SourceMappedCache::derive_full(source, 1, false),
                SourceMappedCache::from_cached_full(
                    source,
                    1,
                    false,
                    cached_blocks.clone(),
                    full.1.clone(),
                ),
            ] {
                let (blocks, headings) = assemble_regions(&cache.regions, &parts).unwrap();
                assert_eq!(headings, full.1, "{source:?}");
                assert_eq!(&blocks, cached_blocks.as_ref(), "{source:?}");
            }
        }
    }

    #[test]
    fn heading_rename_stays_incremental_without_outline_duplicates() {
        let mut document = MarkdownDocument::from_text("# One\n\n## Two\n\n### Three\n");
        document.visual_blocks_shared();
        let before = document.source_mapped_derivation_counters();
        let start = document.text().find("Two").unwrap();
        document.replace_range(start..start + 3, "Changed");
        document.visual_blocks_shared();
        let fresh = MarkdownDocument::from_text(document.text());
        assert_eq!(document.outline(), fresh.outline());
        let after = document.source_mapped_derivation_counters();
        assert_eq!(after.full_fallbacks, before.full_fallbacks);
        assert!(after.reused_regions > before.reused_regions);
    }

    #[test]
    fn heading_edits_match_full_outline_without_oracle_repair() {
        let source = "# 根\n\n正文。\n\n## 中间\n\n正文二。\n\n### 末尾\n";
        let middle = source.find("## 中间").unwrap();
        let mut edits = vec![
            (middle..middle, "## 新节\n\n"),
            (middle..middle + "## 中间\n\n".len(), ""),
        ];
        for title in ["根", "中间", "末尾"] {
            let start = source.find(title).unwrap();
            for replacement in ["改", "更长的新标题", ""] {
                edits.push((start..start + title.len(), replacement));
            }
        }
        for (range, replacement) in edits {
            let mut document = MarkdownDocument::from_text(source);
            // Cover both cold derivation and seeding from a background/full
            // preview result already installed for the current version.
            let (blocks, headings) = MarkdownDocument::derive_preview_and_outline(source);
            document.install_derived(document.version(), Arc::new(blocks), headings);
            document.visual_blocks_shared();
            let before = document.source_mapped_derivation_counters();
            document.replace_range(range.clone(), replacement);
            document.visual_blocks_shared();
            let fresh = MarkdownDocument::from_text(document.text());
            assert_eq!(
                document.outline(),
                fresh.outline(),
                "{range:?} -> {replacement:?}"
            );
            assert_eq!(document.preview_blocks(), fresh.preview_blocks());
            let after = document.source_mapped_derivation_counters();
            assert_eq!(after.full_fallbacks, before.full_fallbacks);
            assert!(after.reused_regions > before.reused_regions);
        }

        let mut document = MarkdownDocument::from_text("# Same\n\n## Same\n\n### 末尾\n");
        document.visual_blocks_shared();
        let before = document.source_mapped_derivation_counters();
        for (old, new) in [
            ("末尾", "三、新标题"),
            ("三、新标题", "再次修改"),
            ("再次修改", "末尾"),
        ] {
            let start = document.text().find(old).unwrap();
            document.replace_range(start..start + old.len(), new);
            document.visual_blocks_shared();
            assert_eq!(
                document.outline(),
                MarkdownDocument::from_text(document.text()).outline()
            );
            assert_eq!(
                document.outline().len(),
                3,
                "authored duplicate titles must remain"
            );
            assert_eq!(
                document.source_mapped_derivation_counters().full_fallbacks,
                before.full_fallbacks
            );
        }
    }

    #[test]
    fn one_line_update_shares_both_edges_and_keeps_heading_and_gap_geometry() {
        let text = "重复内容\r\n\r\n".repeat(512);
        let start = text.len() / 2;
        let mut previous = SourceMappedCache::derive_full(&text, 11, false);
        let (old, _, _) = previous.build_visual(None);
        previous.retain_visual(Arc::new(old));
        let mut source = text.clone();
        source.insert_str(start, "## ");
        let edit = SourceEdit::new(&text, start..start, 3, 11, 12).unwrap();
        let mut next = SourceMappedCache::update(&previous, &source, 12, &[edit]);
        assert_eq!(next.shared_edges(&previous), (256, 255));
        assert_eq!(next.headings.len(), 1);
        assert_eq!(next.headings[0].offset, start);
        assert_eq!(next.preview_count(), next.blocks().len());
        let (blocks, rebuilt, reused) = next.build_visual(Some(&previous));
        assert!(rebuilt <= 3 && reused >= 511);
        let fresh = MarkdownDocument::from_text(&source).visual_blocks();
        assert_eq!(blocks.len(), fresh.len());
        for (block, other) in blocks.iter().zip(fresh) {
            assert_eq!(block.source_span(), other.source_span());
            assert_eq!(block.row_height_signature(), other.row_height_signature());
        }
    }

    #[test]
    fn incremental_regions_equal_full_derivation_and_reuse_suffix() {
        let old = "# One\n\nFirst paragraph.\n\nSecond paragraph.\n";
        let previous = SourceMappedCache::derive_full(old, 10, false);
        let start = old.find("First").unwrap();
        let mut current = old.to_string();
        current.replace_range(start..start + 5, "Changed");
        let edit = SourceEdit::new(old, start..start + 5, 7, 10, 11).unwrap();
        let next = SourceMappedCache::update(&previous, &current, 11, &[edit]);
        let full = MarkdownDocument::derive_preview_and_outline(&current);
        assert_eq!(next.blocks().as_ref(), &full.0);
        assert_eq!(next.headings, full.1);
        assert!(next.counters.reused_regions >= 2);
    }

    #[test]
    fn global_context_is_cached_per_version_and_invalidated_on_edits() {
        let first = "中文\r\n\r\nbody\r\n\r\ntail";
        let mut previous = SourceMappedCache::derive_full(first, 0, false);
        assert!(previous.full_parse.get().is_none());
        previous.build_visual(None);
        assert_eq!(previous.full_parse.get(), Some(&false));
        for suffix in [
            " local",
            "\n\n[ref]: /path",
            "\n\n```rs\n",
            "\n\n[x][ref]",
            "\n\n[^n]: text",
        ] {
            let source = format!("{first}{suffix}");
            let edit =
                SourceEdit::new(first, first.len()..first.len(), suffix.len(), 0, 1).unwrap();
            let mut next = SourceMappedCache::update(&previous, &source, 1, &[edit]);
            let global = suffix != " local";
            assert_eq!(next.full_parse.get(), Some(&global));
            assert_eq!(
                next.counters.full_fallbacks > previous.counters.full_fallbacks,
                global
            );
            next.build_visual(Some(&previous));
            assert_eq!(next.full_parse.get(), Some(&global));
            assert_eq!(previous.full_parse.get(), Some(&false));
            let undo = SourceEdit::new(&source, first.len()..source.len(), 0, 1, 2).unwrap();
            let mut restored = SourceMappedCache::update(&next, first, 2, &[undo]);
            restored.build_visual(Some(&next));
            assert_eq!(restored.full_parse.get(), Some(&false));
        }
    }

    #[test]
    fn middle_region_insertion_and_removal_preserve_both_edges() {
        let original = "首段\r\n\r\nsecond\r\n\r\nthird\r\n\r\n尾段";
        let mut doc = MarkdownDocument::from_text(original);
        let before = doc.visual_blocks_shared();
        let at = original.find("second").unwrap();
        let added = "新段 **bold**\r\n\r\n";
        for (removed, inserted) in [(0, added), (added.len(), "")] {
            doc.replace_range(at..at + removed, inserted);
            let actual = doc.visual_blocks_shared();
            let expected = MarkdownDocument::from_text(doc.text()).visual_blocks_shared();
            assert_eq!(actual.len(), expected.len());
            for (block, fresh) in actual.iter().zip(expected.iter()) {
                assert_eq!(**block, **fresh);
            }
            assert_eq!(actual[0].id, before[0].id);
            assert_eq!(actual.last().unwrap().id, before.last().unwrap().id);
        }
        assert_eq!(doc.text(), original);
    }

    #[test]
    fn global_constructs_force_full_fallback() {
        let old = "See [site][ref].\n\n[ref]: https://example.com\n";
        let previous = SourceMappedCache::derive_full(old, 20, false);
        let mut current = old.to_string();
        current.insert_str(0, "Now ");
        let edit = SourceEdit::new(old, 0..0, 4, 20, 21).unwrap();
        let next = SourceMappedCache::update(&previous, &current, 21, &[edit]);
        assert!(next.counters.full_fallbacks > previous.counters.full_fallbacks);
    }

    #[test]
    fn range_visitors_shift_nested_math_and_structural_edits() {
        let mut block = MarkdownDocument::from_text("Text $x$\n")
            .preview_blocks()
            .remove(0);
        shift_preview_block(&mut block, 8).unwrap();
        assert_eq!(block.source_range(), &(8..17));
        let mut edit = VisualStructuralEdit {
            range: 2..4,
            replacement: "x".into(),
            selection_after: 3..3,
        };
        shift_structural_edit(&mut edit, 5).unwrap();
        assert_eq!(edit.range, 7..9);
        assert_eq!(edit.selection_after, 8..8);
        assert!(shift_range(&(0..1), -1).is_none());
    }

    #[test]
    fn stable_ids_follow_source_lineage_not_equal_text() {
        let mut document = MarkdownDocument::from_text("same\n\nsame\n\ntail\n");
        let original = document.visual_blocks();
        assert_eq!(original.len(), 6);
        let first_id = original[0].id;
        let second_id = original[2].id;
        let tail_id = original[4].id;

        document.replace_range(0..4, "changed");
        let updated = document.visual_blocks();
        assert_eq!(updated[0].id, first_id);
        assert_eq!(updated[2].id, second_id);
        assert_eq!(updated[4].id, tail_id);
        assert_eq!(updated[2].source_range.start, 9);

        document.insert(0, "prefix\n\n");
        let prefixed = document.visual_blocks();
        assert_eq!(prefixed[4].id, second_id);
        assert_eq!(prefixed[6].id, tail_id);
    }

    #[test]
    fn quoted_siblings_keep_ids_while_changed_or_split_rows_do_not() {
        let source = "> intro\n>\n> 1. one\n> 2. two\n>\n> outro\n";
        let mut document = MarkdownDocument::from_text(source);
        let original = document.visual_blocks();
        let id_for = |blocks: &[VisualBlock], source: &str, needle: &str| {
            blocks
                .iter()
                .find(|block| source[block.source_range.clone()].contains(needle))
                .map(|block| block.id)
                .unwrap()
        };
        let one_id = id_for(&original, source, "one");
        let two_id = id_for(&original, source, "two");
        let outro_id = id_for(&original, source, "outro");

        let one = document.text().find("one").unwrap();
        document.replace_range(one..one + 3, "changed-one");
        let updated = document.visual_blocks();
        assert_eq!(id_for(&updated, document.text(), "changed-one"), one_id);
        assert_eq!(id_for(&updated, document.text(), "two"), two_id);
        assert_eq!(id_for(&updated, document.text(), "outro"), outro_id);

        let outro = document.text().find("outro").unwrap() + 3;
        document.insert(outro, "\n>\n> ");
        let split = document.visual_blocks();
        assert!(!split.iter().any(|block| block.id == outro_id));
    }

    #[test]
    fn in_place_same_kind_edits_keep_visual_block_ids() {
        let mut document = MarkdownDocument::from_text("# Title\n\nbody text\n\n- item\n- other\n");
        let original = document.visual_blocks();
        let heading_id = original[0].id;
        let body_id = original
            .iter()
            .find(|block| document.text()[block.source_range.clone()].contains("body"))
            .unwrap()
            .id;
        let item_id = original
            .iter()
            .find(|block| document.text()[block.source_range.clone()].contains("item"))
            .unwrap()
            .id;
        let other_id = original
            .iter()
            .find(|block| document.text()[block.source_range.clone()].contains("other"))
            .unwrap()
            .id;

        let title = document.text().find("Title").unwrap();
        document.replace_range(title..title + 5, "Hello");
        let after_heading = document.visual_blocks();
        assert_eq!(after_heading[0].id, heading_id);
        assert_eq!(
            after_heading
                .iter()
                .find(|block| document.text()[block.source_range.clone()].contains("body"))
                .unwrap()
                .id,
            body_id
        );

        let body = document.text().find("body").unwrap();
        document.replace_range(body..body + 4, "plain");
        let after_body = document.visual_blocks();
        assert_eq!(
            after_body
                .iter()
                .find(|block| document.text()[block.source_range.clone()].contains("plain"))
                .unwrap()
                .id,
            body_id
        );
        assert_eq!(
            after_body
                .iter()
                .find(|block| document.text()[block.source_range.clone()].contains("item"))
                .unwrap()
                .id,
            item_id
        );

        let item = document.text().find("item").unwrap();
        document.replace_range(item..item + 4, "entry");
        let after_item = document.visual_blocks();
        assert_eq!(
            after_item
                .iter()
                .find(|block| document.text()[block.source_range.clone()].contains("entry"))
                .unwrap()
                .id,
            item_id
        );
        assert_eq!(
            after_item
                .iter()
                .find(|block| document.text()[block.source_range.clone()].contains("other"))
                .unwrap()
                .id,
            other_id
        );

        let second = MarkdownDocument::from_text("first\n\nsecond\n\nthird\n");
        let mut typed = second;
        let before = typed.visual_blocks();
        let second_id = before[2].id;
        let third_id = before[4].id;
        let at = typed.text().find("second").unwrap();
        typed.replace_range(at..at, "x");
        let after = typed.visual_blocks();
        assert_eq!(after[2].id, second_id);
        assert_eq!(after[4].id, third_id);
    }

    #[test]
    fn in_place_edit_rebuilds_visual_blocks_once_per_version() {
        let mut document = MarkdownDocument::from_text("first\n\nsecond\n\nthird\n");
        let first = document.visual_blocks_shared();
        let before = document.source_mapped_derivation_counters();
        let at = document.text().find("second").unwrap() + "second".len();
        document.replace_range(at..at, "!");
        let second = document.visual_blocks_shared();
        assert!(!Arc::ptr_eq(&first, &second));
        let second_again = document.visual_blocks_shared();
        assert!(Arc::ptr_eq(&second, &second_again));
        let after = document.source_mapped_derivation_counters();
        assert_eq!(after.full_fallbacks, before.full_fallbacks);
        assert_eq!(second[2].id, first[2].id);
    }

    #[test]
    fn split_merge_and_kind_change_assign_new_visual_block_ids() {
        let mut split_doc = MarkdownDocument::from_text("Hello world\n");
        let original = split_doc.visual_blocks();
        let para_id = original[0].id;
        let mid = split_doc.text().find(" ").unwrap();
        split_doc.replace_range(mid..mid + 1, "\n\n");
        let split = split_doc.visual_blocks();
        assert!(split.len() > original.len());
        assert!(!split.iter().any(|block| block.id == para_id));

        let mut merge_doc = MarkdownDocument::from_text("one\n\ntwo\n");
        let merge_original = merge_doc.visual_blocks();
        let first_id = merge_original[0].id;
        let second_id = merge_original[2].id;
        let gap = merge_doc.text().find("\n\n").unwrap();
        merge_doc.replace_range(gap..gap + 2, " ");
        let merged = merge_doc.visual_blocks();
        assert_eq!(merged.len(), 2);
        assert!(matches!(merged[1].kind, crate::VisualBlockKind::Whitespace));
        assert_ne!(merged[0].id, first_id);
        assert_ne!(merged[0].id, second_id);

        let mut heading = MarkdownDocument::from_text("Hello\n\nunchanged\n");
        let heading_original = heading.visual_blocks();
        let hello_id = heading_original[0].id;
        let unchanged_id = heading_original[2].id;
        heading.replace_range(0..0, "# ");
        let after_kind = heading.visual_blocks();
        assert_ne!(after_kind[0].id, hello_id);
        assert_eq!(after_kind[2].id, unchanged_id);
        assert!(matches!(
            after_kind[0].kind,
            crate::VisualBlockKind::Heading { level: 1 }
        ));

        let mut list = MarkdownDocument::from_text("Hello\n");
        let list_id = list.visual_blocks()[0].id;
        list.replace_range(0..0, "- ");
        assert_ne!(list.visual_blocks()[0].id, list_id);

        let mut dup = MarkdownDocument::from_text("same\n\nsame\n");
        let dup_original = dup.visual_blocks();
        let first = dup_original[0].id;
        let second = dup_original[2].id;
        dup.replace_range(0..4, "edit");
        let dup_updated = dup.visual_blocks();
        assert_eq!(dup_updated[0].id, first);
        assert_eq!(dup_updated[2].id, second);
    }

    #[test]
    fn quoted_incremental_variants_equal_fresh_full_models() {
        let cases = [
            ("> 段落\n>\n> 1. one\n> 2. two\n", "one", 3usize, "一项"),
            ("> CRLF\r\n>\r\n> - item\r\n", "item", 4, "项目"),
            ("> intro\n>\n> - item\n", ">\n", 2, "> \n"),
            ("> 1. item\n", "1. ", 3, ""),
            ("> before after\n", " ", 1, "\n>\n> "),
        ];
        for (source, needle, replaced_len, replacement) in cases {
            let mut incremental = MarkdownDocument::from_text(source);
            incremental.visual_blocks_shared();
            let start = incremental.text().find(needle).unwrap();
            incremental.replace_range(start..start + replaced_len, replacement);
            let incremental_blocks = incremental.visual_blocks();
            let full = MarkdownDocument::from_text(incremental.text()).visual_blocks();
            assert_eq!(
                incremental_blocks.len(),
                full.len(),
                "{}",
                incremental.text()
            );
            for (incremental, full) in incremental_blocks.iter().zip(&full) {
                let mut normalized = incremental.clone();
                normalized.id = full.id;
                assert_eq!(&normalized, full, "{}", incremental.source_range.start);
            }
        }
    }

    #[test]
    fn unchanged_direct_editor_identity_and_delimiter_ranges_shift_after_early_edit() {
        let source = "intro\n\n```rust extra\nlet 名称 = 1;\n```\n";
        let mut document = MarkdownDocument::from_text(source);
        let original = document
            .visual_blocks()
            .into_iter()
            .find(|block| matches!(block.editor, Some(VisualBlockEditor::Code { .. })))
            .expect("direct code block");
        let original_id = original.id;

        document.insert(0, "前缀 ");
        let shifted = document
            .visual_blocks()
            .into_iter()
            .find(|block| matches!(block.editor, Some(VisualBlockEditor::Code { .. })))
            .expect("shifted direct code block");
        assert_eq!(shifted.id, original_id);
        let VisualBlockEditor::Code {
            opening_fence,
            payload,
            info_range,
            info,
            closing_fence,
        } = shifted.editor.clone().unwrap()
        else {
            unreachable!()
        };
        assert_eq!(&document.text()[opening_fence], "```");
        assert_eq!(&document.text()[info_range.unwrap()], "rust extra");
        assert_eq!(&document.text()[info.source_range], "rust");
        assert_eq!(&document.text()[payload.source_range], "let 名称 = 1;");
        assert_eq!(&document.text()[closing_fence], "```");
    }

    #[test]
    fn stable_ids_handle_splits_nested_lists_islands_and_document_isolation() {
        let source = "- parent\n  - child\n\n<div>kept</div>\n\ntail\n";
        let mut document = MarkdownDocument::from_text(source);
        let original = document.visual_blocks();
        let child = original
            .iter()
            .find(|block| {
                document.text()[block.source_range.clone()].contains("child")
                    && matches!(block.kind, crate::VisualBlockKind::ListItem { .. })
            })
            .unwrap();
        let child_id = child.id;
        let island_id = original
            .iter()
            .find(|block| matches!(block.kind, crate::VisualBlockKind::Html { .. }))
            .unwrap()
            .id;
        let tail_id = original
            .iter()
            .find(|block| document.text()[block.source_range.clone()].contains("tail"))
            .expect("tail paragraph")
            .id;

        document.insert(0, "intro\n\n");
        let shifted = document.visual_blocks();
        assert!(shifted.iter().any(|block| block.id == child_id));
        assert!(shifted.iter().any(|block| block.id == island_id));
        assert!(shifted.iter().any(|block| block.id == tail_id));

        let tail = document.text().find("tail").unwrap();
        document.insert(tail + 2, "\n\n");
        let split = document.visual_blocks();
        assert!(!split.iter().any(|block| block.id == tail_id));

        let other = MarkdownDocument::from_text(source).visual_blocks();
        assert!(
            other
                .iter()
                .all(|right| original.iter().all(|left| left.id != right.id))
        );
    }

    #[test]
    fn edit_chain_rejects_overflow_nonconsecutive_versions_and_excess_length() {
        let source = "abc";
        assert!(SourceEdit::new(source, 0..4, 0, 1, 2).is_none());
        assert!(SourceEdit::new(source, 1..2, 0, 1, 3).is_none());
        assert!(shift_range(&(usize::MAX..usize::MAX), 1).is_none());

        let mut pending = PendingSourceEdits::Incremental(Vec::new());
        pending.record(SourceEdit::new(source, 0..0, 1, 1, 2).unwrap());
        pending.record(SourceEdit::new(source, 0..0, 1, 4, 5).unwrap());
        assert!(matches!(pending, PendingSourceEdits::Full));
    }

    #[test]
    fn whole_replacement_and_cache_free_clone_rebuild_ids() {
        let mut document = MarkdownDocument::from_text("one\n\ntwo\n");
        let original = document.visual_blocks();
        let clone = document.clone();
        let cloned = clone.visual_blocks();
        assert_ne!(original[0].id, cloned[0].id);

        document.set_text("one\n\ntwo\n");
        assert_eq!(document.visual_blocks()[0].id, original[0].id);
        document.set_text("replacement\n");
        assert_ne!(document.visual_blocks()[0].id, original[0].id);
    }

    #[test]
    fn shifted_table_math_keeps_absolute_source_ranges_without_full_fallback() {
        let source = "intro\n\n| $a$ | $b$ |\n| --- | --- |\n| $中$ | tail |\n\nafter\n";
        let mut document = MarkdownDocument::from_text(source);
        document.visual_blocks_shared();
        document.preview_blocks_shared();
        let before = document.source_mapped_derivation_counters();
        document.insert(0, "前缀 ");
        let actual = document.visual_blocks_shared();
        let after = document.source_mapped_derivation_counters();
        assert_eq!(after.full_fallbacks, before.full_fallbacks);
        let full = MarkdownDocument::from_text(document.text());
        assert_eq!(document.preview_blocks(), full.preview_blocks());
        let expected = full.visual_blocks_shared();
        assert_eq!(actual.len(), expected.len());
        for (actual, expected) in actual.iter().zip(expected.iter()) {
            let mut normalized = actual.clone();
            normalized.id = expected.id;
            assert_eq!(&normalized, expected);
        }
    }

    #[test]
    fn large_local_edit_reuses_bounded_regions() {
        let source = (0..500)
            .map(|index| format!("paragraph {index}\n\n"))
            .collect::<String>();
        let mut document = MarkdownDocument::from_text(source);
        let original = document.visual_blocks_shared();
        let unchanged_suffix_id = original.last().unwrap().id;
        let before = document.source_mapped_derivation_counters();
        let edit = document.text().find("paragraph 250").unwrap() + "paragraph ".len();
        document.replace_range(edit..edit + 3, "middle");
        let (incremental, profile) = document.visual_blocks_shared_with_profile();
        let after = document.source_mapped_derivation_counters();
        assert!(after.reused_regions - before.reused_regions >= 499);
        assert!(after.parsed_regions - before.parsed_regions <= 1);
        assert_eq!(incremental.last().unwrap().id, unchanged_suffix_id);
        assert!(profile.identity_candidates <= original.len() * 2);

        let full = MarkdownDocument::from_text(document.text()).visual_blocks();
        assert_eq!(incremental.len(), full.len());
        for (incremental, full) in incremental.iter().zip(&full) {
            let mut normalized = incremental.clone();
            normalized.id = full.id;
            assert_eq!(&normalized, full);
        }
        let (cached, cache_profile) = document.visual_blocks_shared_with_profile();
        assert!(cache_profile.cache_hit);
        assert!(std::sync::Arc::ptr_eq(&incremental, &cached));
    }

    #[test]
    fn duplicate_empty_ranges_do_not_steal_occurrence_ids() {
        let make_block = |id| {
            VisualBlock::new(
                id,
                crate::model::VisualBlockContent {
                    kind: crate::VisualBlockKind::Whitespace,
                    source_range: 1..1,
                    editable_runs: Vec::new(),
                    reveal_groups: Vec::new(),
                    marker_ranges: Vec::new(),
                    block_prefix: None,
                    height_signature: Some(1),
                    quote_context: None,
                    list_depth: 0,
                    list_subtree_end: None,
                    source_island: None,
                    editor: None,
                },
            )
        };
        let old_blocks = vec![
            make_block(VisualBlockId::fresh()),
            make_block(VisualBlockId::fresh()),
            make_block(VisualBlockId::fresh()),
        ];
        let old_ids: Vec<VisualBlockId> = old_blocks.iter().map(|block| block.id).collect();
        let mut new_blocks = vec![
            make_block(VisualBlockId::fresh()),
            make_block(VisualBlockId::fresh()),
            make_block(VisualBlockId::fresh()),
        ];
        let fresh_ids: Vec<VisualBlockId> = new_blocks.iter().map(|block| block.id).collect();
        let edits = vec![SourceEdit::new("x", 1..1, 1, 1, 2).unwrap()];
        let candidates =
            reconcile_visual_block_ids("x", "xy", &old_blocks, &mut new_blocks, &edits);
        let new_ids: Vec<VisualBlockId> = new_blocks.iter().map(|block| block.id).collect();
        assert_eq!(new_ids[0], old_ids[0]);
        assert_eq!(new_ids[1..], fresh_ids[1..]);
        assert!(!old_ids[1..].contains(&new_ids[1]));
        assert!(!old_ids[1..].contains(&new_ids[2]));
        assert_eq!(candidates, 3);
    }

    #[test]
    fn randomized_incremental_visual_model_matches_fresh_full_documents() {
        let mut document = MarkdownDocument::from_text(
            "# Head\n\nplain **bold** and $x$.\n\n- one\n- two\n\n> quote\n\n| a | b |\n| - | - |\n| c | d |\n\n```rs\nfn main() {}\n```\n",
        );
        document.visual_blocks_shared();
        let inserts = ["x", "中", "\n\nnew block\n", " **b** ", ""];
        let mut state = 0x9e37_79b9_u64;
        for _ in 0..80 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let boundaries = document
                .text()
                .char_indices()
                .map(|(offset, _)| offset)
                .chain(std::iter::once(document.text().len()))
                .collect::<Vec<_>>();
            let start_index = state as usize % boundaries.len();
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let max_end = (start_index + 4).min(boundaries.len() - 1);
            let end_index = start_index + state as usize % (max_end - start_index + 1);
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let replacement = inserts[state as usize % inserts.len()];
            document.replace_range(boundaries[start_index]..boundaries[end_index], replacement);

            let incremental = document.visual_blocks();
            let full_document = MarkdownDocument::from_text(document.text());
            let full = full_document.visual_blocks();
            assert_eq!(document.outline(), full_document.outline());
            assert_eq!(incremental.len(), full.len());
            for (incremental, full) in incremental.iter().zip(&full) {
                let mut normalized = incremental.clone();
                normalized.id = full.id;
                assert_eq!(&normalized, full);
                let incremental_projection = crate::build_visual_projection(
                    document.text(),
                    incremental,
                    0..0,
                    incremental.source_range.start,
                );
                let full_projection = crate::build_visual_projection(
                    document.text(),
                    full,
                    0..0,
                    full.source_range.start,
                );
                assert_eq!(incremental_projection, full_projection);
            }
        }
    }

    #[test]
    fn every_visual_variant_stays_full_parse_equivalent_around_utf8_edits() {
        let cases = [
            "# 标题\n",
            "plain **bold** $x$\n",
            "- [x] task\n",
            "> quote\n",
            "```rs\nfn main() {}\n```\n",
            "$$\nx + y\n$$\n",
            "<div>html</div>\n",
            "![alt](image.png)\n",
            "---\n",
            "| a | b |\n| :- | -: |\n| 中 | d |\n",
            "   \n",
        ];
        for source in cases {
            let targets = [
                (0..0, "前"),
                {
                    let middle = source
                        .char_indices()
                        .nth(source.chars().count() / 2)
                        .map_or(source.len(), |(offset, _)| offset);
                    (middle..middle, "中")
                },
                (source.len()..source.len(), "后"),
            ];
            for (range, replacement) in targets {
                let mut incremental = MarkdownDocument::from_text(source);
                incremental.visual_blocks_shared();
                incremental.replace_range(range, replacement);
                let incremental_blocks = incremental.visual_blocks();
                let full = MarkdownDocument::from_text(incremental.text());
                let full_blocks = full.visual_blocks();
                assert_eq!(incremental.outline(), full.outline());
                assert_eq!(incremental_blocks.len(), full_blocks.len());
                for (incremental, full) in incremental_blocks.iter().zip(&full_blocks) {
                    let mut normalized = incremental.clone();
                    normalized.id = full.id;
                    assert_eq!(&normalized, full, "source={source:?}");
                }
            }
        }
    }

    /// The four release-corrupting fixtures: list items whose continuation
    /// content is blank-line-separated and indented by the marker width.
    const INDENTED_CONTINUATION_FIXTURES: [&str; 4] = [
        "1. item one\n\n   continuation line\n\n2. item two\n",
        "- item one\n\n  continuation a\n\n- item two\n",
        "intro\n\n1. item\n\n   > quoted note\n\n   more text\n\n2. two\n",
        "1. item\n\n   ```rust\n   let x = 1;\n   ```\n\n2. two\n",
    ];

    #[test]
    fn region_boundaries_never_split_indented_continuations() {
        let continuations = [
            "   continuation line",
            "  continuation a",
            "   > quoted note",
            "   ```rust",
        ];
        for (source, continuation) in INDENTED_CONTINUATION_FIXTURES.iter().zip(continuations) {
            let parts = split_regions(source);
            let offset = source.find(continuation).unwrap();
            assert!(
                !parts.iter().any(|(start, _)| *start == offset),
                "boundary must not open before {continuation:?} in {source:?}"
            );
        }
        // Unindented fences after a blank line still open a region.
        let parts = split_regions("para\n\n```rs\ncode\n```\n\ntail\n");
        assert!(parts.iter().any(|(start, _)| *start == 6));
    }

    #[test]
    fn indented_continuations_stay_incremental_without_oracle_repair() {
        // The debug oracle silently repairs incremental mismatches via full
        // fallback; asserting the fallback counter is what makes a region
        // regression fail in debug builds too.
        for source in INDENTED_CONTINUATION_FIXTURES {
            for offset in 0..=source.len() {
                if !source.is_char_boundary(offset) {
                    continue;
                }
                for insert in ["x", "\n"] {
                    let mut document = MarkdownDocument::from_text(source);
                    document.visual_blocks_shared();
                    let before = document.source_mapped_derivation_counters();
                    document.replace_range(offset..offset, insert);
                    document.visual_blocks_shared();
                    let after = document.source_mapped_derivation_counters();
                    // `full_fallbacks` also counts legitimate conservative
                    // fallbacks (e.g. the edit left an unclosed fence); only a
                    // fallback on an incremental-eligible document is an
                    // oracle repair of a region mismatch.
                    if requires_full_parse(document.text()) {
                        continue;
                    }
                    assert_eq!(
                        after.full_fallbacks, before.full_fallbacks,
                        "oracle repaired a region mismatch inserting {insert:?} at {offset} into {source:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn indented_continuation_fixtures_equal_fresh_full_documents() {
        for source in INDENTED_CONTINUATION_FIXTURES.into_iter().chain([
            "> - ```\n>   x",
            "> - ```\r\n>   字\r\n>   ```",
            "[ref]: https://example.org\n\n[^b]: [go][ref]\n\n    ```\n    x",
            "[^b]: note\r\n\r\n    ~~~\r\n    字\r\n    ~~~\r\n\r\n    tail",
        ]) {
            for offset in 0..=source.len() {
                if !source.is_char_boundary(offset) {
                    continue;
                }
                let mut document = MarkdownDocument::from_text(source);
                document.visual_blocks_shared();
                document.replace_range(offset..offset, "x");
                let incremental_blocks = document.visual_blocks();
                let full = MarkdownDocument::from_text(document.text());
                let full_blocks = full.visual_blocks();
                assert_eq!(document.preview_blocks(), full.preview_blocks());
                assert_eq!(incremental_blocks.len(), full_blocks.len());
                for (incremental, full) in incremental_blocks.iter().zip(&full_blocks) {
                    let mut normalized = incremental.clone();
                    normalized.id = full.id;
                    assert_eq!(&normalized, full, "offset={offset} source={source:?}");
                }
            }
        }
    }
}
