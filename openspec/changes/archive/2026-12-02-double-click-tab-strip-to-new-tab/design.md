## Context

Compact and Standard layouts share a horizontally scrollable document strip with a pinned New Tab button. The strip reserves extra width when the tabs fit. When they overflow, the same width is needed for scrolling.

## Goals / Non-Goals

Give the unused width its own hit target. Keep tab sizing and the scroll range driven by the tabs.

## Decisions

Append a flexible child with a zero minimum width after the tabs. Its bounds follow the width left by the tabs and collapse to zero under overflow. A child hit target lets GPUI check where the click begins and ends without testing tab geometry in a handler on the whole strip.

On a left-button click with a count of two, call the same New Tab action as the pinned button. The action initializes a fresh document through the existing tab lifecycle and retains its per-version caches.

## Risks / Trade-offs

The hit target participates in the scroll container's layout. Check that it collapses under overflow and leaves existing tab edges and pinned controls in place.
