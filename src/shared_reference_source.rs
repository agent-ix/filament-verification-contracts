// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::implements;

/// The identifier of Specification's current shared-reference schema.
pub(crate) const SCHEMA_ID: &str = "urn:ix:shared-reference:2-draft";

const SCHEMA_PATH: &str = "proposals/shared-reference-2-draft/schema.json";

#[implements("FR-002-AC-1")]
pub(crate) fn schema_bytes() -> Result<&'static [u8], &'static str> {
    filament_specification::published_file(SCHEMA_PATH)
        .ok_or("Specification did not publish the current shared-reference schema")
}
