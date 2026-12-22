## 1. Reproduction

- [x] 1.1 Compare the published amd64 package with glibc-compatible builds and record loader diagnostics and the actual Kylin desktop environment.

## 2. Linux startup

- [x] 2.1 Build DEB and AppImage against the older runtime and verify that the ELF checks accept the rebuilt packages and reject the original.
- [x] 2.2 Address the observed renderer failures and verify system graphics, private fallback, explicit overrides and retry bounds.
- [x] 2.3 Integrate minimum-runtime checks into the Linux packaging workflow and check the scripts and workflow syntax.

## 3. Verification

- [x] 3.1 Launch the rebuilt packages on the running Kylin VMware desktop and verify painting, editing, saving and relaunch using isolated test data.
- [x] 3.2 Document the cause and supported configurations, run workspace tests and validate the change with strict OpenSpec checks.
