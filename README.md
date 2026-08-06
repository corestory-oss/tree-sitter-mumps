# tree-sitter-mumps (CoreStory patched snapshot)

MUMPS (M) grammar for [tree-sitter](https://github.com/tree-sitter/tree-sitter).

**This is a patched snapshot of [`janus-llm/tree-sitter-mumps`](https://github.com/janus-llm/tree-sitter-mumps), not a new grammar.**
It exists so [plot](https://github.com/CoreStory-Frontier/plot) can consume the grammar from Rust at all.
Upstream is Apache-2.0, MITRE Corporation, public release case 23-4084, last updated 2024-05-10.

## Why the snapshot exists

The upstream grammar itself is fine — `grammar.js`, `src/parser.c` and `src/scanner.c` are carried here **unmodified**.
Its *Rust binding* could not link, for three independent reasons:

1. **The external scanner was never compiled.** `bindings/rust/build.rs` shipped with the scanner block commented out, but `src/parser.c` references `tree_sitter_mumps_external_scanner_create/destroy/scan/serialize/deserialize`, and `grammar.js` declares four external tokens. Undefined symbols at link time.
2. **The binding declared the wrong symbol.** `bindings/rust/lib.rs` declared `extern fn tree_sitter_quick_check()` — unrenamed boilerplate from another grammar. `parser.c` exports `tree_sitter_mumps`.
3. **It targeted an obsolete tree-sitter.** `tree-sitter = "~0.20.10"` with the old `fn …() -> Language` binding shape, incompatible with tree-sitter 0.25+.

Also corrected: `Cargo.toml` claimed `license = "MIT"` while the repository's `LICENSE` is Apache-2.0, and pointed `repository` at `github.com/tree-sitter/tree-sitter-mumps`, which does not exist.

## What is *not* fixed here

The grammar has a known non-terminating parse — roughly 20–25 files in the 36,070-routine VistA corpus.
Reduced to three lines:

```
A1 W 1
 D READ G END:$D(X)
A11 W 2
```

It needs four conditions at once (a preceding label; an indented `DO` taking a bare local label; a same-line `GOTO` whose postconditional is a function call; a following label), and is a grammar ambiguity amplified by the external scanner's zero-width `INDENT`/`DEDENT` tokens.
Consumers must bound their parses. plot does so with a progress-callback budget.

`src/scanner.c`'s `deserialize` also ignores its `length` argument and `sscanf`s whatever the buffer holds. Real bug, carried unfixed — it is not the cause of the hang above.

## Provenance

Upstream source at `janus-llm/tree-sitter-mumps@main` (2024-05-10), committed here as a single clean snapshot with no inherited history — the same posture as `CoreStory-Frontier/arborium-cobol`.
`LICENSE` is carried forward verbatim.

Retire this repository if upstream revives and accepts the binding fix.
