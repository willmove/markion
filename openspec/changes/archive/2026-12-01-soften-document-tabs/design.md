## Context

Both layouts share the document tab renderer. The Standard strip is a band at the top of the document column. The Compact strip occupies part of the toolbar, whose lower divider also runs beneath neighboring controls. Compact mode can composite its chrome over a native backdrop.

## Goals / Non-Goals

Keep the tab shape and divider aligned in both layouts and during scrolling. Continue using the existing tab bounds, theme palette, and input handlers.

## Decisions

- Draw the selected silhouette with a GPUI canvas inside the tab. A filled path and an open outline create convex upper corners and concave lower transitions within the existing tab width bounds. The canvas sits behind regular tab content and scrolls with it.
- Draw the divider at the bottom of each host row with a gap derived from the scroll handle's current child bounds, offset, and viewport. This lets translucent themes render a continuous tab fill without a line underneath it. Drawing the divider outside the scroll area keeps the line stationary under the pinned controls. When the strip is visible, its divider also supplies the top edge for the editor, preview, and image surfaces.
- Use theme surface colors for selection, a shared chrome overlay for inactive hover, and a rounded hit target for the close control. Tab selection flows into painting through the existing active index. No document-version work is needed by the tab geometry.

## Risks / Trade-offs

- A selected tab can move partly or fully outside the scroll viewport. Clip the shape with the existing scroll container and intersect the divider gap with the same viewport.
