// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Structural validation and generated wire types for Specification's current schema.

use std::sync::OnceLock;

use ix_trace_rs::implements;
use jsonschema::{Draft, Validator};
use serde_json::Value;

use crate::{VerificationError, VerificationErrorCode, shared_reference_source};

/// Rust wire types generated from Specification's current shared-reference schema.
#[allow(missing_docs, clippy::all, clippy::pedantic)]
pub mod wire_v2 {
    include!(concat!(env!("OUT_DIR"), "/shared_reference_v2.rs"));
}

/// Validates one decoded artifact or semantic reference envelope.
///
/// # Errors
/// Returns `invalid_wire` if the value violates the current schema or the
/// authoritative schema cannot be loaded or compiled.
#[implements("FR-002-AC-1", "FR-002-AC-4")]
pub fn validate_shared_reference_v2(value: &Value) -> Result<(), VerificationError> {
    let validator = validator()?;
    if validator.is_valid(value) {
        return Ok(());
    }
    let detail = validator
        .iter_errors(value)
        .map(|error| error.to_string())
        .collect::<Vec<_>>()
        .join("; ");
    Err(VerificationError::new(
        VerificationErrorCode::InvalidWire,
        format!("shared-reference schema violation: {detail}"),
    ))
}

fn validator() -> Result<&'static Validator, VerificationError> {
    static VALIDATOR: OnceLock<Result<Validator, String>> = OnceLock::new();
    match VALIDATOR.get_or_init(|| {
        let value: Value = serde_json::from_slice(shared_reference_source::schema_bytes()?)
            .map_err(|error| error.to_string())?;
        jsonschema::options()
            .with_draft(Draft::Draft202012)
            .build(&value)
            .map_err(|error| error.to_string())
    }) {
        Ok(validator) => Ok(validator),
        Err(detail) => Err(VerificationError::new(
            VerificationErrorCode::InvalidWire,
            detail.clone(),
        )),
    }
}
