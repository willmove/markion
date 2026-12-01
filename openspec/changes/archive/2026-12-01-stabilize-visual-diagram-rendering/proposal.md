## Why

An unchanged document can alternate between a rendered diagram and its loading state when its diagrams collectively exceed the cache budget. The reported document has three Mermaid rasters totaling 51.39 MiB at the current supersampling factor, against a 32 MiB cache.

## What Changes

- Request diagram renders as their blocks enter the rendered viewport in Visual Edit, Split Preview, and Read mode.
- Keep displayed rasters resident while they are visible and prefer evicting offscreen results. Show a stable fallback if simultaneously visible diagrams exhaust the budget, and retry when enough space becomes available.

Non-goals include changing Mermaid syntax, export output, and diagram presentation size.

## Capabilities

### Modified Capabilities

- `diagram-rendering` defines viewport-driven scheduling and stable presentation under cache pressure.

## Impact

The GPUI presentation and shared diagram cache change. Markdown-derived state remains cached per document version, and diagram rendering stays asynchronous and independent of document edits.
