## Context

`quality.yml` owns the Windows runner setup and invokes `scripts/check-quality.ps1`. The release workflow already waits for the package builds, smoke jobs, and updater metadata. Its OSS repair job can run when those jobs are skipped because it reuses published assets.

## Goals / Non-Goals

**Goals** are a single CI definition of the quality gate and an explicit dependency in the tagged release run.

**Non-goals** include coordinating independent runs through the GitHub API or changing the contents of the gate.

## Decisions

- Call `quality.yml` through a same-repository `workflow_call` job when a `v*` tag is pushed. The called workflow uses the caller's event checkout, so quality and packaging use the same revision. This keeps a single copy of the runner setup and requires no cross-run status queries. Include the caller's workflow name in the quality concurrency group to isolate it from a standalone quality run on the same ref.
- Keep quality checks and native builds parallel. Both publication jobs depend directly on quality. GitHub Release uses the default success condition for `needs`, while the mirror explicitly checks every dependency's result and still allows a manual repair with skipped dependencies.
- Treat a version-tag push as the public release path. A dispatch without `mirror_tag` is a signing rehearsal. A dispatch with `mirror_tag` downloads the existing GitHub Release assets and uses the supplied tag for its checkout. The tagged mirror uses the event checkout to keep its packager config on the same revision as the packages.

## Risks / Trade-offs

- Tag runs consume one additional Windows quality job. Running it alongside packaging avoids imposing a serial wait.
- A current failure in the shared gate blocks tagged publication. Format the existing Rust files that fail the formatting check and reconcile the active OpenSpec deltas before relying on the gate.

## Migration Plan

Land the workflow changes on `main` so future version tags carry the reusable workflow and its callers. Existing releases keep their original assets and can still use manual mirror repair.
