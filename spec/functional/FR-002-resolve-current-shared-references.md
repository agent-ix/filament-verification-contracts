---
id: FR-002
title: "Resolve the current shared-reference schema from Specification"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-014
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-493
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-494
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-660
    type: depends_on
  - target: ix://agent-ix/filament-verification/FR-016
    type: traces_to
  - target: ix://agent-ix/filament-verification/FR-024
    type: traces_to
---
# FR-002: Resolve the current shared-reference schema from Specification

## Description

When Contracts generates or validates a shared reference, it SHALL resolve
the current structural schema from the public Specification package.

## Inputs

The released `filament-specification-qualification` package exposes
`proposals/shared-reference-2-draft/schema.json` via `published_file`.
Contracts also reads its authored E02 schema and receives decoded values for
standalone, E02 root or named E02 definition validation.

## Outputs

Schema-derived current shared-reference and E02 Rust types. Structural
validation returns success or a typed refusal with validation detail. The
public Rust interface exposes the authored E02 schema bytes and the stable
strict-reader role refusal code.

## Behavior

- Contracts SHALL resolve the provider's exact schema bytes through the same
  Cargo source for generation and runtime validation. Missing or invalid
  provider bytes fail the dependent operation.
- Contracts SHALL resolve the E02 external reference
  `urn:ix:shared-reference:2-draft#/$defs/ArtifactRef` using that schema.
  Runtime resolution uses the local registry. E02 retains its five public
  roots under the `filament-verification/e02-draft-2` selector.
- Standalone validation SHALL admit only `ix.shared-reference/2-draft`
  artifact and semantic envelopes. The E02 shared-artifact boundary SHALL
  select the artifact kind of envelope. Both use the eight-member
  `ix.artifact-ref/3-draft` value object from Specification.
- The base value's `kind` is any nonempty string. When an E02 definition
  selects an artifact role, its validator SHALL require that exact role.
- When generated types encode an ArtifactRef or SemanticRef, they SHALL
  emit explicit null for a required nullable member whose value is null.
  Generated decoding SHALL reject omitted required nullable members. An
  empty feature set serializes as an explicit empty array.
- Structural validation acts on decoded values. The downstream strict
  reader owns raw duplicate detection before dispatch, supported registries,
  semantic projection and reference-to-artifact binding.
- Contracts SHALL export the exact authored E02 schema bytes used by its
  root and named-definition validators. Verification uses these bytes for
  its Engineering Assurance response binding.
- Contracts SHALL provide the stable `wrong_artifact_role` error code for
  Verification's strict reader to report a mismatch with its selected role.
- The current release ships one generated shared-reference version and
  one standalone validator. The former schema files, fixture snapshot
  and fixture constants retire from Contracts. Consumers obtain fixture
  data from the defining package.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-002-AC-1 | Standalone code generation, E02 code generation and the offline registry consume bytes equal to the exact provider schema. The build and runtime dependencies resolve to the same provider package identity. | Test |
| FR-002-AC-2 | The standalone ArtifactRef and SemanticRef types and E02 artifact-envelope type round trip explicit null language, null profile and an empty feature array. Each generated type rejects omission of each required nullable member at its own reference positions. The public E02 validator also rejects each omission in populated roots. | Test |
| FR-002-AC-3 | Populated E02 roots and named definitions validate through the offline registry. A substituted nonempty role passes the base ArtifactRef shape and is refused at an E02 use site selecting a distinct role. | Test |
| FR-002-AC-4 | Former current-selector five-member, revision-bearing or digest-bearing references refuse in standalone and E02 structural validation. Draft-1 envelope forms refuse at the standalone boundary. | Test |
| FR-002-AC-5 | Inspection of the source diff and released package confirms removal of the shared-reference schema copies and former fixture packet. Inspection of the public API confirms removal of the draft-1 Rust surface and former fixture exports and identifies the current access paths. | Inspection |
| FR-002-AC-6 | The public E02 byte export equals the exact authored E02 schema consumed by the root and named-definition validators. | Test |
| FR-002-AC-7 | The shared error vocabulary enumerates `WrongArtifactRole` and round trips it with the literal wire code `wrong_artifact_role`. | Test |

## Dependencies

- Specification owns [reader selection](ix://agent-ix/filament-specification/FR-014), [ArtifactRef](ix://agent-ix/filament-specification/FR-493), [SemanticRef](ix://agent-ix/filament-specification/FR-494) and [byte publication](ix://agent-ix/filament-specification/FR-660).
- [IT-001](../integration/IT-001-qualify-provider-schema-consumption.md) checks both generated paths and runtime validation.
- The E02 export supports Verification's exact execution binding in FR-024-AC-3. [Verification FR-024](ix://agent-ix/filament-verification/FR-024)
- The shared error code supports Verification's strict role check in FR-016-AC-5. [Verification FR-016](ix://agent-ix/filament-verification/FR-016)
