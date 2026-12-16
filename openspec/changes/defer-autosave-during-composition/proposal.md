## Why

On macOS 27.2.1 with 72ca8ee, type zhongwen in system Simplified Pinyin into a clean empty file. Pause 1.6 seconds with the candidate list visible and a one-second silent save. The destination contains nine ASCII bytes including a space, before any text is accepted. The new writing build reproduces this in immersion as well.

## What Changes

- Wait until the marked text settles before capturing automatic writes. Cover both commit and cancellation.

Non-goals include modifying the configured delay or enabling new writes, changing manual save, or changing undo, recovery format, Git or conflict resolution.

## Capabilities

### Modified Capabilities

- `reliable-file-persistence` — exclude live preedit from due automatic writes.

## Impact

Only autosave readiness in the GPUI shell changes. Avoid any Markdown derivation, text copy, tree invalidation or disk activity while waiting.
