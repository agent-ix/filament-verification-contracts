---
id: IT-001
title: "Qualify Specification schema consumption in Contracts"
type: IT
relationships:
  - target: ix://agent-ix/filament-verification-contracts/FR-002
    type: verifies
---
# IT-001: Qualify Specification schema consumption in Contracts

## Objective

Verify that Contracts generates and validates from the same public schema
across its standalone and E02 routes.

## Target Integration

The published Specification data dependency, both Rust code-generation
routes, and the Contracts offline schema registry.

## Preconditions

The locked test build resolves the provider release. Validation uses local
inputs after dependency resolution.

## Inputs

The published schema, current artifact and semantic envelopes with explicit
null metadata and an empty feature set, and populated public E02 roots and
named definitions that Verification consumes. Historical controls include
same-selector five-member, revision-bearing and digest-bearing shapes and
the four draft-1 envelope forms. Role controls substitute a different
nonempty role at an exact-role E02 position.

## Test Procedure

1. Resolve the locked package graph and compare the schema input bytes of
   both generators and the offline registry with the exact bytes returned
   by the provider.
   - IT-001-SC-01: All three schema inputs equal the provider bytes. The
     build and runtime edges resolve to the same provider package identity.
2. Run standalone structural validation on current artifact and semantic
   envelopes, and omit each required nullable member individually at the
   artifact and outer semantic positions. Test each historical five-member,
   revision-bearing and digest-bearing artifact shape under the current
   selectors, including when nested in a semantic envelope. Test the
   draft-1 artifact, semantic, source-map and migration envelopes separately.
   - IT-001-SC-02: The current envelopes with explicit nulls pass. Each
     omission and every historical control receives a structural refusal.
3. Run generated Rust round trips for standalone ArtifactRef and SemanticRef,
   then independently for the E02 shared artifact-envelope type. Omit each
   required nullable member individually from the standalone artifact,
   nested artifact and outer semantic metadata, and from the E02 artifact
   metadata.
   - IT-001-SC-03: Each generated type emits explicit nulls for the required
     nullable fields and an explicit empty feature array. Each omitted
     required nullable field refuses when decoding the corresponding type.
4. Run the public offline E02 validator on populated input and result roots
   and validate the named definitions used by Verification. Use valid
   artifact envelopes with explicit nulls, then omit each required nullable
   artifact field individually and substitute each former artifact shape
   under the current selectors. Test a semantic envelope at an E02 artifact
   position and substitute a different nonempty role at an exact-role site.
   - IT-001-SC-04: The current populated roots and definitions pass. Each
     omission, former shape and semantic-envelope substitution refuses. The
     role substitution passes base ArtifactRef structure and fails at the
     exact-role site.

## Expected Results

Complete qualification records the exact schema source and observed
admissions and refusals for all four success criteria.
