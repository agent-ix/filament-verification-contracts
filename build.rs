// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Generates E02 and standalone Rust wire types from their authoritative schemas.

use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use heck::{ToPascalCase, ToSnakeCase};
use ix_trace_rs::implements;
use quote::ToTokens;
use schemars::schema::{InstanceType, RootSchema, Schema, SchemaObject};
use serde_json::Value;
use syn::{Item, parse_quote};
use typify::{TypeSpace, TypeSpaceImpl, TypeSpaceSettings};

#[path = "src/shared_reference_source.rs"]
mod shared_reference_source;

const E02_SCHEMA_PATH: &str = "contracts/e02-draft-2.schema.json";

#[implements("FR-002-AC-1")]
fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed={E02_SCHEMA_PATH}");
    println!("cargo:rerun-if-changed=src/shared_reference_source.rs");

    let shared_bytes = shared_reference_source::schema_bytes()?;
    let mut shared: Value = serde_json::from_slice(shared_bytes)?;
    strip_non_constructive_keywords(&mut shared);
    let shared: RootSchema = serde_json::from_value(shared)?;
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR is missing")?);
    // Retain the exact input to both generators for the byte-source test.
    fs::write(out_dir.join("shared_reference_input.json"), shared_bytes)?;
    let authored_schema: Value = serde_json::from_str(&fs::read_to_string(E02_SCHEMA_PATH)?)?;
    let contract_version = authored_schema
        .pointer("/$defs/TechniqueDefinition/properties/contractVersion/const")
        .and_then(Value::as_str)
        .ok_or("schema contract version is missing")?
        .to_owned();
    let input_kinds = authored_schema
        .pointer("/$defs/Input/oneOf")
        .and_then(Value::as_array)
        .ok_or("schema input kinds are missing")?
        .iter()
        .map(|entry| {
            entry
                .pointer("/properties/kind/const")
                .and_then(Value::as_str)
                .ok_or("schema input kind is missing")
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let constants = format!(
        "pub const CONTRACT_VERSION: &str = {contract_version:?}; pub const INPUT_KINDS: &[&str] = &{input_kinds:?};"
    );

    let mut schema = authored_schema;
    strip_non_constructive_keywords(&mut schema);
    localize_shared_references_for_codegen(&mut schema);
    let root: RootSchema = serde_json::from_value(schema)?;
    let mut settings = TypeSpaceSettings::default();
    settings.with_map_type("::std::collections::BTreeMap".to_owned());
    settings.with_conversion(
        SchemaObject {
            instance_type: Some(InstanceType::String.into()),
            format: Some("date-time".to_owned()),
            ..Default::default()
        },
        "crate::timestamp::Timestamp",
        [TypeSpaceImpl::Display, TypeSpaceImpl::FromStr].into_iter(),
    );
    let mut type_space = TypeSpace::new(&settings);

    type_space.add_ref_types(shared.definitions.clone())?;
    type_space.add_root_schema(root)?;

    let e02_types = require_explicit_nulls(&type_space, &shared)?;
    fs::write(
        out_dir.join("e02_contracts.rs"),
        format!("{constants} {e02_types}"),
    )?;

    generate_shared_reference_types(shared, &out_dir.join("shared_reference_v2.rs"))?;
    Ok(())
}

fn generate_shared_reference_types(
    schema: RootSchema,
    output: &Path,
) -> Result<(), Box<dyn Error>> {
    let mut settings = TypeSpaceSettings::default();
    settings.with_map_type("::std::collections::BTreeMap".to_owned());
    let mut type_space = TypeSpace::new(&settings);
    type_space.add_root_schema(schema.clone())?;
    fs::write(output, require_explicit_nulls(&type_space, &schema)?)?;
    Ok(())
}

// Typify 0.7 does not retrieve external schemas. For code generation only,
// resolve the authored URN to definitions loaded from Specification's
// schema. Runtime validation keeps the external reference and registry.
fn localize_shared_references_for_codegen(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            let localized = fields
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(|reference| reference.strip_prefix(shared_reference_source::SCHEMA_ID))
                .and_then(|fragment| fragment.strip_prefix("#/$defs/"))
                .map(|definition| Value::String(format!("#/$defs/{definition}")));
            if let Some(localized) = localized {
                fields.insert("$ref".to_owned(), localized);
            }
            for child in fields.values_mut() {
                localize_shared_references_for_codegen(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                localize_shared_references_for_codegen(child);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

// Serde treats a missing Option field as None even when typify emits it as
// required. An explicit deserializer makes omission an error while keeping
// the Option representation for values that are present.
#[implements("FR-002-AC-2")]
fn require_explicit_nulls(
    type_space: &TypeSpace,
    shared: &RootSchema,
) -> Result<String, Box<dyn Error>> {
    let mut generated: syn::File = syn::parse2(type_space.to_stream())?;
    for (name, schema) in &shared.definitions {
        let Schema::Object(definition) = schema else {
            continue;
        };
        let Some(object) = &definition.object else {
            continue;
        };
        let required_nullable = object.required.iter().filter(|name| {
            object
                .properties
                .get(*name)
                .is_some_and(has_null_alternative)
        });
        for name_in_schema in required_nullable {
            let struct_name = name.to_pascal_case();
            let field_name = name_in_schema.to_snake_case();
            let field = generated
                .items
                .iter_mut()
                .find_map(|item| match item {
                    Item::Struct(definition) if definition.ident == struct_name => {
                        definition.fields.iter_mut().find(|field| {
                            field
                                .ident
                                .as_ref()
                                .is_some_and(|ident| *ident == field_name)
                        })
                    }
                    _ => None,
                })
                .ok_or_else(|| format!("generated type is missing {struct_name}.{field_name}"))?;
            field.attrs.push(
                parse_quote!(#[serde(deserialize_with = "::serde::Deserialize::deserialize")]),
            );
        }
    }
    Ok(generated.into_token_stream().to_string())
}

fn has_null_alternative(schema: &Schema) -> bool {
    let Schema::Object(schema) = schema else {
        return false;
    };
    let Some(alternatives) = &schema.subschemas else {
        return false;
    };
    alternatives.any_of.iter().chain(&alternatives.one_of).flatten().any(|alternative| {
        matches!(alternative, Schema::Object(schema) if schema.instance_type == Some(InstanceType::Null.into()))
    })
}

// Conditional JSON Schema assertions constrain valid values but cannot be
// represented directly as constructive Rust types. Runtime validation retains
// the complete authoritative schema, including these removed codegen keywords.
fn strip_non_constructive_keywords(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            fields.remove("if");
            fields.remove("then");
            fields.remove("else");
            let contains_only_assertions = fields
                .get("allOf")
                .and_then(Value::as_array)
                .is_some_and(|entries| {
                    !entries.is_empty()
                        && entries.iter().all(|entry| {
                            entry.as_object().is_some_and(|assertion| {
                                assertion.contains_key("contains")
                                    && assertion.keys().all(|keyword| {
                                        matches!(
                                            keyword.as_str(),
                                            "contains" | "minContains" | "maxContains"
                                        )
                                    })
                            })
                        })
                });
            if contains_only_assertions {
                fields.remove("allOf");
            }
            for child in fields.values_mut() {
                strip_non_constructive_keywords(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                strip_non_constructive_keywords(child);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}
