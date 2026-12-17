## 1. HTML preview derivation

- [x] 1.1 Derive `PreviewBlock::Html` image descriptors once per coalesced block in a finalize pass over derived blocks (including blockquote children) instead of once per coalesced parser event.
- [x] 1.2 Replace the per-step lowercased-fragment copies in `find_html_table_start` and `find_html_closing_tag` with one shared allocation-free ASCII-case-insensitive scan.
- [x] 1.3 Keep `html_preview_parts` output identical for existing fixtures (tables inside wrappers, unterminated tags, script/style skipping).
- [x] 1.4 Track a row's running column total while placing cells so placement stays O(1) per cell.

## 2. Outline anchors

- [x] 2.1 Rewrite `uniquify_heading_anchors` to continue each base's suffix from a per-base counter in one pass.
- [x] 2.2 Prove the anchors stay byte-identical to the previous probe-based result for duplicate-heavy and mixed authored-id inputs.

## 3. Visual Edit partitioning

- [x] 3.1 Index image leaves and partition parents once in `partition_prose_around_nested_images` and resolve each parent's nested images without a full leaf scan.
- [x] 3.2 Keep partitioned row order, consumed-image handling, and quote-context copying unchanged.

## 4. Deterministic gates

- [x] 4.1 Add test-only work counters for descriptor passes, scan bytes, anchor candidates, and partition leaf visits.
- [x] 4.2 Add gates that fail when any of the four paths returns to super-linear work on the pathological inputs.

## 5. Verification

- [x] 5.1 Run the root-package suite (`cargo test`) and the workspace suite (`cargo test --workspace`).
- [x] 5.2 Record before/after diagnostic timings for the pathological inputs as informational evidence, not as a gate.
- [x] 5.3 Confirm derived state is still computed once per document version behind `Arc` and that incremental derivation still matches a fresh full derivation.
