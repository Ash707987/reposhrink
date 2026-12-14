# RepoShrink

Build a token-budgeted source map from Rust, Python, JavaScript and TypeScript with Tree-sitter.

[![Build and test](https://github.com/Ash707987/reposhrink/actions/workflows/build.yml/badge.svg)](https://github.com/Ash707987/reposhrink/actions/workflows/build.yml)

## Quick start

Requires stable Rust and a C compiler for Tree-sitter for source installation. [Prebuilt binaries](https://github.com/Ash707987/reposhrink/releases) are produced on version tags.

```sh
cargo install --locked --git https://github.com/Ash707987/reposhrink
reposhrink . --budget 4000 --focus src --cache .shrink.json
```

Give a coding assistant the shape of a repository before sharing entire files. Each output line contains a path, line number and declaration. Use --graph imports.json to export file relationships and --focus substring to promote matching paths.

## How ranking works

1. Walk non-hidden source files up to 2 MB. Honor ignore rules and skip build, dist, vendor, node_modules and target.
2. Parse py, rs, ts, tsx, js, jsx and mjs with Tree-sitter. Reuse matching SHA-256 outlines from an optional cache.
3. Match import words to file stems. Sort by focus, incoming references and path.
4. Pack complete declaration lines under the cl100k_base budget and verify the final count. Long lines may be omitted.

On a two-file Rust fixture with a 120-token ceiling, the output used 115 tokens. The second scan reuses unchanged outlines. File hashes still require reading the source.

## Boundaries

The graph is heuristic. Duplicate file stems, aliases, dynamic imports and TS re-exports may be ambiguous. This is a declaration map, not complete source or a compiler dependency graph. cl100k is a specific tokenizer, so leave headroom for other models. Inspect output for sensitive names and values. Cache and graph paths are overwritten. Choose dedicated files.

## Install a release

Download the executable for your operating system and architecture together with SHA256SUMS.txt from the same release. Compare the file digest with its entry before running. Linux and macOS users can run `shasum -a 256 FILE`, then `chmod +x FILE`. On Windows, use `Get-FileHash FILE -Algorithm SHA256` in PowerShell. Rename the verified executable to `reposhrink` (keep .exe on Windows) and put it on your PATH.

## Development

Run `cargo test --locked --release` from the repository root. Open [docs/index.html](docs/index.html) locally for a visual quick start.
