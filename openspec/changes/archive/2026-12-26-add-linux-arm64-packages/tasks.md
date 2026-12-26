## 1. Native packaging

- [x] 1.1 Generalize the Focal build, Vulkan stack and RPM builder for both Linux CPUs. Verify shell syntax and test the renderer manifest path.
- [x] 1.2 Add native ARM64 build, resource, glibc and launch gates. Validate the workflow and test rejection of a foreign ELF or loader.

## 2. Delivery

- [x] 2.1 Select ARM64 downloads and signed entries in the updater. Test mixed architectures, missing assets, keyless builds and unsupported package types.
- [x] 2.2 Extend signing, manifests, mirror publication and repair. Exercise new and historical release sets using local fixtures.
- [x] 2.3 Document packages and update the release checklist. Check architecture names and signature counts against the generated manifests.

## 3. Integration

- [x] 3.1 Run workspace tests, formatting, workflow lint, diff checks and strict OpenSpec validation.
- [x] 3.2 Confirm the native ARM64 CI build and smoke jobs produce the three verified packages on an ARM64 runner before publication.

Local verification used unsigned cross-built previews. OpenGL and Mesa 24 Vulkan both opened, edited and saved Markdown in QEMU. Some earlier emulated Vulkan runs showed a blank window.

On commit `70e4ff90`, the [native ARM64 job](https://github.com/willmove/markion/actions/runs/51950710833/job/160621755286) verified the DEB, RPM and AppImage binaries, resources and examples. The installed DEB and extracted AppImage opened Markdown on glibc 2.31. The RPM passed packaging and extraction checks. Installation on an RPM-based distribution was outside this run.

The [ARM64 firejail test](https://github.com/willmove/markion/actions/runs/51950710833/job/160628911794) displayed a nonblank AppImage window using bundled Lavapipe without a GPU or system Vulkan driver. The [quality workflow](https://github.com/willmove/markion/actions/runs/51950710864) passed. No release tag or production signatures were created.
