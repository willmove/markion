## Why

AI API (aiapi.network) is an OpenAI-compatible service. Today it needs the Custom preset, where the user types the endpoint, protocol and model ID by hand.

## What Changes

- Add an `aiapi_network` cloud preset with the endpoint `https://api.aiapi.network/v1`, the chat protocol, a required key and the editable starter model `glm-5.3-flash`.
- List the preset after OpenRouter in the provider choices and in the English and Chinese AI guides.

Non-goals include changes to the default provider, the other presets, the protocols or the request code.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ai-configuration` — add one cloud preset.

## Impact

Only the preset table, its label and test, and the two guides change. Saved profiles are unaffected.
