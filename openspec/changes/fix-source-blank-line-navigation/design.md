## Context

Visual Edit keeps block layout in the tab when the user changes modes. An absent navigation snapshot can mean that the current surface is a source editor or that the caret is on an unmeasured visual blank line. Only the latter needs visual whitespace navigation.

## Goals / Non-Goals

Keep key routing independent of previously rendered blocks. Preserve the existing source column calculation and Visual Edit behavior.

## Decisions

Check the active editing surface before either visual path handles a vertical key. Other surfaces fall through to the existing logical line and selection handlers. Clearing the block cache on each mode switch would discard reusable layout and still leave the routing ambiguous. No document version or cache changes are required.

## Risks / Trade-offs

The shared handler also receives Shift and page movement. Exercise source selection, source paging and existing visual table navigation alongside the failing example.
