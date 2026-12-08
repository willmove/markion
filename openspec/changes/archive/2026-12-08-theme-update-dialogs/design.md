## Context

The updater uses platform or GPUI fallback prompts. The unsaved-changes confirmation already has a palette-aware prompt view with keyboard controls and a one-shot response.

## Goals / Non-Goals

Use one view for both dialogs. Preserve localized action labels, the safe dismissal action, and the updater's existing state transitions.

## Decisions

- Parameterize the existing prompt view with caller-provided actions. The updater supplies localized content and uses the active theme when the prompt opens. App-owned rendering works across platform backends.
- Constrain the card to the current window, wrap text within the content width, and let oversized details scroll independently of the actions.
- Serialize updater prompts with the existing update state and wait for an existing in-window prompt to finish before presenting the update. The prompt response returns to the existing download, browser, install, or dismissal path.

## Risks / Trade-offs

Modal changes can affect focus restoration and dirty-document protection. Exercise the rendered prompts with real keyboard and pointer events and check that deferring or blocking installation retains the staged package.
