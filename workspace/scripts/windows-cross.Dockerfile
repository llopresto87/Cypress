# Local feedback loop for the Windows port: cross-compile to x86_64-pc-windows-gnu
# on Debian 12 with MinGW-w64. CI's windows job is the authority; this is a
# faster way to see compile errors.
FROM debian:12
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates curl xz-utils build-essential pkg-config git \
      gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix \
    && rm -rf /var/lib/apt/lists/*
RUN update-alternatives --set x86_64-w64-mingw32-gcc /usr/bin/x86_64-w64-mingw32-gcc-posix \
 && update-alternatives --set x86_64-w64-mingw32-g++ /usr/bin/x86_64-w64-mingw32-g++-posix
RUN curl -fsSL https://static.rust-lang.org/dist/2026-11-27/rust-1.100.1-x86_64-unknown-linux-gnu.tar.xz -o /tmp/r.tar.xz \
    && echo "cf0d1dc00dbccc0bc63ec0bdb3da8bafe3e969cb3fbfa36dc5e6205467a50fea  /tmp/r.tar.xz" | sha256sum -c - \
    && mkdir /tmp/r && tar -xJf /tmp/r.tar.xz -C /tmp/r --strip-components=1 \
    && /tmp/r/install.sh --components=rustc,cargo,rust-std-x86_64-unknown-linux-gnu --prefix=/opt/rust \
    && curl -fsSL https://static.rust-lang.org/dist/2026-11-27/rust-std-1.100.1-x86_64-pc-windows-gnu.tar.xz -o /tmp/s.tar.xz \
    && curl -fsSL https://static.rust-lang.org/dist/2026-11-27/rust-std-1.100.1-x86_64-pc-windows-gnu.tar.xz.sha256 | awk '{print $1"  /tmp/s.tar.xz"}' | sha256sum -c - \
    && mkdir /tmp/s && tar -xJf /tmp/s.tar.xz -C /tmp/s --strip-components=1 \
    && /tmp/s/install.sh --components=rust-std-x86_64-pc-windows-gnu --prefix=/opt/rust \
    && rm -rf /tmp/r /tmp/s /tmp/*.tar.xz
RUN curl -fsSL https://github.com/Kitware/CMake/releases/download/v4.1.3/cmake-4.1.3-linux-x86_64.tar.gz -o /tmp/c.tgz \
    && echo "507e9c721d3a0084df30661c4731980daa18f077fdcc71f7d342a21b07b07920  /tmp/c.tgz" | sha256sum -c - \
    && mkdir /opt/cmake && tar -xzf /tmp/c.tgz -C /opt/cmake --strip-components=1 && rm /tmp/c.tgz
ENV PATH=/opt/rust/bin:/opt/cmake/bin:$PATH \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
    CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc \
    CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++ \
    AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
