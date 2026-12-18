## Context

WorkspaceTab can hold an image or a document. Dereferencing an image as document state panics. A parse completion walks the tab list, and a delayed render can outlive the tab occupying its captured index.

## Goals / Non-Goals

Allow mixed tabs in any order while preserving the preview cache and the checked editing boundary. No new parsing work on keystrokes.

## Decisions

Filter by document state before matching the globally unique parse ID. Keep the existing version check when installing derived data. Check document identity and debounce generation at the timer's target before requesting a render. Use the editor input handler to exercise dirty Exit behavior in both menu layouts.

## Risks / Trade-offs

A stale callback must not touch a replacement tab. Cover replacement and shifted indices using the GPUI executor, then verify typing, saving and undo with a packaged build.
