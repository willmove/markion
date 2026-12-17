## Why

The built-in LaTeX exporter walks list structure with one recursive call per nesting level, so a document whose list nesting is deep enough exhausts the call stack and aborts the whole process. Measured on the current tree, `- ` repeated 10,000 times (20 KB) dies with `STATUS_STACK_OVERFLOW` inside `render_latex_document` while parsing and preview derivation handle the same document fine, so the crash is reachable from the ordinary LaTeX export action and takes unsaved work with it.

## What Changes

- Render LaTeX list environments from an explicit stack of open environments instead of one recursive call per nesting level, so list nesting depth no longer consumes call stack.
- Keep the emitted LaTeX byte-identical to the previous recursive result for every list shape: sibling runs, mixed-kind children, task markers, and ordered start values.
- Add unit coverage that pins the new output to the previous recursive result and that exports a list nested thousands of levels deep.
- Non-goals: changing the exported LaTeX structure, capping list nesting depth, moving export off the calling thread, or changing how preview blocks are derived.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `export`: LaTeX list rendering SHALL stay bounded in call-stack use regardless of list nesting depth, with unchanged output.

## Impact

- Affected code: `src/render.rs` (`render_latex_list` and its environment walk) plus new unit tests.
- No public API, storage-format, dependency, or exported-output changes.
- Invariants preserved: derived Markdown state is still computed once per document version behind `Arc`, and export still renders the cached preview blocks.
