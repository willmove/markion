## Why

Two bounded-input problems can stall or crash a launch. Startup routing takes the external-open registry lock with a blocking call and no timeout, so any process holding that lock freezes the next launch before a window exists; `forward()` also tries every endpoint descriptor in the registry directory (13 stale leftovers were observed on a real profile) while holding the lock, each attempt bounded only by one-second timeouts. Separately, `colspan`/`rowspan` accept any `usize`, so grid placement allocates per declared span: `colspan="10000000"` reserved about 80 MB, and `colspan="18446744073709551615"` aborted the whole process on a failed 128 GiB allocation (observed: the test process died with `STATUS_STACK_BUFFER_OVERRUN`, which `catch_unwind` cannot intercept). A span above `i16::MAX` also wrapped `html_table_grid_line_end` into a negative end line. The `html-table-rendering` capability already requires out-of-range spans to be clamped.

## What Changes

- Acquire the routing registry lock with a bounded wait and fall back to a normal local launch with the requested paths when it cannot be acquired in time.
- Bound `forward()` to a small number of newest endpoint descriptors with a short loopback connect timeout.
- Clamp parsed `rowspan`/`colspan` to a documented maximum, keep placement arithmetic free of overflow, and keep rendered grid lines positive and bounded for any declared span.
- Add unit coverage for the lock-timeout fallback, bounded handoff attempts, and out-of-range spans.
- Non-goals: changing single-instance semantics, deleting registry descriptors that are not provably stale, changing span defaults for valid values, or moving first-frame derivation off the UI thread.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `workspace`: startup document routing SHALL be time-bounded and SHALL fall back to a local launch.
- `html-table-rendering`: out-of-range `rowspan`/`colspan` SHALL be clamped before any per-span state is allocated.

## Impact

- Affected code: `src/app/external_open.rs` (`route_with_runtime`, `forward`, and their tests), `src/parse.rs` (`parse_span_attr`, `place_cell`, `html_table_grid_line_end`) and their tests.
- No public API, storage-format, dependency, or preference changes; a healthy running window still receives forwarded documents.
- Invariants preserved: derived Markdown state is still computed once per document version behind `Arc`; routing still serializes discovery and registration whenever the lock is available.
