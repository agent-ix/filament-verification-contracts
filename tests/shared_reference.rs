// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Qualification of the authored schema through the standalone and E02 routes.

use filament_verification_contracts::shared_reference::{validate_shared_reference_v2, wire_v2};
use filament_verification_contracts::{
    E02_SCHEMA_BYTES, VerificationErrorCode, jcs_canonicalize, validate_contract,
    validate_schema_definition, wire,
};
use ix_trace_rs::trace;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

mod common;
use common::{artifact_envelope, minimal_technique_result};

const NULLABLE_FIELDS: [&str; 2] = ["language", "semanticProfile"];

fn semantic_envelope(artifact: Value) -> Value {
    json!({
        "wireVersion": "ix.shared-reference/2-draft",
        "kind": "semantic",
        "value": {
            "artifact": artifact,
            "language": null,
            "semanticProfile": null,
            "requiredFeatures": []
        }
    })
}

fn former_artifact_shapes() -> [(&'static str, Value); 3] {
    let mut five_fields = artifact_envelope("source")["value"].clone();
    for field in ["language", "semanticProfile", "requiredFeatures"] {
        five_fields.as_object_mut().unwrap().remove(field).unwrap();
    }
    let mut revision = artifact_envelope("source")["value"].clone();
    revision["revision"] = json!({"namespace": "ix.test", "value": "1"});
    let mut digest = artifact_envelope("source")["value"].clone();
    digest["digest"] = json!(format!("sha256:{}", "0".repeat(64)));
    [
        ("five fields", five_fields),
        ("revision", revision),
        ("digest", digest),
    ]
}

fn draft_one_controls() -> [Value; 4] {
    let mut artifact = former_artifact_shapes()[0].1.clone();
    artifact["refVersion"] = json!("ix.artifact-ref/2-draft");
    artifact["digest"] = json!(format!("sha256:{}", "0".repeat(64)));
    let mut semantic = semantic_envelope(artifact.clone())["value"].clone();
    semantic["canonicalIdentity"] = Value::Null;
    let span = json!({"startByte": 0, "endByte": 1});
    let source_map = json!({
        "mapVersion": "ix.source-map/1-draft",
        "original": artifact, "body": artifact, "region": span,
        "layout": {"stripIndentation": false, "normalizeCrLf": false, "dropFinalNewline": false},
        "segments": [{"original": span, "body": span}]
    });
    let mut mapping = artifact.clone();
    mapping["kind"] = json!("binding");
    let migration = json!({
        "migrationVersion": "ix.byte-reference-migration/1-draft",
        "old": artifact, "new": artifact, "mapping": mapping,
        "preservedAspects": ["byte-artifact"], "reason": "historical control"
    });
    [("artifact", artifact), ("semantic", semantic), ("source-map", source_map), ("migration", migration)]
        .map(|(kind, value)| json!({"wireVersion": "ix.shared-reference/1-draft", "kind": kind, "value": value}))
}

fn remove_member(value: &mut Value, object: &str, member: &str) {
    value
        .pointer_mut(object)
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove(member)
        .unwrap();
}

fn assert_standalone_refused(value: &Value, context: &str) {
    let error = validate_shared_reference_v2(value).expect_err(context);
    assert_eq!(
        error.code(),
        VerificationErrorCode::InvalidWire,
        "{context}"
    );
}

#[trace("FR-002-AC-2")]
#[test]
fn standalone_validation_distinguishes_each_required_null_from_omission() {
    let artifact = artifact_envelope("source");
    let semantic = semantic_envelope(artifact["value"].clone());
    for (envelope, positions) in [
        (&artifact, &["/value"][..]),
        (&semantic, &["/value", "/value/artifact"][..]),
    ] {
        validate_shared_reference_v2(envelope).expect("explicit null and empty features");
        for position in positions {
            for field in NULLABLE_FIELDS {
                let mut omitted = envelope.clone();
                remove_member(&mut omitted, position, field);
                assert_standalone_refused(&omitted, &format!("omitted {position}/{field}"));
            }
        }
    }
}

#[trace("FR-002-AC-4")]
#[test]
fn standalone_validator_refuses_historical_shapes_and_draft_one_kinds() {
    for (label, shape) in former_artifact_shapes() {
        let mut envelope = artifact_envelope("source");
        envelope["value"] = shape.clone();
        assert_standalone_refused(&envelope, label);
        assert_standalone_refused(&semantic_envelope(shape), label);
    }
    for envelope in draft_one_controls() {
        assert_standalone_refused(&envelope, envelope["kind"].as_str().unwrap());
    }

    let fixture = filament_specification::published_file(
        "proposals/shared-reference-2-draft/fixtures/semantic.json",
    )
    .expect("historical semantic fixture");
    let semantic = serde_json::from_slice(fixture).expect("historical semantic JSON");
    assert_standalone_refused(&semantic, "historical semantic fixture");
    let fixture = filament_specification::published_file(
        "proposals/shared-reference-2-draft/fixtures/roles.json",
    )
    .expect("historical roles fixture");
    let roles: Vec<Value> = serde_json::from_slice(fixture).expect("historical roles JSON");
    assert_eq!(roles.len(), 6);
    for role in roles {
        assert_standalone_refused(&role["envelope"], role["expectedRole"].as_str().unwrap());
    }
}

fn assert_generated_round_trip<T: DeserializeOwned + Serialize>(
    value: &Value,
    nullable_positions: &[&str],
) {
    let decoded = serde_json::from_value::<T>(value.clone()).expect("required fields present");
    assert_eq!(serde_json::to_value(decoded).unwrap(), *value);
    for position in nullable_positions {
        for field in NULLABLE_FIELDS {
            let mut omitted = value.clone();
            remove_member(&mut omitted, position, field);
            assert!(
                serde_json::from_value::<T>(omitted).is_err(),
                "generated type admitted omitted {position}/{field}"
            );
        }
    }
}

#[trace("FR-002-AC-2")]
#[test]
fn generated_standalone_references_preserve_explicit_null_and_empty_features() {
    let artifact = artifact_envelope("source");
    let semantic = semantic_envelope(artifact["value"].clone());
    assert_generated_round_trip::<wire_v2::ArtifactRef>(&artifact["value"], &[""]);
    assert_generated_round_trip::<wire_v2::SemanticRef>(&semantic["value"], &["", "/artifact"]);
    assert_generated_round_trip::<
        wire_v2::SharedArtifactAndSemanticReferenceAmendmentStructuralValidationOnly,
    >(&semantic, &["/value", "/value/artifact"]);
}

#[trace("FR-002-AC-2")]
#[test]
fn generated_e02_artifact_envelope_preserves_explicit_null_and_empty_features() {
    assert_generated_round_trip::<wire::SharedArtifactEnvelope>(
        &artifact_envelope("source"),
        &["/value"],
    );
}

#[trace("FR-002-AC-2", "FR-002-AC-3", "FR-002-AC-4")]
#[test]
fn public_offline_e02_validator_checks_current_artifact_shape_in_populated_roots() {
    let input = json!({
        "contractVersion": "filament-verification/e02-draft-2",
        "kind": "SelectionPolicy",
        "policyId": "policy-1",
        "version": "1",
        "sourceRef": artifact_envelope("source"),
        "rules": [],
        "provenance": {}
    });
    for (root, field) in [(input, "sourceRef"), (minimal_technique_result(), "runRef")] {
        validate_contract(root.clone()).expect("current populated E02 contract");
        for nullable_field in NULLABLE_FIELDS {
            let mut omitted = root.clone();
            remove_member(&mut omitted[field], "/value", nullable_field);
            let error = validate_contract(omitted).expect_err(nullable_field);
            assert_eq!(error.code(), VerificationErrorCode::SchemaViolation);
        }
        let role = root[field]["value"]["kind"].as_str().unwrap();
        for (label, mut shape) in former_artifact_shapes() {
            let mut historical = root.clone();
            shape["kind"] = json!(role);
            historical[field]["value"] = shape;
            let error = validate_contract(historical).expect_err(label);
            assert_eq!(error.code(), VerificationErrorCode::SchemaViolation);
        }
        let mut semantic = root.clone();
        semantic[field] = semantic_envelope(root[field]["value"].clone());
        let error = validate_contract(semantic).expect_err("E02 requires an artifact envelope");
        assert_eq!(error.code(), VerificationErrorCode::SchemaViolation);
    }
}

#[trace("FR-002-AC-3")]
#[test]
fn e02_named_definitions_select_roles_with_the_offline_registry() {
    let source = artifact_envelope("source");
    let other = artifact_envelope("test-extension");
    validate_schema_definition("SourceReference", &source).expect("source role");
    validate_schema_definition("SharedArtifactEnvelope", &other).expect("nonempty base role");
    let error = validate_schema_definition("SourceReference", &other)
        .expect_err("exact role must refuse the extension role");
    assert_eq!(error.code(), VerificationErrorCode::SchemaViolation);
}

#[trace("FR-002-AC-6")]
#[test]
fn e02_byte_export_is_the_exact_authored_schema() {
    assert_eq!(
        E02_SCHEMA_BYTES,
        include_bytes!("../contracts/e02-draft-2.schema.json")
    );
}

#[trace("FR-001-AC-7")]
#[test]
fn current_shared_reference_keeps_literal_canonical_bytes() {
    let artifact = artifact_envelope("source");
    validate_shared_reference_v2(&artifact).expect("Specification's current artifact shape");
    let expected = concat!(
        r#"{"kind":"artifact","value":{"authority":"ix.test","identity":"test-run","kind":"source","#,
        r#""language":null,"refVersion":"ix.artifact-ref/3-draft","requiredFeatures":[],"semanticProfile":null,"#,
        r#""wire":{"identity":"ix.test.wire","version":"1"}},"wireVersion":"ix.shared-reference/2-draft"}"#,
    );
    assert_eq!(jcs_canonicalize(&artifact).unwrap(), expected.as_bytes());
}
