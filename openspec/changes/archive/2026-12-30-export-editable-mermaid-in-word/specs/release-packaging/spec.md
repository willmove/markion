## ADDED Requirements

### Requirement: Monitor distribution size without reducing functionality

Native packaging SHALL report the byte size of downloadable application packages and flag downloads above the 60,000,000 byte target for review. Size optimization SHALL retain the application binary, offline assets, licenses, platform dependencies and runtime performance. The target SHALL NOT block a full-featured package.

#### Scenario: Measure a built package
- **WHEN** a native job prepares packages for upload
- **THEN** the build reports per-file sizes and warns if a download exceeds the target

#### Scenario: Compress a distribution archive
- **WHEN** the portable ZIP or Debian package is compressed for distribution
- **THEN** extraction provides the complete original payload without additional startup work
