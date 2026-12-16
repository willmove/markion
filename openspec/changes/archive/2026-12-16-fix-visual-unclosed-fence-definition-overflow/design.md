## Context

Visual Edit derives source-mapped blocks from the document preview. The inline parser appends a blank line and document definitions to resolve prose references. An unterminated fence can consume the suffix as one contiguous text event starting in the real block. Checking only its start accepts the event and then slices past the document.

## Goals / Non-Goals

Preserve the exact authored payload through EOF, valid UTF-8 offsets and normal reference resolution in prose. Leave parser syntax, history and per-version caching unchanged.

## Decisions

Bound event ranges at the authored block length before converting them to document offsets. If a contiguous text event crosses the boundary, rebuild its literal text from the matching authored slice. This handles ordinary fences, fenced math and fences nested inside footnotes through the same path. A range-only clamp could display synthetic text. Re-parsing an entire footnote without its definitions would lose valid links before the fence.

The data flow remains document version → preview blocks → visual runs and payload fields → shared cached blocks. No new persistent state or per-keystroke parse is required.

## Risks / Trade-offs

A document can combine code with real footnotes and links. Cover both in a single document and verify the editable ranges, visible text and navigation targets. Exercise direct open and file-tree open in isolated Linux profiles.
