//! Unit tests for uuid-generate — generation, batch, validation and parsing.
use super::*;
use serde_json::Value;

fn call(json: &str) -> Value {
    let out = handle(json).expect("handle");
    serde_json::from_str(&out).expect("json")
}

#[test]
fn generate_v4() {
    let v = call(r#"{"action":"generate","version":"v4"}"#);
    let uuid = v["uuid"].as_str().expect("uuid str");
    let parts: Vec<&str> = uuid.split('-').collect();
    assert_eq!(parts.len(), 5);
    assert_eq!(parts[0].len(), 8);
    assert_eq!(parts[1].len(), 4);
    assert_eq!(parts[2].len(), 4);
    assert_eq!(parts[3].len(), 4);
    assert_eq!(parts[4].len(), 12);
    assert_eq!(&parts[2][..1], "4", "version digit must be 4");
    assert_eq!(v["version"], "v4");
}

#[test]
fn generate_v4_unique() {
    let a = call(r#"{"action":"generate"}"#);
    let b = call(r#"{"action":"generate"}"#);
    assert_ne!(a["uuid"], b["uuid"]);
}

#[test]
fn batch_generates_count() {
    let v = call(r#"{"action":"batch","count":5}"#);
    let uuids = v["uuids"].as_array().expect("array");
    assert_eq!(uuids.len(), 5);
    let mut set = std::collections::HashSet::new();
    for id in uuids {
        set.insert(id.as_str().expect("str").to_string());
    }
    assert_eq!(set.len(), 5, "all 5 UUIDs must be distinct");
}

#[test]
fn batch_max_exceeded() {
    let err = handle(r#"{"action":"batch","count":101}"#).unwrap_err();
    assert!(err.contains("maximum"), "got: {err}");
}

#[test]
fn validate_valid_uuid() {
    let v = call(r#"{"action":"validate","uuid":"550e8400-e29b-41d4-a716-446655440000"}"#);
    assert_eq!(v["valid"], true);
    assert_eq!(v["version"], "v4");
}

#[test]
fn validate_invalid_string() {
    let v = call(r#"{"action":"validate","uuid":"not-a-uuid"}"#);
    assert_eq!(v["valid"], false);
    assert!(v["version"].is_null());
}

#[test]
fn parse_uuid_components() {
    let v = call(r#"{"action":"parse","uuid":"550e8400-e29b-41d4-a716-446655440000"}"#);
    assert_eq!(v["version"], "v4");
    assert_eq!(v["variant"], "RFC4122");
    assert_eq!(v["hex"], "550e8400e29b41d4a716446655440000");
    assert!(v["urn"].as_str().expect("urn").starts_with("urn:uuid:"));
}

#[test]
fn unknown_action_error() {
    let err = handle(r#"{"action":"dump"}"#).unwrap_err();
    assert!(err.contains("unknown action"), "got: {err}");
}
