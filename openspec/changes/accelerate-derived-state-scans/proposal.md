## Why

Derived Markdown state is computed on the UI thread, and four derivation paths scale quadratically with their own input. Coalesced raw-HTML events re-derive the whole block's image descriptors once per event, HTML part scanning copies the remaining fragment once per scan step, heading-anchor uniquification probes suffixes one candidate at a time, and Visual Edit prose partitioning rescans every leaf once per parent leaf. Measured on the current tree, a 102 KB SVG export derives in 14.0 s, one HTML block holding 1600 small tables in 23.1 s, 8000 duplicate headings in 8.0 s, and 16000 paragraphs in 2.0 s — all while the editing surface is unresponsive.

## What Changes

- Derive `PreviewBlock::Html` image descriptors once per coalesced block instead of once per coalesced parser event.
- Resolve `<table` starts and closing tags with one shared allocation-free ASCII-case-insensitive scan instead of lowercasing the remaining fragment per step.
- Track a table row's running column total while placing cells instead of re-summing the row for every cell in it.
- Uniquify heading anchors in a single pass with a per-base suffix counter, producing byte-identical anchors.
- Partition Visual Edit prose around nested images from precomputed image and parent indexes instead of a full leaf scan per parent.
- Add test-only deterministic work counters and gates that fail when any of these paths returns to super-linear work.
- Non-goals: moving first-frame derivation off the UI thread, changing HTML/table/anchor/visual-row output, or changing which layer owns cached-per-version derivation.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing`: HTML preview derivation and Visual Edit prose partitioning SHALL stay linear in block and leaf size.
- `tables-outline`: heading-anchor uniquification SHALL stay linear in heading count with unchanged anchor strings.
- `html-table-rendering`: resolving tables inside one raw HTML block SHALL stay linear in block length.

## Impact

- Affected code: `src/lib.rs` (`push_html_block` and a derivation finalize pass), `src/parse.rs` (`find_html_table_start`, `find_html_closing_tag`, `uniquify_heading_anchors`), `src/visual.rs` (`partition_prose_around_nested_images`), plus a test-only work-counter module.
- No public API, storage-format, dependency, or rendered-output changes.
- Invariants preserved: derived Markdown state is still computed once per document version and shared via `Arc`; no per-keystroke recomputation is introduced, and incremental derivation still matches a fresh full derivation.
