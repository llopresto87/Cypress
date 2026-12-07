# Debian 12 (glibc 2.36) build image: the lowest supported Linux baseline.
# Binaries built here run on Debian 12 and newer, and Ubuntu 24.04 and newer.
FROM debian:12
ARG RUST_ARCHIVE
ARG RUST_SHA256
ARG CMAKE_ARCHIVE
ARG CMAKE_SHA256
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates curl xz-utils build-essential pkg-config \
      libx11-dev libxext-dev libxft-dev libxinerama-dev libxcursor-dev \
      libxrender-dev libxfixes-dev libpango1.0-dev libcairo2-dev \
      libgl1-mesa-dev libglu1-mesa-dev libegl1-mesa-dev libxkbcommon-dev libwayland-dev \
      wayland-protocols libdbus-1-dev libdecor-0-dev \
    && rm -rf /var/lib/apt/lists/*
# The archive is verified against the digest pinned in linux-build.sh.
RUN curl -fsSL "https://static.rust-lang.org/dist/2026-11-27/${RUST_ARCHIVE}" -o /tmp/rust.tar.xz \
    && echo "${RUST_SHA256}  /tmp/rust.tar.xz" | sha256sum -c - \
    && mkdir /tmp/rust && tar -xJf /tmp/rust.tar.xz -C /tmp/rust --strip-components=1 \
    && /tmp/rust/install.sh --components=rustc,cargo,rust-std-$(uname -m)-unknown-linux-gnu --prefix=/opt/rust \
    && rm -rf /tmp/rust /tmp/rust.tar.xz
# Debian 12 ships CMake 3.25; FLTK needs 3.28 or newer. Pinned and verified.
RUN curl -fsSL "https://github.com/Kitware/CMake/releases/download/v4.1.3/${CMAKE_ARCHIVE}" -o /tmp/cmake.tgz \
    && echo "${CMAKE_SHA256}  /tmp/cmake.tgz" | sha256sum -c - \
    && mkdir /opt/cmake && tar -xzf /tmp/cmake.tgz -C /opt/cmake --strip-components=1 && rm /tmp/cmake.tgz
ENV PATH=/opt/rust/bin:/opt/cmake/bin:$PATH
