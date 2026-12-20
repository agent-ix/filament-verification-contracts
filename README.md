# filament-verification-contracts

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)
[![Filament](https://img.shields.io/badge/Filament-Specification%20Language-1F6FEB)](https://github.com/agent-ix/filament-spec-language)

filament-verification-contracts is a Rust crate and set of JSON Schemas that
define the five public verification contracts (technique definitions, tool
capabilities, selection policies, verification plans and technique results).
It also provides their stable error codes, RFC 8785 canonical JSON with a
digest built on it, and a JSON reader with fixed limits on size, nesting and
array length.

Other Filament repositories use it as the single definition of what a verification
record looks like, what counts as the same record, and how much input is
accepted. Its functions are total and do no I/O, so a bad input returns an
error code and does not panic.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.svg">
  <img alt="filament-verification-contracts defines E02 and the operation catalog. It provides bounded JSON intake, RFC 8785 identity and shared-reference validation from the public filament-specification schema. Verification re-exports the contracts, Protocol uses them directly and Contract IR reads the catalog." src="docs/images/hero-light.svg">
</picture>

> **Status:** Public prerelease distributed through Git. The 0.3 release
> requires Specification's current shared-reference shape at the E02
> boundary. See the [migration and fixture dispositions](contracts/README.md).

## Overview

Reading JSON, checking it against a contract, and comparing records by identity
are three separate steps, and each one fails with a stable code.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/intake-dark.svg">
  <img alt="JSON bytes pass parse_bounded_json, which refuses documents over 16 MiB, nesting over 128 levels or arrays over 100,000 items, then validate_contract checks the schema and returns one of five typed contracts; any failure is a stable error code. Separately, jcs_canonicalize turns a value into RFC 8785 bytes and jcs_sha256 into a sha256-jcs digest." src="docs/images/intake-light.svg">
</picture>

## Example

These calls come from `tests/integration.rs`, which the test suite runs. Two
objects with the same fields in a different order are the same record, and
their digest is the same:

```rust
use filament_verification_contracts::{jcs_equal, jcs_sha256};
use serde_json::json;

let left = json!({"b": 1, "a": 2});
let right = json!({"a": 2, "b": 1});
assert!(jcs_equal(&left, &right).expect("both values are in the JCS domain"));

let digest = jcs_sha256(&json!({"kind": "example"})).expect("value canonicalizes");
assert!(digest.starts_with("sha256-jcs:"));
```

An unknown contract kind is refused with a code a caller can match on. `minimal_tool_capability()` is the small valid
`ToolCapability` record defined at the top of the test file:

```rust
let mut value = minimal_tool_capability();
value["kind"] = json!("NotAContract");
let error = validate_contract(value).expect_err("unknown kind must be rejected");
assert_eq!(error.code(), VerificationErrorCode::SchemaViolation);
```

A document over the limits is refused before it is processed
(`oversized_json_document_is_rejected` in the same file):

```rust
use filament_verification_contracts::{MAX_JSON_BYTES, VerificationErrorCode, parse_bounded_json};

let oversized = vec![b'a'; MAX_JSON_BYTES + 1];
let error = parse_bounded_json(&oversized).expect_err("oversized input must be rejected");
assert_eq!(error.code(), VerificationErrorCode::JsonDocumentTooLarge);
```

The unmodified record validates into `PublicContract::ToolCapability`
(`valid_tool_capability_round_trips_through_validate_contract`).

## Canonicalization inputs

The `jcs_canonicalize`, `jcs_equal`, and `jcs_sha256` helpers accept
`filament_canonical::Encode + ?Sized`. This replaces the earlier `Serialize`
bound. Existing `serde_json::Value` callers use the authoritative iterative
Value encoder. Fixed-depth DTOs derive `filament_canonical::FixedShape`; generic
wrappers require `Encode`. Recursive values need an explicit-stack `Encode`
implementation, with no blanket `FixedShape` wrapper or JSON conversion. This
crate does not re-export filament-canonical: a caller that derives `FixedShape` or
implements `Encode` needs its own direct filament-canonical dependency.

The helpers delegate to the authoritative encoder and return
`canonicalization_failed` for its refusals. This corrects duplicate-name
retention, nested nonfinite numbers becoming null, integer values beyond
magnitude 2^53 being rounded, and integer member names being rounded.
Bool, float, and Option member names now refuse; char, unit-variant, and
newtype names follow the authoritative mapping. The content identity remains
`sha256-jcs:` plus SHA-256 of canonical bytes alone. Ingestion limits remain
separate. See the [input and migration contract](spec/functional/FR-001-authoritative-jcs-encode-contract.md)
and [depth safety requirement](spec/non-functional/NFR-001-jcs-depth-safety.md).

## Reference

### Public API

| Item | What it does |
| --- | --- |
| `parse_bounded_json(bytes)` | Parse one JSON document, refusing it past the size, depth and array limits. |
| `validate_resource_envelope(value)` | Check the depth and array limits on a value already parsed, with an iterative walk. |
| `validate_contract(value)` | Validate against the draft 2020-12 schema and decode into `PublicContract`, one of the five contracts. |
| `validate_schema_definition(name, value)` | Validate against one named definition in the same schema; an unknown name is `unknown_schema_definition`. |
| `validate_plan_value(value)`, `validate_plan_graph(plan)` | Check a verification plan: duplicate ids, missing dependencies and cycles. |
| `jcs_canonicalize(value)` | The RFC 8785 bytes of any `filament_canonical::Encode` value. |
| `jcs_equal(left, right)` | Whether two values have the same canonical bytes. |
| `jcs_sha256(value)` | `sha256-jcs:` followed by the SHA-256 of the canonical bytes. |
| `contract_version()`, `input_kinds()` | The schema's version string (`filament-verification/e02-draft-2`) and its five input kinds: state, relational, trace, fault, manual. |
| `VerificationErrorCode`, `VerificationError` | Stable snake_case codes (`as_str`, `from_code`, `all`) plus optional key/value context. |
| `wire` | Rust types generated from the schema at build time. |
| `E02_SCHEMA_BYTES` | The exact authored E02 JSON Schema bytes used by the validator. |
| `shared_reference` | `validate_shared_reference_v2` and the generated `wire_v2` Rust types for the current Specification schema. |
| `operation_catalog` | The checked-operation catalog bytes, version and SHA-256. |

### Limits

| Constant | Value | Error when exceeded |
| --- | --- | --- |
| `MAX_JSON_BYTES` | 16 MiB | `json_document_too_large` |
| `MAX_JSON_DEPTH` | 128 nested arrays and objects | `json_nesting_too_deep` |
| `MAX_ARRAY_ITEMS` | 100,000 per array | `json_array_too_large` |

### Data files

| File | What it is |
| --- | --- |
| `contracts/e02-draft-2.schema.json` | The authoritative definition of the five public contracts. The build generates the `wire` types from it and `validate_contract` compiles it at runtime. |
| `contracts/checked-operation-catalog-v1.json` | The closed `filament.checked-operation-catalog/v1` vocabulary of checked operations, operand families, result forms and constraints. This crate is its only home. |

The catalog is published as raw bytes. The reader that decides what the catalog
admits lives in `filament-contract-ir`, so a second parse here would define the
vocabulary twice. See
[`contracts/README.md`](contracts/README.md) for current shared-reference
access and the schema definitions that `filament-verification` uses.

## The Filament ecosystem

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/ecosystem-dark.svg">
  <img alt="The Filament repositories. The main chain runs from the standard, filament-specification, to the compiler, filament-spec-language, then filament-contract-ir, filament-contract-codegen and filament-contract-runtime. filament-spec-language also feeds filament-protocol, and filament-contract-ir feeds filament-analyze. filament-observation feeds filament-protocol and filament-mltl. Above the chain, filament-driver runs it, filament-integration tests it and filament-verification plans verification. Below it, shared libraries used throughout: filament-eval, filament-exact, filament-semantic-value, filament-walk, filament-canonical and filament-verification-contracts." src="docs/images/ecosystem-light.svg">
</picture>

Its Filament dependencies are the authoritative JCS encoder
[filament-canonical](https://github.com/agent-ix/filament-canonical) and the
public shared-reference schema provider
[filament-specification](https://github.com/agent-ix/filament-specification). The
`filament-verification` depends on it and re-exports it, `filament-protocol`
depends on it directly,
[filament-contract-ir](https://github.com/agent-ix/filament-contract-ir) reads the
operation catalog from it, and
[filament-contract-codegen](https://github.com/agent-ix/filament-contract-codegen)
and filament-specification depend on it too.

## Building and testing

The toolchain is pinned in `rust-toolchain.toml` (Rust 1.100.0, edition 2024).

```bash
make test        # cargo test
make ci          # fmt-check, clippy -D warnings, tests, cargo-deny, unsafe-comment audit, docs
```

The tests are `tests/integration.rs` (contracts, limits, JCS, error codes) and
`tests/shared_reference.rs` (provider-derived shared-reference and E02 routes).

## Contributing

Every contribution needs a signed Contributor License Agreement; the CLA bot
walks you through it on your first pull request. See
[CONTRIBUTING.md](CONTRIBUTING.md) and [CLA.md](CLA.md), or ask on
[Discord](https://discord.gg/k8DVhuYBR2).

## License

Licensed under the GNU Affero General Public License, version 3 or later
([LICENSE](LICENSE)).
