## MODIFIED Requirements

### Requirement: Setup SHALL support cloud keys and local models without unnecessary fields
AI settings SHALL offer OpenAI, Anthropic, DeepSeek, Gemini, xAI, Mistral, Moonshot, Qwen, Zhipu, OpenRouter, AI API (aiapi.network), Local/Ollama, and custom OpenAI-compatible presets. Basic setup SHALL expose enablement, provider, a masked API key where required, model selection or manual entry, and an explicit Test Connection action. Each cloud preset SHALL fill an editable endpoint and an editable starter model id. Local and custom presets SHALL leave the model empty. Presets SHALL fill a suitable editable endpoint. The endpoint field SHALL be visible in basic setup whenever the selected preset ships without a usable default endpoint (custom) or commonly requires editing (local), so first-time setup of those presets never requires opening Advanced. Protocol SHALL be chosen from the supported protocol choices constrained by the preset, never typed as free text. The visible protocol labels SHALL be localized, while the stored protocol values remain `responses`, `chat`, and `anthropic`. Timeout, output, context, and tool limits SHALL be edited as individually labeled numeric fields, each validated independently. The context-size and output-size fields SHALL be edited as whole kibibytes and SHALL show an approximate token estimate derived from the byte value. A restore control SHALL put the recommended factory limits into the draft without saving them. Advanced settings SHALL retain endpoint and protocol overrides for cloud presets, the limits fields, and user writing instructions. Local endpoints SHALL support an absent key. Model-list discovery SHALL occur only after explicit user action and SHALL fall back to manual model entry when unsupported. Provider choices MAY wrap inside the scrolling settings body.

#### Scenario: Cloud setup with a preset
- **WHEN** the user selects a cloud preset, enters a key and a model, and saves valid settings
- **THEN** the profile can be used without manually entering an endpoint or editing a configuration file
- **AND** opening settings or changing a field does not send document content or test requests

#### Scenario: Local setup without a key
- **WHEN** the user selects Local/Ollama with a running local endpoint and manually enters an installed model
- **THEN** the profile can be saved and tested without requiring a paid account or an API key

#### Scenario: Custom endpoint setup without Advanced
- **WHEN** a first-time user selects the custom OpenAI-compatible preset
- **THEN** the endpoint field is visible in basic setup and the save validation names it if left empty
- **AND** the protocol is selectable from the supported choices rather than typed

#### Scenario: New cloud preset supplies a starter model
- **WHEN** the user selects Gemini, xAI, Mistral, Moonshot, Qwen, Zhipu, OpenRouter, or AI API (aiapi.network) on a new draft
- **THEN** the draft receives that preset's HTTPS endpoint, chat protocol, and starter model id
- **AND** the user can replace the model id before saving

#### Scenario: Reveal only the typed API key
- **WHEN** the user types an API key and chooses to show it
- **THEN** the field shows the typed characters and allows them to be copied
- **AND** choosing hide returns the field to asterisks
- **AND** a previously saved key is not loaded into the field
