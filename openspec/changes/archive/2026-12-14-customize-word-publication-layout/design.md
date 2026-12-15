## Context

The desktop consumes cached rich blocks and the offline browser consumes a sanitized detached DOM. Previously the latter selected an HTML import writer based on the presence of native math. CSS-driven compatibility rules did not consistently survive that choice.

## Goals / Non-Goals

Make both outputs editable and readable on paper, preserving the selected workspace theme. Preserve save prompts and the independent Pandoc backend. Avoid template code execution and editing-state changes.

## Decisions

- Store desktop settings in the existing export preferences. Keep browser overrides local to the workspace. Resolve settings once per export and use the same native layout rules regardless of math.
- Render only bounded raster cover artwork from a deliberately selected image or the first page of a DOCX. Build fresh editable cover text and relationships. Importing the entire template would include unrelated content and external relationships.
- Use section properties to isolate front matter and landscape drawings. Create bookmarked headings, cached links and updateable TOC, PAGE and caption fields. Do not guess page numbers before pagination.
- Preserve structural lists and inline math. Flush standalone display spans into dedicated paragraphs, use relative column weights, repeat headers and protect rows. All transformations run on export without invalidating versioned caches.

## Risks / Trade-offs

- Page counts depend on Word and installed fonts. Test with actual reports and inspect the resulting pages and fields.
- Templates with complex layers or no cover picture cannot serve as arbitrary page masters. Support explicit image artwork and report unsupported input clearly.
- Native OOXML cannot represent every CSS effect. Keep theme colors, text hierarchy, alignment and spacing and exercise all bundled themes.
