# Cross-compile the aarch64 Linux binary on an x86_64 Debian 12 host.
# The result links against Debian 12's arm64 libraries (glibc 2.36).
FROM debian:12
RUN dpkg --add-architecture arm64 && apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates curl xz-utils build-essential pkg-config \
      gcc-aarch64-linux-gnu g++-aarch64-linux-gnu libwayland-bin wayland-protocols \
      libx11-dev:arm64 libxext-dev:arm64 libxft-dev:arm64 libxinerama-dev:arm64 \
      libxcursor-dev:arm64 libxrender-dev:arm64 libxfixes-dev:arm64 \
      libpango1.0-dev:arm64 libcairo2-dev:arm64 libgl1-mesa-dev:arm64 \
      libglu1-mesa-dev:arm64 libegl1-mesa-dev:arm64 libxkbcommon-dev:arm64 \
      libwayland-dev:arm64 libdbus-1-dev:arm64 \
    && rm -rf /var/lib/apt/lists/*
RUN curl -fsSL https://static.rust-lang.org/dist/2026-11-27/rust-1.100.1-x86_64-unknown-linux-gnu.tar.xz -o /tmp/r.tar.xz \
    && echo "cf0d1dc00dbccc0bc63ec0bdb3da8bafe3e969cb3fbfa36dc5e6205467a50fea  /tmp/r.tar.xz" | sha256sum -c - \
    && mkdir /tmp/r && tar -xJf /tmp/r.tar.xz -C /tmp/r --strip-components=1 \
    && /tmp/r/install.sh --components=rustc,cargo,rust-std-x86_64-unknown-linux-gnu --prefix=/opt/rust \
    && curl -fsSL https://static.rust-lang.org/dist/2026-11-27/rust-std-1.100.1-aarch64-unknown-linux-gnu.tar.xz -o /tmp/s.tar.xz \
    && echo "0d3133492cb063e54073458f05dc59d7ec05a944f6942f47854b6aef74b6ec26  /tmp/s.tar.xz" | sha256sum -c - \
    && mkdir /tmp/s && tar -xJf /tmp/s.tar.xz -C /tmp/s --strip-components=1 \
    && /tmp/s/install.sh --components=rust-std-aarch64-unknown-linux-gnu --prefix=/opt/rust \
    && rm -rf /tmp/r /tmp/s /tmp/*.tar.xz
RUN curl -fsSL https://github.com/Kitware/CMake/releases/download/v4.1.3/cmake-4.1.3-linux-x86_64.tar.gz -o /tmp/c.tgz \
    && echo "507e9c721d3a0084df30661c4731980daa18f077fdcc71f7d342a21b07b07920  /tmp/c.tgz" | sha256sum -c - \
    && mkdir /opt/cmake && tar -xzf /tmp/c.tgz -C /opt/cmake --strip-components=1 && rm /tmp/c.tgz
ENV PATH=/opt/rust/bin:/opt/cmake/bin:$PATH \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc \
    CXX_aarch64_unknown_linux_gnu=aarch64-linux-gnu-g++ \
    AR_aarch64_unknown_linux_gnu=aarch64-linux-gnu-ar \
    PKG_CONFIG_ALLOW_CROSS=1 \
    PKG_CONFIG_LIBDIR=/usr/lib/aarch64-linux-gnu/pkgconfig:/usr/share/pkgconfig \
    PKG_CONFIG_SYSROOT_DIR=/
