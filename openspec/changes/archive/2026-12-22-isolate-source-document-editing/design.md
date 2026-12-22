# Design

## Context

A stored view preference survives tab switches. Source-only Data and Code tabs always display the source surface, even when the previous tab used Visual Edit.

## Goals / Non-Goals

Keep source input literal and avoid Markdown queries during routine editing. Preserve the existing Markdown surfaces and preference dialogs. Explicit delivery and image management commands are out of scope.

## Decisions

Use the existing effective mode throughout event, layout and selection handling. Check the document kind separately for features such as emoji completion available in Markdown source mode. Mutating the stored preference would lose the previous Markdown surface. Source edits continue through the text and undo paths. No new derived cache or cache invalidation is needed.

## Risks / Trade-offs

Shared actions may also serve settings dialogs → distinguish document overlays from preference fields and exercise tab switches and Markdown controls.
