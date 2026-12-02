## ADDED Requirements

### Requirement: Tagged publication requires repository quality checks
The release workflow SHALL run the repository quality gate on the same commit used to build the tagged packages. A pushed `v*` tag SHALL publish to GitHub Releases and Aliyun OSS only after the gate succeeds, in addition to the existing packaging, smoke, and updater checks.

#### Scenario: The tagged commit passes the quality gate
- **WHEN** a `v*` tag is pushed and the existing release checks and repository quality gate succeed on that commit
- **THEN** the tagged run can publish the GitHub Release and upload the OSS mirror

#### Scenario: The tagged commit has no successful quality result
- **WHEN** the tagged run's quality gate fails, is cancelled, or is skipped
- **THEN** the tagged run publishes neither the GitHub Release nor the OSS mirror, even if the other checks succeed

#### Scenario: Main and pull requests verify packages
- **WHEN** a push to `main` or a pull request triggers the workflows
- **THEN** quality and packaging checks continue to run without publishing a release or uploading the mirror

#### Scenario: A maintainer runs a signing rehearsal
- **WHEN** a maintainer dispatches a release run with no `mirror_tag`
- **THEN** it builds and verifies packages for rehearsal without publishing to either destination

#### Scenario: A maintainer repairs an existing release mirror
- **WHEN** a maintainer dispatches a mirror repair with `mirror_tag` naming an already-published stable release
- **THEN** the repair uploads the published assets without rebuilding, re-running quality checks, or changing the GitHub Release
