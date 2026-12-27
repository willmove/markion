# Linux graphics troubleshooting

The standalone GPUI uses wgpu for both Wayland and X11. It tries the graphics
adapters available to the session and can use Vulkan or OpenGL. Mesa's Lavapipe
provides software Vulkan on systems without a usable hardware driver. [GPUI Linux documentation](https://gpui.rs/docs/platforms/linux/)

## Automatic startup

Launch Markion normally. The same policy runs on physical machines and VMs,
on x86_64 and ARM64. It tests the actual application window. There is no
requirement to select a GPU or set an environment variable.

When only CPU adapters are usable, Markion prefers OpenGL over an equally
ranked Vulkan adapter. On Ubuntu 22.04 with Xvfb we observed a black window
after successful software Vulkan submission. Software OpenGL displayed the
same document correctly.

1. Try the system adapters on Wayland when advertised, then X11 when available.
   An unreachable display is skipped for the rest of this launch.
2. Try OpenGL and Vulkan separately, then Mesa software OpenGL and the
   packaged software Vulkan stack when available. Each attempt runs in a fresh
   process with the original file arguments. The supervisor can recover from
   a graphics crash or a 15-second stall in display connection or first-frame
   startup. It never restarts a session after the first submitted frame.
3. Prefer a successful combination for up to seven days in the same environment.
   A changed package, session, GPU or driver fingerprint resets this preference.
   Explicit backend or software settings bypass the cache.

Run `markion --diagnose` to inspect the architecture, advertised displays,
driver directories and available startup plan without opening an editor.
The log records each attempt and the first submitted frame. Submission is
the signal from wgpu and cannot verify what a monitor actually displays.
Graphics startup still needs a usable desktop session and a working driver,
which can be software-only. A single-use inherited `WAYLAND_SOCKET` is passed
directly to GPUI and cannot be replayed across attempts.

If no adapter can initialize the window, Markion prints a message on stderr, shows a
native dialog when `zenity`, `kdialog` or `xmessage` is available, and exits
with status 1.

To try OpenGL by itself in a desktop session, run `WGPU_BACKEND=gl markion`.
Mesa's EGL and OpenGL drivers must be installed. The equivalent setting for
Vulkan is `WGPU_BACKEND=vulkan`. If a packaged launcher retries with software
Vulkan, it selects the Vulkan backend for that attempt.

## Startup errors mentioning GLIBC

On Kylin V10 SP1 2303 and other older desktops, run `getconf GNU_LIBC_VERSION`.
The original v0.8.0 x86_64 DEB and AppImage downloads require glibc 2.35.
If your system reports 2.31, use a package built for the 2.31 baseline.
Keep your system libc and libm in place. Graphics settings take effect only
after the system loader starts Markion.

On Kylin V10 SP1 with UKUI on X11 in VMware, the compatible packages
selected the system SVGA3D adapter via X11 EGL. Check for both
`trying OpenGL via X11 EGL` and `Selected GPU adapter: "SVGA3D` in the
startup log. Leave the backend unset for normal use.

## Kylin V10 23.03 on Wuying

An X11 cloud session may expose only Mesa's CPU renderer, `llvmpipe`.
If the log reaches `trying OpenGL via X11 EGL` and then ends with a
segmentation fault, check the build and Mesa version. Older builds passed
an empty attribute list that can crash Mesa 20.0 when opening the default
display. A build with the X11 screen fix also handles the GLSL 330 limits
that can prevent device creation or make text appear as dots.

For a source checkout containing the fix, run `cargo build --locked`
and launch `./target/debug/markion` in the desktop session. Leave the
backend unset. Look for `Selected GPU adapter: "llvmpipe` and `(Gl)`,
then check that document text stays readable after a resize. A missing
Vulkan device can coexist with working OpenGL. You can check the installed
driver versions with `dpkg-query -W libegl-mesa0 libgl1-mesa-dri`.

## Open and Open Folder do not show a dialog

If the editor already displays text, look at the log immediately after
pressing Ctrl+O or Ctrl+Shift+O. A `ServiceUnknown` warning for
`org.freedesktop.portal.FileChooser` indicates a desktop service problem.
Changing the graphics backend will not restore that service.

On Linux, Markion first asks the desktop portal for a chooser. If the
service or interface is missing, Markion tries `zenity` in the same
graphical session. FileChooser versions 1 and 2 support opening files only,
so Markion uses Zenity for folders on those desktops. The warning can still
appear before the local dialog.
Check `command -v zenity` if you see `using Zenity` without a window.
The session needs either a working desktop file chooser portal or Zenity.
Cancelling a dialog or denying a portal request ends that operation.

## Kylin denies AppImage execution

If the shell reports `Permission denied` before Markion logs anything,
check that the AppImage is executable and that the filesystem allows
execution. Kylin can also ask for permission to run an AppImage. On the
tested desktop, the same file launched after the user approved the prompt.
Verify the download against the release checksum and allow that launch
only if you trust the file and your policy permits it.

## No GPU adapter found that can configure the display surface

Markion has reached window initialization. GPUI detected one or more
adapters, but all failed a device or surface check. Run the same executable
from a terminal to see why each adapter failed.

```sh
RUST_LOG=info markion 2>&1 | tee markion-gpu.log
```

On Mesa 21.2.6, the system Lavapipe driver can report a
`max_color_attachments` limit of two when the renderer requests four.
Leave `WGPU_BACKEND` unset to let Markion try OpenGL as well. If the system
drivers cannot start the renderer, the release DEB and AppImage can
retry on their private Lavapipe driver.

If OpenGL reports `no compatible surface formats`, check for a later
`trying OpenGL via X11 EGL` and `Selected GPU adapter:` entry. Older Mesa
drivers can expose `EGL_EXT_platform_x11` and `EGL_MESA_platform_xcb`
while lacking the `EGL_EXT_platform_xcb` extension used by wgpu. Markion
retries using X11 EGL when the ordinary XCB path fails and OpenGL is
enabled. This also works for source builds with no Vulkan driver. A failed
first attempt is harmless if the next one works.

To isolate this path on a Kylin X11 desktop, run the newly built
executable from the project directory. The second command requests Mesa
software OpenGL for just this launch.

```sh
cargo build --locked --release
WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 ./target/release/markion
```

For a locally packaged DEB use `markion` in place of
`./target/release/markion`. This requires working EGL, OpenGL ES and Mesa
drivers. On a Debian-based system, check the distribution packages
`libegl1`, `libegl-mesa0`, `libgles2` and `libgl1-mesa-dri`. For software
Vulkan, check whether `mesa-vulkan-drivers` provides a Lavapipe ICD.
If neither renderer is available, try the complete glibc 2.31 DEB or
AppImage with its private driver.

In the log, `software Vulkan fallback not used` with `NotBundled` means
Markion could not locate the private driver manifest. A standalone
`cargo build --release` binary and a DEB built with the base packager
configuration rely on system graphics. The release workflow adds the private
driver to both Linux packages using `scripts/build-linux.sh`. For an
installed DEB, check `dpkg -L markion | grep markion-vulkan`. A
`Disabled` reason means the launch environment disabled the retry. Remove
`MARKION_SOFTWARE_VULKAN=0` to restore automatic fallback.

## Arch and Omarchy pacman packages

The pacman package installs `vulkan-swrast` as a dependency. Its desktop
entry and terminal command both try the system graphics configuration first.
If the renderer fails to initialize or the process segfaults during renderer
startup, the launcher retries once using the installed Lavapipe driver with
implicit Vulkan layers disabled for Markion.

Use `env MARKION_SOFTWARE_VULKAN=1 markion` to start directly on software
Vulkan, or `env MARKION_SOFTWARE_VULKAN=0 markion` to use the system
configuration for the whole launch.

For an older pacman installation that crashes during startup, run the
following from your desktop session after installing `vulkan-swrast`.
If the manifest has a different name, use the path printed by
`pacman -Ql vulkan-swrast | grep '/icd.d/'`.

```sh
env WGPU_BACKEND=vulkan VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json \
    VK_LOADER_LAYERS_DISABLE='~implicit~' NODEVICE_SELECT=1 markion
```

## Software Vulkan in the DEB and AppImage

The glibc 2.31 workflow packages Mesa's Lavapipe driver, a Vulkan loader
and supporting libraries under `usr/lib/markion-vulkan/` in each package.
This adds about 20 MB to the DEB download. The bundled driver
(`llvmpipe` in the log) is an automatic fallback. Animations and
scrolling use the CPU and can feel less smooth on slow machines.

The original v0.8.0 DEB, RPM packages and source builds rely on a driver
from your distribution as described below.

For troubleshooting, you can bypass the system driver on the first launch.

Set `MARKION_SOFTWARE_VULKAN` to control the fallback.

| Variable | Effect |
| --- | --- |
| `MARKION_SOFTWARE_VULKAN=1` | Use the bundled software Vulkan driver on the first attempt. |
| `MARKION_SOFTWARE_VULKAN=0` | Never use the bundled driver; show the error instead. |

For example:

```sh
MARKION_SOFTWARE_VULKAN=1 markion
MARKION_SOFTWARE_VULKAN=1 ./markion_*_"$(uname -m)".AppImage
```

## Check what Vulkan sees

```sh
vulkaninfo --summary          # package: vulkan-tools
ls /usr/share/vulkan/icd.d/ /etc/vulkan/icd.d/ 2>/dev/null
```

Markion's log records the adapter and backend it picked. Look for
`Selected GPU (passed configuration test)` followed by the adapter name and backend. Logs are
in `~/.cache/markion/logs/` (or `$XDG_CACHE_HOME/markion/logs/`; the dialog
shows the exact directory).

## Cause 1: no Vulkan driver installed

Typical on virtual machines, cloud desktops, CI runners and minimal installs.
With Vulkan selected, wgpu may report that it found no adapters.

Install your GPU's Vulkan driver, or Mesa's software driver:

```sh
sudo apt install mesa-vulkan-drivers     # Debian, Ubuntu
sudo dnf install mesa-vulkan-drivers     # Fedora
sudo pacman -S vulkan-swrast             # Arch
```

To use one specific driver regardless of what else is installed, point the
Vulkan loader at its manifest:

```sh
WGPU_BACKEND=vulkan VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json markion
# Older Vulkan loaders only understand the previous name:
WGPU_BACKEND=vulkan VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json markion
```

`VK_LOADER_DRIVERS_DISABLE` and `VK_LOADER_LAYERS_DISABLE`, used below, need
Vulkan loader 1.3.234 or newer (Ubuntu 22.04 ships 1.3.204; check with
`vulkaninfo --summary`). On older loaders, use `VK_DRIVER_FILES` /
`VK_ICD_FILENAMES` to select a driver instead.

## Cause 2: a stale driver manifest

A leftover manifest from a removed driver (often NVIDIA after switching GPUs or
uninstalling the proprietary driver) can make the loader fail before it reaches
a working one. Find manifests whose `library_path` no longer exists:

```sh
grep -H library_path /usr/share/vulkan/icd.d/*.json /etc/vulkan/icd.d/*.json
```

Remove the stale package, or disable the manifest for one run:

```sh
VK_LOADER_DRIVERS_DISABLE='nvidia*' markion
```

## Cause 3: a crashing implicit layer

Implicit layers load into every Vulkan application. Mesa's `device_select`
layer has crashed on some setups without a GPU. Disable implicit layers for one
run to check:

```sh
VK_LOADER_LAYERS_DISABLE='~implicit~' markion
```

If that fixes it, disable only the offending layer (for example
`VK_LOADER_LAYERS_DISABLE=VK_LAYER_MESA_device_select`) or set
`NODEVICE_SELECT=1`. The bundled software fallback uses its own loader and
sets both, so it is not affected by broken host layers.

## Reproducing the error dialog

Set `MARKION_SIMULATE_RENDERER_FAILURE=1` to make Markion fail as if GPU
initialization had failed, without touching your drivers. This works in every
build and on every platform, and is how the dialog and its translations are
tested:

```sh
MARKION_SIMULATE_RENDERER_FAILURE=1 MARKION_SOFTWARE_VULKAN=0 markion
```

With automatic fallback, the DEB and AppImage retry with the bundled
driver. The simulated failure repeats there, and the dialog then also reports
that the bundled driver could not start.

## Reporting a problem

If none of this helps, open an issue at
<https://github.com/willmove/markion/issues> with:

- your distribution and desktop session (X11 or Wayland),
- the output of `vulkaninfo --summary`,
- the latest file from Markion's log directory.
