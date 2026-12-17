## ADDED Requirements

### Requirement: Startup document routing is time-bounded

Routing an external document open at startup SHALL NOT block a launch indefinitely. Acquiring the routing registry lock SHALL be bounded by a fixed timeout, and a launch that cannot acquire it in time SHALL start a normal local window with the requested paths instead of waiting or exiting. Handoff attempts SHALL be bounded to a small number of the newest endpoint descriptors with short loopback timeouts, so a registry directory holding many stale descriptors cannot extend the locked window without bound. A launch that cannot hand off for any reason SHALL still open the requested files locally.

#### Scenario: Registry lock is held by another process

- **WHEN** a launch carrying documents cannot acquire the routing registry lock within the bounded timeout
- **THEN** Markion starts a normal window with the requested documents
- **AND** startup does not stall waiting for the lock

#### Scenario: Registry holds many stale endpoint descriptors

- **WHEN** the registry directory holds many endpoint descriptors that cannot accept a request
- **THEN** handoff attempts stop after a bounded number of newest descriptors
- **AND** the launch still opens the requested documents locally

#### Scenario: Healthy running window still receives the documents

- **WHEN** a running window's endpoint is the newest descriptor and accepts the request
- **THEN** the running window receives the files and requests foreground activation
