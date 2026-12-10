## Context

Markion already resolves file identity and protects dirty tabs for in-app opens. Windows and Linux launch the binary with arguments. macOS can deliver Finder opens to the application delegate as file URLs before or after window initialization.

## Decisions

- Route explicit file launches before creating a GPUI window. Serialize discovery and registration per local user profile and authenticate requests to a loopback-only endpoint. Advertise every live instance so a preference change and the exit of the original instance both work without restarting Markion. Keep normal launches and folder-only CLI launches independent.
- Collect file URLs from the macOS delegate. Treat launch-time URLs as startup arguments. For a subsequent Finder request, reuse the receiving window when enabled and launch a separate Markion process when disabled.
- Preserve native path encoding across the handoff. Carry the launcher activation token on Wayland, grant the destination foreground permission on Windows and use GPUI window activation on the receiver.
- Briefly collect adjacent forwarded launches because file managers may launch one process per selected file. A batch appends tabs and focuses existing paths. One incoming document follows the tab preference. Run document reads off the UI thread and recheck tab identity before replacing a clean tab.
- Supersede the default-on policy from the initial open-documents-in-current-tab rollout. Keep the existing preference key and honor explicit values. Default missing and invalid tab preferences to opening separate tabs. Default missing and invalid single-instance values to reusing an existing window, and persist the choice in the same preference file.

## Risks / Trade-offs

Desktop compositors retain final control over foreground activation. If local forwarding is unavailable, the launcher handles the documents directly. Native file associations and launch behavior need verification on each target.
