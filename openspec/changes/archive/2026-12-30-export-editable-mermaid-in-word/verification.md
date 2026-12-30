# Verification

## Word interoperability

A built-in DOCX export contained a Chinese branching flowchart with a return path, a numbered sequence with a note, a class hierarchy with members and cardinalities, a state machine, an ER relationship with keys and a pie chart.

- Microsoft Word 16 for Windows opened five canvases and one picture. Each canvas allowed changes to a node's position and text and to a connector's color and width. A saved and reopened copy retained all five position changes, text edits and line widths. All ten graph connectors kept their attachments. Sequence messages stayed at the appropriate times on their lifelines.
- Inspected the three rendered pages. Verified a return path below the flowchart and the placement of the participant headers, state markers and entity attributes. WPS Writer 12 displayed six pictures, one per diagram.
- In separate copies, selected only the SVG-capable picture branch or removed its SVG extensions to exercise PNG alone. Word opened six inline pictures over three pages in each case. The SVG copy rendered vector paths, the bitmap copy rendered two images per page.
- Native conversion is capped at 512 objects and 2 MiB of drawing XML per diagram. A failed conversion keeps the complete picture. Geometry and font metrics can differ across readers. Word edits do not modify the Markdown.

## Size and performance

These local checks report sizes in bytes.

| Windows x64 build | Executable | Portable ZIP |
| --- | ---: | ---: |
| Original build and packaging | 75,619,840 | 33,626,483 |
| Original build with optimized packaging | 75,619,840 | 32,566,237 |
| Editable Word diagrams with optimized packaging | 75,687,936 | 32,594,086 |

The compression-only comparison matched all 235 files byte for byte. Only the executable changed in the feature build. The packaged workspace verifier checked all 146 examples and the 29 MarkNice bundle files. Release compiler settings and runtime resource loading were unchanged. The release visual-edit benchmark reused 2,121 of 2,125 blocks at 100 KiB and 21,409 of 21,419 at 1 MiB at the median. This measures model work and excludes GUI rendering.

An existing Linux arm64 0.8.1 DEB shrank from 54,669,430 to 35,988,322 bytes. The original control archive and all 130,207,744 bytes of the data tar matched, including permissions and symlinks. Re-running the script kept the XZ package unchanged. The CI size check reported all eight tested file extensions, ignored signatures, accepted 60,000,000 bytes and warned at 60,000,001 bytes. Native Linux and macOS builds and the Windows NSIS installer remain platform CI checks.

The locked workspace suite passed 2,730 tests with six ignored. The local test profile disabled optimization and debug information. Release packaging used the standard optimized profile. Workspace formatting and Clippy completed successfully. Clippy reported existing warnings outside the changed lines.
