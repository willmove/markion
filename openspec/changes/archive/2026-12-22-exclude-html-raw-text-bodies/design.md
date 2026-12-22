# Design

## Context

HTML previews are decomposed into styled text, images and grids. Separate table discovery can detect markup hidden within script or style bodies.

## Goals / Non-Goals

Exclude raw-text payloads from every shared preview consumer while retaining original source for editing. General HTML sanitization and changes to authored inline Markdown are out of scope.

## Decisions

Share a forward tag cursor across discovery, preview and cell parsing. Move past complete opening tags before finding case-insensitive end names with valid boundaries. Consume unmatched bodies to fragment end. Updating only the preview index would leave table discovery independent. Derive parts from the existing cached block source, retaining version and image ownership.

## Risks / Trade-offs

An invalid end tag may expose content or consume following text → test quoted opener attributes, misleading closing prefixes, missing ends and visible content after a valid end.
