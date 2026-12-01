## Context

Every rendered frame currently schedules missing diagram rasters for the entire active document. A background completion can evict another raster and trigger a frame that schedules the evicted result again.

## Decisions

- Use the painted bounds and GPUI content mask to collect diagram keys from visible blocks. The virtual list also builds rows for measurement, so building a row alone does not create demand. After the frame, schedule missing keys from the collected set.
- Protect visible completed entries from eviction. Under entry or byte pressure, evict the oldest offscreen completed entries and release their GPUI image resources. Keep the existing entry and raster byte limits.
- If a raster fits the total budget but cannot coexist with the other visible rasters, show the source with a render error. Retry when the visible set leaves enough space for that raster. A raster that exceeds the total budget retains the existing render error.
- Continue to use the parsed body, backend, and theme as the shared key. Background completions update only the cache and notify GPUI. The canonical source, undo history, document version, and derived block lists stay independent of rendering.
