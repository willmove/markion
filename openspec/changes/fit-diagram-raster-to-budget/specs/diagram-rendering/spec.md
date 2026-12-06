## ADDED Requirements

### Requirement: Diagram rasterization scales down to fit the raster byte budget and edge cap

Diagram rasterization SHALL use the default supersampling factor when the resulting raster fits within both the configured raster byte budget and the maximum texture edge limit. When a diagram's intrinsic size would exceed either bound at full supersampling, the rasterizer SHALL uniformly reduce the raster scale to the highest scale that fits within both bounds while presenting the cached image at its sanitized intrinsic size and aspect ratio.

#### Scenario: Large diagram clamps raster scale to fit the cache byte budget
- **WHEN** a diagram's sanitized intrinsic size would exceed the configured raster byte budget at the default supersampling factor
- **THEN** the rasterizer uniformly reduces the raster scale so the resulting BGRA raster fits within the configured byte budget
- **AND** the cached entry becomes ready and presents at the diagram's sanitized intrinsic size and aspect ratio

#### Scenario: Very wide diagram clamps raster scale to the texture edge limit
- **WHEN** a diagram's sanitized intrinsic width or height would exceed the maximum raster edge at the default supersampling factor
- **THEN** the rasterizer uniformly reduces the raster scale so neither raster axis exceeds the maximum edge
- **AND** the diagram still presents at its sanitized intrinsic size without clipping or distortion
