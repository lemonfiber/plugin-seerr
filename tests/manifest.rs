//! The manifest, as the core at the pinned commit reads it.

#[test]
fn the_pinned_core_refuses_nothing_in_the_manifest() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/plugin.toml"))
        .unwrap_or_default();
    let read: Result<lemonfiber_plugin::Manifest, _> = toml::from_str(&text);
    let refused: Vec<String> = match read {
        Ok(manifest) => lemonfiber_plugin::refusals(&manifest, &[])
            .into_iter()
            .map(|violation| format!("{}: {}", violation.location, violation.message))
            .collect(),
        Err(why) => vec![why.to_string()],
    };
    assert!(refused.is_empty(), "{refused:#?}");
}

#[test]
fn seerr_starts_asking_through_its_egress_with_the_stack_bypassed() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/plugin.toml"))
        .unwrap_or_default();
    let manifest: toml::Value = toml::from_str(&text).unwrap_or(toml::Value::Integer(0));
    let egressed: Vec<&str> = manifest
        .get("service")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter(|service| service.get("egress").is_some())
        .filter_map(|service| service.get("id").and_then(toml::Value::as_str))
        .collect();
    let seed = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/config/seerr/settings.json"
    ))
    .unwrap_or_default();
    let settings: serde_json::Value = serde_json::from_str(&seed).unwrap_or_default();
    let set = |field: &str| {
        settings
            .pointer(&format!("/network/proxy/{field}"))
            .cloned()
    };
    let filter = set("bypassFilter").unwrap_or_default();
    let bypassed: Vec<&str> = filter
        .as_str()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .collect();

    assert_eq!(egressed, ["seerr"]);
    assert_eq!(set("enabled"), Some(true.into()));
    assert_eq!(set("hostname"), Some("seerr-egress".into()));
    assert_eq!(set("port"), Some(3128.into()));
    assert_eq!(set("useSsl"), Some(false.into()));
    assert_eq!(set("bypassLocalAddresses"), Some(true.into()));
    assert_eq!(bypassed, ["request-gate", "jellyfin", "emby", "plex"]);
}
