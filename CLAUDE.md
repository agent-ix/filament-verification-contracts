# filament-verification-contracts

Public E02 verification contracts, Specification-derived shared-reference validation, RFC 8785 canonicalization, and bounded JSON ingestion.

## Hash / digest / pin antipattern: present, slated for removal

This repository still contains hashes, digests, SHAs, pins, checksum catalogs and
records that track files, versions or tools. That is an antipattern and it is slated
for removal. Do not introduce any new use of it. When you touch code or specs that
contain one, remove it as part of the change. Package versions
live in Cargo.toml / package.json and their lockfiles only; reports name the app
version they ran.

## Commands

```bash
make fmt            # format with rustfmt
make fmt-check      # verify formatting (CI gate)
make lint           # clippy with -D warnings
make test           # cargo test
make build          # release build
make clean          # cargo clean
make deny           # cargo deny check licenses
make ci             # fmt-check + lint + test + deny + docs
```

## Safety scaffolding

Backported from `agent-ix/ecaz`:

- `clippy.toml` caps cognitive complexity / arg count
- `deny.toml` allow-lists licenses and denies unknown registries/git sources
- Workspace Clippy `undocumented_unsafe_blocks` checks safety comments. The crate also forbids unsafe code at compile time.
- `rustfmt.toml` uses 100-char width and `StdExternalCrate` import grouping. CI fails on drift.
- `rust-toolchain.toml` pins to Rust 1.100.0 + rustfmt + clippy.

## Layout

```
src/lib.rs               # crate root
src/shared_reference.rs  # current Specification-derived wire types and validator
src/operation_catalog.rs # home of filament.checked-operation-catalog/v1: the catalog bytes
tests/integration.rs     # end-to-end tests (E02 boundary)
tests/shared_reference.rs # current shared-reference and E02 provider qualification
contracts/                # E02 schema and checked operation catalog
fixtures/                # E02 result metadata
benches/                 # criterion benchmarks (opt-in; add criterion to dev-deps)
spec/                    # requirements artifacts (from /spec-create-spec)
scripts/                 # local tooling
```
