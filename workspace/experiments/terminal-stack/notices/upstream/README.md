# Supplemental dependency notices

`PROVENANCE.json` binds each notice to a specific registry archive, its
declared license, and the repository commit and crate directory recorded
inside that archive. The crate's original manifest also matches the Git
blob stored at the recorded commit. Each retained upstream text has a
SHA-256 checksum and a Git blob object ID. The upstream commit and path
associations were verified against GitHub's pinned tree entries when the
bundle was assembled. Offline packaging checks the recorded associations
against the locked crate and verifies the staged bytes against both hashes.
It checks the required notice names and roles for each reviewed crate family.

- The three AccessKit crates carry both MIT and Apache-2.0 texts, the
  copyright authors list, and the Chromium BSD-style notice identified
  in their upstream licensing section. The `accesskit` crate's
  `src/geometry.rs` also retains its original kurbo attribution in the
  included registry source.
- The pinned `block2`, `objc-sys`, `objc2`, and six Objective-C framework
  crates declare MIT and use their exact revisions' repository-level
  `LICENSE.txt`.
- At the `objc2-encode 4.1.0` revision, upstream `LICENSE.md` declares
  MIT for this crate. The bundle preserves that exact statement and the
  full MIT notice from the immediate parent of the upstream commit that
  replaced `LICENSE.txt`. The predecessor manifest declares the same
  MIT license. The archived provenance distinguishes the release
  statement and the retained historical notice.

To verify upstream data independently, use each record's repository,
commit and path to locate its Git tree entry and raw file. For example, the
[AccessKit license inventory](https://github.com/AccessKit/accesskit/blob/5801c4a49ff9b2c9ec3f77b3c31272d0da4c5cd3/README.md#license),
[objc2-encode release statement](https://raw.githubusercontent.com/madsmtm/objc2/8d214f5477365ffcbcbb7de058c86ed9a518efb7/LICENSE.md),
and [historical MIT notice](https://raw.githubusercontent.com/madsmtm/objc2/757cd841d0293341dbefd9b99d7548dec244ffde/LICENSE.txt)
provide the relevant upstream declarations and texts. Git blob IDs hash
the byte sequence `blob <length>\0` followed by the unmodified file bytes.
The bundle retains the bytes downloaded from those commit-bound files.

The archived notices inventory is tied to the selected Cargo build
graph. Upstream objc2's license statement also identifies uncertainty
around Apple SDK-derived bindings. Redistribution clearance remains
unverified.
