## ADDED Requirements

### Requirement: HTML preview derivation work stays linear in block size

Deriving preview blocks for raw HTML SHALL perform work bounded by the block's own length and the number of parts it produces. A coalesced `PreviewBlock::Html` SHALL derive its image descriptors once for the final block text rather than once per coalesced parser event, and those descriptors SHALL equal the descriptors derived from that final text directly. Resolving table starts and closing tags inside a block SHALL NOT copy or re-scan the whole remaining fragment once per scan step. Derivation SHALL NOT become super-linear in the number of coalesced events, tables, or tags inside one block.

#### Scenario: Many coalesced HTML events derive one descriptor pass

- **WHEN** a raw HTML block is delivered as many consecutive parser events that coalesce into one preview block
- **THEN** that block's image descriptors are derived once from the coalesced text
- **AND** the descriptors equal the descriptors derived from that text directly

#### Scenario: One block holding many tables stays linear

- **WHEN** a single raw HTML block contains hundreds of small tables
- **THEN** preview derivation completes with scan work bounded by the block length
- **AND** every table still resolves to its own grid part

### Requirement: Visual Edit prose partitioning work stays linear in leaf count

Partitioning Visual Edit prose around nested Markdown images SHALL perform work bounded by the number of visual leaves plus the number of nested images, not by the product of parent leaves and all leaves. A document with no nested images SHALL NOT rescan every leaf once per paragraph or heading leaf, and the partitioned rows SHALL stay identical to the previous result.

#### Scenario: Image-free document does not rescan leaves per parent

- **WHEN** Visual Edit derives rows for a document of many paragraphs and headings that contain no nested images
- **THEN** partitioning visits each leaf a bounded number of times
- **AND** the produced rows are unchanged

#### Scenario: Nested images still partition in source order

- **WHEN** a paragraph contains nested Markdown images with prose between them
- **THEN** rows alternate prose and image in source order
- **AND** every source byte of the paragraph is owned by exactly one row
