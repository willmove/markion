## 1. Persistence

- [x] 1.1 Move the optional macOS directory operation off the document write path, preserve file synchronization, publication and non-document semantics.
- [x] 1.2 Test delayed directory access, subsequent writes, denied access and pre-publication failure.

## 2. Navigation and verification

- [x] 2.1 Show direct folder entry and cancellation shortcuts in the localized macOS save panel and test coverage across languages.
- [x] 2.2 Provide a local macOS save-by-path prompt independent of the remote browser. Test navigation, normalization, existing entries, atomic collisions and cancellation.
- [x] 2.3 Validate the change, run regression tests and repeat native checks with an isolated app identity. Record the separate scope of the reported selection issue.
