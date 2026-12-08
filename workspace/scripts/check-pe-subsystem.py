#!/usr/bin/env python3
"""Print and check the PE Subsystem field: 2 = WINDOWS_GUI, 3 = WINDOWS_CUI.
Usage: check-pe-subsystem.py FILE.exe [gui|console]   (default: gui)"""
import struct, sys

def subsystem(path):
    with open(path, "rb") as f:
        data = f.read(4096)
    if data[:2] != b"MZ":
        raise SystemExit(f"{path}: not a PE file")
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe:pe + 4] != b"PE\0\0":
        raise SystemExit(f"{path}: no PE signature")
    # COFF header is 20 bytes; Subsystem sits 68 bytes into the optional header.
    return struct.unpack_from("<H", data, pe + 4 + 20 + 68)[0]

if __name__ == "__main__":
    path = sys.argv[1]
    want = {"gui": 2, "console": 3}[sys.argv[2] if len(sys.argv) > 2 else "gui"]
    got = subsystem(path)
    print(f"{path}: Subsystem {got} ({'GUI' if got == 2 else 'console' if got == 3 else 'other'})")
    sys.exit(0 if got == want else 1)
