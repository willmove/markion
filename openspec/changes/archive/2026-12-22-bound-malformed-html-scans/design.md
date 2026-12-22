# Design

## Context

A truncated candidate can consume the remaining fragment during quote-aware lookahead. Retrying that scan at every subsequent less-than sign repeats work.

## Goals / Non-Goals

Bound tag lookahead in fragments and cells, preserving literal fallback and quoted attributes. No changes to the HTML dialect, document limits or global caching.

## Decisions

Keep a streaming fast path for successful tags. On failure, track the three possible quote states as the cursor advances. Quote transitions permute states, so each failed lookahead eliminates a distinct state for the remaining suffix. This needs three flags and at most three failed scans per pass, avoiding a reverse index allocation. This preserves valid later markup that truncating the entire tail would lose. Recovery data lives only for the scanner lifetime. Versioned Markdown caches remain unchanged.

## Risks / Trade-offs

Incorrect recovery across quote changes → compare with independent lookahead and measure examined bytes in deterministic tests, including an all-literal tail.
