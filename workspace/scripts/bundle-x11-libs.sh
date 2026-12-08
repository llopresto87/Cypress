#!/bin/sh
# Copy the three X11 client libraries FLTK links at start (libXinerama,
# libXcursor, libXfixes) out of a build image into <dest>/lib, with their Debian
# copyright files and a PACKAGES.txt (soname, package, version), then write the
# SHA-256 file covering the binary and the libraries.
# Usage: bundle-x11-libs.sh <dest> <image> <platform> <multiarch-triplet> <dpkg-arch>
set -eu
dest=$1 image=$2 platform=$3 triplet=$4 dpkgarch=$5
rm -rf "$dest/lib"; mkdir -p "$dest/lib"
docker run --rm --platform "$platform" -u "$(id -u):$(id -g)" -v "$dest/lib:/lib-out" "$image" sh -c '
    triplet=$1; arch=$2; : > /lib-out/PACKAGES.txt
    for pair in libXinerama.so.1:libxinerama1 libXcursor.so.1:libxcursor1 libXfixes.so.3:libxfixes3; do
        so=${pair%%:*}; pkg=${pair##*:}
        cp -L "/usr/lib/$triplet/$so" /lib-out/
        cp "/usr/share/doc/$pkg/copyright" "/lib-out/copyright.$pkg"
        printf "%s %s %s\n" "$so" "$pkg" "$(dpkg-query -W -f="\${Version}" "$pkg:$arch")" >> /lib-out/PACKAGES.txt
    done' sh "$triplet" "$dpkgarch"
(cd "$dest" && sha256sum cypress-workspace lib/*.so.* > cypress-workspace.sha256)
