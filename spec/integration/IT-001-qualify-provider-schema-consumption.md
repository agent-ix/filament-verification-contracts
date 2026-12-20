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

1. Resolve the locked package graph and inspect both code-generation routes.
   - IT-001-SC-01: Both build paths use provider bytes and the runtime edge
     resolves to the same provider package identity.
2. Validate populated E02 roots and named definitions through their public
   entry points using the offline registry.
   - IT-001-SC-02: The registry returns the expected admissions and refusals.
     A nonempty role substitution passes base structure and fails the
     selected role. An omitted required nullable member fails validation.
3. Round trip explicit-null and empty-feature examples through both generated
   Rust routes. Omit each required nullable member individually, including
   inner ArtifactRef and outer SemanticRef metadata.
   - IT-001-SC-03: Both generated routes preserve explicit null and an empty
     feature array. Generated decoding rejects omission in both routes.

## Expected Results

The generated paths and the offline validator use the same authored schema.
All three success criteria have observed evidence.
