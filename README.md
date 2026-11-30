# YESH AI

An independent, local-first cybersecurity research project written primarily in Rust.

## Current status

This repository is an initial foundation, **not a finished or trained AI model**.

Included now:
- Rust Cargo workspace.
- Read-only local source-file inspection.
- Starter checks for possible exposed secrets and disabled TLS verification.
- A separate model-core crate reserved for an independently developed model.
- No mandatory external AI API and no network scanning or exploitation.

## Build

Install a stable Rust toolchain, then run:

```sh
cargo test
cargo build --release
```

Run:

```sh
cargo run -- inspect-file ./path/to/source.txt
```

## Safety

Use security capabilities only on systems and code you own or are explicitly authorized to assess. The starter performs local, read-only file inspection.

## Long-term preservation

No software can be guaranteed accessible for ten million years. Preserve source code, build instructions, model specifications, datasets where legally redistributable, checksums, and multiple independent archival copies. Periodically migrate storage media and document toolchain versions.

## Roadmap

1. Expand deterministic static-analysis rules with tests.
2. Add parsers for supported source languages.
3. Add safe, explicitly scoped assessment modules.
4. Specify tokenizer, tensor formats, and model architecture.
5. Build training and inference from source; publish dataset provenance.
6. Add reproducible builds, signed releases, and archival mirrors.

## License

Dual-licensed under MIT OR Apache-2.0.
