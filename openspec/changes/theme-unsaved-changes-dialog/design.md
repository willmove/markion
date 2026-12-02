## Context

Dirty tab close and dirty exit both use GPUI's platform prompt and await the same three response indexes. The platform controls the prompt appearance.

## Goals / Non-Goals

Use Markion's palette for the unsaved-changes prompt and preserve the existing decisions.

## Decisions

Present a focused GPUI prompt view under the existing window prompt lifecycle. Send its response through a one-shot receiver so current close and save paths remain responsible for document changes. Use theme colors for the panel, text, selected control and borders. Support explicit keyboard navigation, Enter, and Escape.

## Risks / Trade-offs

Focus and response order matter when cancelling or saving. Exercise keyboard cancellation and pointer discard through the actual modal.
