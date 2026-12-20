# Public contract packet

`e02-draft-2.schema.json` is the authoritative definition of the five E02
public contracts (`TechniqueDefinition`, `ToolCapability`, `SelectionPolicy`,
`VerificationPlan`, `TechniqueResult`). Its artifact envelopes resolve
`urn:ix:shared-reference:2-draft#/$defs/ArtifactRef` through the public
Specification package. The Rust build and offline validator consume the
same published shared-reference bytes. `E02_SCHEMA_BYTES` exposes the exact
authored E02 bytes for consumers that bind E02 evidence.

The same schema file also owns a number of `$defs` used only internally by
`filament-verification` (for example `QualificationProfile`,
`QualificationCorpusManifest`, `QualificationOracleManifest`,
`QualificationTechniqueManifest`, and the `Vp04*` measurement and report
records). Those are not additional public E02 root contracts; `filament-verification`
reaches them through this crate's `validate_schema_definition`, which looks up
a named definition in this same schema document. This crate does not
interpret or depend on their internal semantics — it only owns the schema file
and the generic by-name validator.

## Shared-reference migration

The 0.3 release accepts the current `ix.shared-reference/2-draft` envelope
and eight-field `ix.artifact-ref/3-draft` value. Current artifacts require
`language`, `semanticProfile` and `requiredFeatures`. A nullable field
must be present even when its value is null, and an empty feature set is an
explicit array. The selectors are the same as in earlier releases, so
historical five-member, revision-bearing and digest-bearing values now
receive structural refusals. Regenerate persisted E02 records from their
original producer inputs.

The standalone Rust types and validator remain at
`shared_reference::wire_v2` and `shared_reference::validate_shared_reference_v2`.
The draft-1 wire module and validator, both local schema copies, and all
fourteen fixture constants were removed. Read the current schema directly
with `filament_specification::published_file("proposals/shared-reference-2-draft/schema.json")`.
Verification owns duplicate-key detection, selected registries, semantic
projection and evidence binding. Its strict reader reports a mismatched
selected role as `wrong_artifact_role` using the shared Contracts error
vocabulary. An exact-role E02 schema failure reports `schema_violation`.

The provider publishes the eleven remaining fixture files under
`proposals/shared-reference-2-draft/fixtures/`.

- `fault-model.json`, `observation.json`, `oracle.json`, `profile.json`,
  `review-procedure.json` and `trace.json` remain historical payloads.
  `raw-duplicate.json` supplies the strict raw-intake refusal case.
- `adverse.json`, `review-disposition.json`, `roles.json` and
  `semantic.json` record earlier wire cases. Use current producer output
  for positive qualification and for live report and disposition coverage.
- Specification retired `canonical-vectors.json`, `core.json` and
  `core.schema.json`. The reference canonical-identity and synthetic core
  assertions retire with them. Verification's current VP04 report schema
  and producer route supply report evidence.

## Operation catalog

`checked-operation-catalog-v1.json` is the closed
`filament.checked-operation-catalog/v1` operation vocabulary, with each operation's
operand families, result forms, law roles, modes, member kinds and
cross-operand constraints, plus the ten closed vocabularies they are drawn from.
This crate is its **home**, not a snapshot of one kept elsewhere: these bytes have
exactly one copy in the ecosystem, and consumers — `filament-contract-ir`'s
CheckedPackage V2 reader first among them — read it from here by dependency.
`src/operation_catalog.rs` publishes the bytes, the version identity and a SHA-256
over the raw file, and deliberately publishes nothing parsed: the reader that
decides what the catalog admits lives in `filament-contract-ir`, and a second parse
here would be a second definition of one closed vocabulary.

`cargo test` exercises `validate_contract`, `parse_bounded_json`,
`validate_resource_envelope`, RFC 8785 JCS canonicalization, and the
shared-reference schema validation directly.
