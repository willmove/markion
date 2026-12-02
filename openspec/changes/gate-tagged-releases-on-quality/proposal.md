## Why

A version tag can publish to GitHub Releases and Aliyun OSS even when the repository quality gate fails for that commit. Both destinations distribute packages and updater metadata, so the release workflow needs to enforce the gate before publication.

## What Changes

- Run the existing repository quality gate on the tagged commit in the release workflow.
- Require a successful gate before publishing to either destination. Keep packaging checks on branch pushes and pull requests, and keep manual OSS repair available for already-published releases.
- Reconcile existing formatting and OpenSpec validation failures so a future tag can pass the same checks.
- **Non-goals** include changing the test suite, package contents, signing requirements, or OSS transfer logic.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-packaging` requires the repository quality gate to pass on the commit being published to either destination.

## Impact

The release workflow calls the existing quality workflow, and the release runbook documents the new dependency. The changes to Rust sources are limited to formatting.
