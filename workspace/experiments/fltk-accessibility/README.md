# FLTK accessibility UI experiment

This small, simulated interface investigates the keyboard and accessibility
capabilities needed by the workspace UI. It is not a terminal prototype, a
project reader, or a production toolkit selection. No processes are launched
and no plant files are read. It uses FLTK 1.5.23 and fltk-accesskit 0.2.1;
Cargo.lock pins the resolved graph. A native build requires CMake and a C++
compiler in addition to Rust. The AccessKit adapter must be kept synchronized
with changing widget state; its presence is not proof of accessibility.

The development host has no observable graphical display. A type check and
native build, if recorded in the implementation plan, do not establish keyboard
interaction, focus order, VoiceOver behavior, or Linux compatibility. This
experiment should be reconciled or removed after the toolkit decision.

On 2026-12-05 the locked native debug build completed on macOS ARM with local
CMake 4.1.3 and Xcode; a process started but display capture was unavailable.
The adapter's convenience loop updates its tree on key-up; this experiment has
not established that pointer-triggered label changes are synchronized. See the
implementation record before drawing conclusions from this experiment.
