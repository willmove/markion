# Keep both cargo-packager's rebuild and linuxdeploy's library discovery on Focal.
FROM ubuntu:20.04
ARG DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential ca-certificates clang cmake curl file git gnupg pkg-config python3 xz-utils \
    libglib2.0-dev libssl-dev libfontconfig1-dev libwayland-dev libxkbcommon-dev \
    libxkbcommon-x11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libvulkan-dev libasound2-dev \
    fonts-dejavu-core fonts-liberation fonts-noto-cjk libfuse2

# The cache holds the complete software stack, separate from the Cargo target.
ARG BUILD_VULKAN=true
RUN if [ "$BUILD_VULKAN" = true ]; then \
    curl -fsSL --retry 4 https://apt.llvm.org/llvm-snapshot.gpg.key -o /usr/share/keyrings/llvm.asc && \
    gpg --show-keys --with-colons /usr/share/keyrings/llvm.asc | grep -q '^fpr:::::::::6084F3CF814B57C1CF12EFD515CF4D18AF4F7421:' && \
    echo 'deb [signed-by=/usr/share/keyrings/llvm.asc] https://apt.llvm.org/focal/ llvm-toolchain-focal-15 main' > /etc/apt/sources.list.d/llvm.list && \
    apt-get update && apt-get install -y --no-install-recommends \
    gcc-10 g++-10 python3-venv bison flex ninja-build llvm-15-dev libpolly-15-dev \
    libx11-dev libx11-xcb-dev libxcb-dri3-dev libxcb-present-dev libxcb-shm0-dev \
    libxcb-randr0-dev libxcb-sync-dev libxshmfence-dev libxrandr-dev libdrm-dev zlib1g-dev ; fi

ENV HOME=/tmp/markion CARGO_HOME=/tmp/markion/.cargo \
    PATH=/opt/rust/bin:/tmp/markion/.cargo/bin:$PATH APPIMAGE_EXTRACT_AND_RUN=1
WORKDIR /workspace
