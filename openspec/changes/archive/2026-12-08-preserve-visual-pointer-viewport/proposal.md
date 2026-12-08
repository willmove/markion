## Why

Issue #154 shows that clicking or dragging through visible text can scroll a Visual Edit code block or wrapped paragraph taller than the viewport. Whole-block reveal can run before the chosen caret row has been measured.

## What Changes

- Use the painted caret row when revealing a caret inside a visible item too tall to fit inside the viewport inset.
- Cover single clicks and drag selection in long code blocks and wrapped paragraphs with typewriter mode enabled and disabled.

Non-goals are changes to Markdown projection, virtual list behavior outside caret reveal, and keyboard navigation policy.

## Capabilities

### New Capabilities

### Modified Capabilities

- `markdown-editing` specifies viewport stability for pointer interactions in oversized rendered items.

## Impact

Visual Edit reuses the per-tab caret follow path and version-cached Markdown blocks. The fix affects scroll and caret presentation.
