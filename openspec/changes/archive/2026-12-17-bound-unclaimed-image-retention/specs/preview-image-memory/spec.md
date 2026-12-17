## ADDED Requirements

### Requirement: Bounded unclaimed image resources
The preview cache SHALL release large ready rasters when their final claim ends. All eviction paths including capacity reservation SHALL forward displaced image handles for GPUI release. A still-claimed image or pending decode MUST remain protected.

#### Scenario: Large image is shared
- **WHEN** two tabs claim one large raster and one claim ends
- **THEN** the remaining claimant continues to use the same ready identity and the last release returns its render handle

#### Scenario: A new reservation displaces an old image
- **WHEN** entry capacity is reached and an unclaimed ready image can be evicted
- **THEN** the displaced handle reaches GPUI cleanup and smaller unclaimed images can otherwise be reused
