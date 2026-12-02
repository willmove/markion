## Why

The system prompt on Windows can show a bright confirmation over a dark Markion window. An unsaved-changes prompt should follow the active Markion theme. See [#145](https://github.com/willmove/markion/issues/145).

## What Changes

- Present the Save, Don't Save, and Cancel confirmation in a themed window overlay for closing a dirty tab, closing the window, or quitting.
- Retain the current decisions and translate interaction with the overlay into the existing prompt result.

Non-goal: restyling unrelated system dialogs or changing save and recovery behavior.

## Capabilities

### New Capabilities

### Modified Capabilities

- `chrome-platform` defines theming and interaction for the unsaved-changes confirmation.

## Impact

Window and tab close prompts. The shared save, discard, and cancel handlers and document caches retain their existing semantics.
