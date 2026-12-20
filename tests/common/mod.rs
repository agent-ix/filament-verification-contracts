// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use serde_json::{Value, json};

pub fn artifact_envelope(kind: &str) -> Value {
    json!({
        "wireVersion": "ix.shared-reference/2-draft",
        "kind": "artifact",
        "value": {
            "refVersion": "ix.artifact-ref/3-draft",
            "kind": kind,
            "authority": "ix.test",
            "identity": "test-run",
            "wire": {"identity": "ix.test.wire", "version": "1"},
            "language": null,
            "semanticProfile": null,
            "requiredFeatures": []
        }
    })
}

pub fn minimal_technique_result() -> Value {
    let metadata: Value = serde_json::from_str(include_str!(
        "../../fixtures/e02-draft-2/result-metadata.json"
    ))
    .expect("result metadata fixture is JSON");
    json!({
        "contractVersion": "filament-verification/e02-draft-2",
        "kind": "TechniqueResult",
        "resultId": "assigned-result-1",
        "planId": "plan-1",
        "taskId": "task-1",
        "runRef": artifact_envelope("run-artifact"),
        "techniqueId": "technique-1",
        "producedAt": "2026-01-01T00:00:00Z",
        "propertyRef": artifact_envelope("property"),
        "subjectRefs": [],
        "profile": "profile-1",
        "bindingRefs": [],
        "dependencyClosure": "closure-1",
        "executionScope": {},
        "execution": {"status": "completed"},
        "logical": {"outcome": "unknown"},
        "activation": {"status": "activated"},
        "participation": {"status": "complete"},
        "assumptions": [],
        "adequacy": {"status": "adequate"},
        "provenance": metadata["provenance"].clone(),
        "nativeArtifacts": [metadata["nativeArtifact"].clone()],
        "oracleContributions": []
    })
}
