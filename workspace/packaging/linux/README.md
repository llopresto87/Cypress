# Linux desktop entry

Wayland takes a window's taskbar icon from the desktop entry whose name is the
window's application id, `cypress-workspace` (`src/app_icon.rs`, `APP_ID`).
To install for one user, copy `docs/assets/logo/cypress.svg` (the project logo) to
`~/.local/share/icons/hicolor/scalable/apps/cypress-workspace.svg` and `cypress-workspace.desktop`
to `~/.local/share/applications/`, with `Exec=` set to the binary's full path.
X11 and Windows take the icon from the window itself. The SVG is generated from
the same geometry as the in-program mark: `cargo test write_the_svg -- --ignored`.

## AppImage

Each release also carries `CYPRESS-Workspace-<version>-<arch>.AppImage` for
x86_64 and aarch64, with the bundled X11 libraries inside. Download it, then
`chmod +x CYPRESS-Workspace-*.AppImage` and run it. It needs FUSE 2 (`libfuse2`
on Debian and Ubuntu); without FUSE, run it with
`./CYPRESS-Workspace-*.AppImage --appimage-extract-and-run`.
