---
type: master-requirements
name: filament-verification-contracts
org: agent-ix
component_type: rust-lib
implementation_language: rust
relationships:
  - target: ix://agent-ix/filament-canonical
    type: uses
  - target: ix://agent-ix/filament-specification
    type: uses
---
# Master Requirements Specification

## Purpose

This specification defines the public canonicalization interface and the
structural boundary for current shared references and E02.

## Scope

### In Scope

The public canonical bytes, equality, digest, refusal, and input-type contract
of `jcs_canonicalize`, `jcs_equal`, and `jcs_sha256`; consumer migration from
Serialize-only inputs; preservation of the authoritative depth discipline.
Schema generation and structural validation for current shared references,
including their use in E02.

### Out of Scope

Canonical encoders, JSON ingestion limits, operation catalog content and
canonical preimages follow their owning contracts. Specification owns the
shared-reference schema and fixture data. Verification owns strict raw
intake and evidence binding.

## System Overview

QVC delegates canonicalization to filament-canonical. Its `Encode` sources are
genuine fixed-depth serde types, iterative `Document`/`NodeRef`, iterative
`serde_json::Value`, and consumer-owned explicit-stack event sources.
Arbitrary `Serialize` alone provides no bound on caller-controlled recursive
traversal; an iterative writer does not make that traversal iterative.

Specification publishes the current shared-reference schema. Contracts
consumes its bytes during Rust generation and offline runtime validation.
E02 resolves the shared ArtifactRef through that same schema.

## Requirements Architecture

| Artifact | Responsibility |
| --- | --- |
| [FR-001](functional/FR-001-authoritative-jcs-encode-contract.md) | Public narrowed input contract, observable bytes/refusals, migration, and worked vectors |
| [FR-002](functional/FR-002-resolve-current-shared-references.md) | Shared-reference schema consumption and E02 integration |
| [NFR-001](non-functional/NFR-001-jcs-depth-safety.md) | Native-stack discipline and independent depth verification |
| [IT-001](integration/IT-001-qualify-provider-schema-consumption.md) | Provider bytes, offline validation and generated round trips |

These files specify this slice only; they do not claim to backfill the entire
existing QVC library. Test coverage is derived from criterion trace tags,
never from a manually maintained matrix.

## Compatibility Decision

The proposed signatures require `Encode` instead of `Serialize`. This is a
source break for any Serialize-only downstream struct, custom serializer, or
generic function bounded only by Serialize. Existing callers with `Value`
remain admissible through filament-canonical's Value feature. A fixed-depth
struct needs a genuine `FixedShape` derivation; a value containing recursive
data needs iterative `Encode`. A generic caller must require `Encode` or
make an explicit typed conversion that preserves its input semantics.

This route deliberately corrects old encoder behaviors: repeated map names
kept the first member, numeric integer values beyond magnitude 2^53 were cast
to doubles, and large integer member names were rounded instead of emitted
as exact decimal text. Top-level nonfinite refusal is preserved; nested
nonfinite values that previously became null now refuse. Bool and finite
float member names previously accepted as text now refuse under the
authoritative serde mapping. Option::Some member names previously delegated
to their inner string or integer names now refuse; None member names retain
their existing refusal. These are runtime changes even for genuine
FixedShape maps. Large integer member names remain admissible;
the numeric-value magnitude check does not apply to names.
No compatibility encoder, fallback, lossy JSON conversion, or fake
`FixedShape` is part of the migration. Independent spec review precedes
code; source compatibility and changed refusal behavior must be assessed
against the concrete migration obligations in FR-001.

## Verification Strategy

FR-001 defines prospective independent literal byte/refusal oracles and
consumer compilation checks. NFR-001 defines small-stack depth checks. Test
implementation and runtime evidence follow review; this source-only proposal
contains neither production code nor an assertion that those checks passed.

## References

- [QSL-693](https://linear.app/agent-ix/issue/QSL-693)
- [IR-566](https://linear.app/agent-ix/issue/IR-566)
- [filament-canonical public API](https://github.com/agent-ix/filament-canonical/blob/main/src/lib.rs)
- [FixedShape contract](https://github.com/agent-ix/filament-canonical/blob/main/src/shape.rs)
- [FSL depth capabilities](ix://agent-ix/filament-spec-language/FR-259)
- [FSL depth architecture](ix://agent-ix/filament-spec-language/ADR-030)
