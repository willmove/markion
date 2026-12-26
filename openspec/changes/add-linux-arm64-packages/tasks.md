## 1. Native packaging

- [x] 1.1 Generalize the Focal build, Vulkan stack and RPM builder for both Linux CPUs. Verify shell syntax and test the renderer manifest path.
- [x] 1.2 Add native ARM64 build, resource, glibc and launch gates. Validate the workflow and test rejection of a foreign ELF or loader.

## 2. Delivery

- [x] 2.1 Select ARM64 downloads and signed entries in the updater. Test mixed architectures, missing assets, keyless builds and unsupported package types.
- [x] 2.2 Extend signing, manifests, mirror publication and repair. Exercise new and historical release sets using local fixtures.
- [x] 2.3 Document packages and update the release checklist. Check architecture names and signature counts against the generated manifests.

## 3. Integration

- [x] 3.1 Run workspace tests, formatting, workflow lint, diff checks and strict OpenSpec validation.
- [ ] 3.2 Confirm the native ARM64 CI build and smoke jobs produce the three verified packages on an ARM64 runner before publication.

Local verification used unsigned cross-built DEB, RPM and AppImage previews. The extracted ARM64 programs passed ELF and glibc checks. Under QEMU, the RPM binary opened, edited and saved Markdown with OpenGL and with automatically selected Mesa 24 Vulkan. Earlier software Vulkan runs showed a blank window. Native installation, bundled Lavapipe, FUSE and firejail remain part of 3.2.
