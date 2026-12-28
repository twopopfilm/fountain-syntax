# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), with one extra section, Deferred, for work postponed past a
release. 0.1.0 is the first release.

## [Unreleased]

## [0.1.2] - 2026-12-28

### Changed

- `SPEC.md` §4.11 and the `Run::Emphasis` docs now say that an unmatched opener keeps its slot under the 32-opener
  cap; no behaviour changes.
- `TitlePage::get` no longer ties the key's lifetime to the page's, and title-key lookup no longer allocates for
  ASCII keys; matching is unchanged.
- `SPEC.md` §9 now says that `Preamble` and `Text` implement `Default` (empty); no API change.
- `ParseDigestError` names an unknown scheme prefix only when it is at most 16 bytes long, including the `:`; a
  longer one gets the length or digit message. The accepted digest forms are unchanged.
- `SPEC.md` §10.3 and the `canonical` docs now say that underlined emphasis loses its italic as well as its bold, and
  that emphasis with no flag set re-parses as italic; no behaviour changes.
- `SPEC.md` row `OFF-11d` now says that a caret block after a right half can be the left half of the next pair, and
  §4.7 and the `Document::screenplay` docs now say that it cannot join the pair before it; no behaviour changes.
- `SPEC.md` §8 and §13 drop wording from before 0.1 shipped: the names in §8 are fixed for 0.1, and a change to a §13
  item 11 detail that alters a digest needs a new scheme number; no ruling or behaviour changes.
- `SPEC.md` §10.3 and the `canonical` docs now name the nested and literal emphasis shapes that don't round-trip, and
  limit "adjacent emphasis spans" to spans written with the same character; no behaviour changes.
- `SPEC.md` §13 item 10 and §11.7 now say what the F4 tests showed about the importer's parser on Lyrics runs and
  interrupted blocks, and which two shapes remain open; no ruling or behaviour changes.
- `SPEC.md` §8 and §9 are now headed "Syntax tree API" and "Typed view API", which changes their anchors; §8 says
  its properties must not change, and §13 item 11 is no longer marked "for review"; no ruling or behaviour changes.

## [0.1.1] - 2026-12-06

### Changed

- `SPEC.md` row `OFF-9a` now notes that screenplay-tools reads `FADE IN:` as a scene heading, and the 6.1 Reference
  parser column may cite screenplay-tools; no ruling changes.
- `SPEC.md` row `OFF-11c` now says that a plain forced cue with a last caret (`@NAME ^`) is dual.
- `SPEC.md` §4.0 and §3.3 now agree with rows `OFF-11c` and `OFF-6d`: a caret that is not last leaves the line a cue,
  with the caret in the name, and the trailing space after a bare heading prefix (`INT `) counts as its separator.
- `SPEC.md` row `OFF-22a` now says that the indentation before a forcing `!` stays in the view's Action text.
- `SPEC.md` prose now matches the code in §4.1, §4.7, §4.11, §7, §8.3 to §8.5, §9 and §13 item 9, and row `OFF-15d` is
  reworded; no ruling changes.
- `SPEC.md` 8.1 (the `serde` row), 8.6 and 13 item 9 now state the serde encoding that exists (a `Document` serialises
  as its source and is parsed again on read); no behaviour changes.
- The `Digest` parse error now names an unknown scheme prefix such as `fs3:` instead of reporting a wrong length.

## [0.1.0] - 2026-11-20

### Added

- A lossless syntax tree: `parse` never fails, puts a span on every node and keeps every byte of the source,
  including the title page and every block element.
- A typed screenplay view: `Document::screenplay()` gives the title page, the scenes and their elements, including
  dialogue, parentheticals and dual dialogue.
- Diagnostics: `Document::diagnostics()` reports the 22 codes of `SPEC.md` section 7 without changing the tree.
- A writer: `Document::write` gives the source back byte for byte, and `canonical` writes a view built in memory as
  Fountain that parses back to the same view, except for the shapes listed in `SPEC.md` section 10.3.
- Targeted edits: `Document::with_replaced` and the named edits `with_scene_number`, `with_synopsis`, `with_note` and
  `with_cue_renamed` (and `with_locked_scene_number` with the `locked-scene-numbers` feature), which return an
  `EditError` instead of an edit that would not read as intended.
- Hashes behind the `hash` feature: scheme 2 hashes of elements, scenes, the document, the title page and source spans,
  and the importer-compatible scheme 1 hash of a scene (`Scene::hash_v1`).
- Four Cargo features, all off by default: `locked-scene-numbers`, `shot`, `serde` and `hash`.
- Usage examples in the README, compiled and run by `cargo test`, and examples in the API documentation.
- Minimum supported Rust version 1.85, declared in `Cargo.toml`.

### Deferred

- A WASM build for a browser playground, until after 0.1.

[Unreleased]: https://github.com/twopopfilm/fountain-syntax/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/twopopfilm/fountain-syntax/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/twopopfilm/fountain-syntax/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/twopopfilm/fountain-syntax/releases/tag/v0.1.0
