//! uuid-generate — UUID generation (v4/v7), batch, validation and parsing.
#[cfg(target_arch = "wasm32")]
mod wasm;

use kami_guest::kami_tool;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::{Uuid, Variant};

kami_tool! {
    name: "dev.kami.uuid-generate",
    version: "0.1.0",
    description: "Generate UUIDs (v4/v7), validate and parse. Batch up to 100.",
    handler: handle,
}

#[derive(Deserialize)]
struct Input {
    action: String,
    #[serde(default = "default_version")]
    version: String,
    #[serde(default = "default_count")]
    count: u32,
    uuid: Option<String>,
}

fn default_version() -> String {
    "v4".to_string()
}

fn default_count() -> u32 {
    1
}

fn handle(input: &str) -> Result<String, String> {
    let args: Input = kami_guest::parse_input(input)?;
    let out = match args.action.as_str() {
        "generate" => generate_one(&args)?,
        "batch" => generate_batch(&args)?,
        "validate" => validate_uuid(&args)?,
        "parse" => parse_components(&args)?,
        other => return Err(format!("unknown action: {other}")),
    };
    kami_guest::to_output(&out)
}

fn make_uuid(version: &str) -> Result<Uuid, String> {
    match version {
        "v4" => Ok(Uuid::new_v4()),
        "v7" => Ok(Uuid::now_v7()),
        other => Err(format!("unknown UUID version: {other}. Expected: v4, v7")),
    }
}

fn version_str(id: &Uuid) -> &'static str {
    match id.get_version_num() {
        4 => "v4",
        7 => "v7",
        _ => "unknown",
    }
}

fn variant_str(id: &Uuid) -> &'static str {
    match id.get_variant() {
        Variant::RFC4122 => "RFC4122",
        Variant::NCS => "NCS",
        Variant::Microsoft => "Microsoft",
        Variant::Future => "Future",
        _ => "Unknown",
    }
}

fn generate_one(args: &Input) -> Result<Value, String> {
    let id = make_uuid(&args.version)?;
    Ok(json!({
        "uuid": id.to_string(),
        "version": args.version,
        "variant": variant_str(&id),
    }))
}

fn generate_batch(args: &Input) -> Result<Value, String> {
    if args.count == 0 {
        return Err("count must be >= 1".to_string());
    }
    if args.count > 100 {
        return Err("batch count exceeds maximum (100)".to_string());
    }
    let mut uuids = Vec::with_capacity(args.count as usize);
    for _ in 0..args.count {
        uuids.push(make_uuid(&args.version)?.to_string());
    }
    Ok(json!({
        "uuids": uuids,
        "count": args.count,
        "version": args.version,
    }))
}

fn validate_uuid(args: &Input) -> Result<Value, String> {
    let s = args
        .uuid
        .as_deref()
        .ok_or("uuid field is required for validate action")?;
    match Uuid::parse_str(s) {
        Ok(id) => Ok(json!({
            "valid": true,
            "uuid": s,
            "version": version_str(&id),
        })),
        Err(_) => Ok(json!({
            "valid": false,
            "uuid": s,
            "version": null,
        })),
    }
}

fn parse_components(args: &Input) -> Result<Value, String> {
    let s = args
        .uuid
        .as_deref()
        .ok_or("uuid field is required for parse action")?;
    let id = Uuid::parse_str(s).map_err(|_| format!("invalid UUID: {s}"))?;
    Ok(json!({
        "uuid": id.to_string(),
        "version": version_str(&id),
        "variant": variant_str(&id),
        "hex": id.simple().to_string(),
        "urn": id.urn().to_string(),
    }))
}

#[cfg(test)]
mod tests;
