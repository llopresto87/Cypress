# Cypress trial patch for VTE 0.15.0

This directory contains the pinned [VTE 0.15.0 crate](https://crates.io/crates/vte/0.15.0)
from the Alacritty project. The upstream archive SHA-256 is
`a5924018406ce0063cd67f8e008104968b74b563ee1b85dde3ed1f7cb87d3dbd`
and its recorded Git commit is `3b3da71c34cc1256c7e20981cf03f8eb95e08ffc`.
The original metadata and Apache-2.0 and MIT license files are included.

Cypress modifies `src/lib.rs` and `src/ansi.rs` to add opt-in guarded ANSI
processing. The OSC payload guard checks the raw buffer before retaining
one more byte. A guarded `no_std` parser also fails when the fixed buffer
would overflow, even if the configured byte limit is larger. ANSI processing
calls the app's input guard before sending a character to the terminal
engine, including CSI repetition and
synchronized replay. Either rejection is permanent and stops callbacks
before later terminal data can change the grid or produce responses.
Ordinary callers can continue using the existing APIs without opting in.

One OSC is exempt from the permanent stop. When the configured payload limit
is reached in an OSC whose first parameter, closed by its `;`, is exactly
`52`, the parser keeps no further byte of it, dispatches nothing of it, and
ends it where any OSC ends: at BEL, CAN, SUB or any ESC, including ST. The
output after it is parsed as after an in-limit OSC. The skip uses a flag of
its own that never stops the advance loops, and it holds across reads and
in synchronized replay. `052`, `521`, a `52` with no closed first parameter
and every other OSC keep the permanent stop, as does an OSC 52 that fills a
`no_std` parser's fixed buffer. `Parser::take_discarded_osc52` and
`Processor::take_discarded_osc52` report each skipped OSC 52 once, on the
normal and the synchronized-replay paths alike, since both advance the one
parser. The workspace reads that report once per turn and names the copy
"too large" on its pane; the skip itself does not depend on the read.

The guarded processor also offers an optional hook directly after dispatching
each indexed or dynamic color query, including queries inside synchronized
output. Alacritty 0.25.1 emits its `ColorRequest` synchronously at that point.
The workspace resolves that request against the effective renderer palette
and the current Alacritty color overrides. This preserves order when later
parameters or bytes update or reset the same color. The hook does not parse a
second copy of the output or change the engine’s wire formatting. Guarded
OSC 4 accepts up to 16 indexed color pairs using fixed parameter storage.
The first excess pair stops guarded parsing before any part of that OSC
is dispatched. Other commands and unguarded callers keep the upstream
parameter limit.

The native workspace also opts out of OSC 8 hyperlink metadata. The processor
skips OSC 8 dispatch before allocating a URI or link ID. This avoids
retaining unrelated targets in the scrollback and alternate grids while
preserving visible label text, styles and surrounding terminal output.
The opt-out applies to synchronized replay. Other callers keep upstream OSC 8
behavior.

The synchronized-update buffer now starts without a heap reservation and
grows on demand. Growth requests round up geometrically and stop at the
existing 2 MiB buffer ceiling. The allocator may provide more capacity than
requested. Allocation failure takes the existing overflow path, replaying
buffered data before parsing subsequent bytes directly. Capacity remains
available for later synchronized updates in the same terminal.

`Parser::in_osc_string` and its `Processor` forwarder report whether the
parser is inside an OSC string. They read state only: no field, state or
feed path changes. The workspace uses them to keep an unseen mark on a string
left open across reads, at the cost of one comparison per parse. On a VTE
update, check which states enter and leave `OscString`.

On a VTE update, check the normal, repeated-character, and synchronized
dispatch paths. On an Alacritty or Unicode width update, also check
`allow_terminal_character` against the upstream zero-width target selection.
Remove this copy when equivalent opt-in upstream controls are available.
