//! `strata-prebuild` — declarative native-project emission (M5, CNG).
//!
//! Permission requirements come only from spec `@permission`
//! annotations (collected from `spec.ir.json` files) checked against
//! the frozen `docs/permissions/` data — zero hardcoded permission
//! strings or descriptions in this crate:
//! - Android permission names must exist as `constantValue` entries
//!   in `docs/permissions/perms.json`.
//! - iOS usage-description keys resolve to text from the frozen
//!   `perms-unified-id-map.md` table (falling back to the raw iOS doc
//!   in `raw-perms-ios-doc.md`); `UIBackgroundModes` becomes
//!   `["fetch"]` when the frozen background-fetch row says so.
//!
//! Emission is manifest-driven and idempotent: existing `Info.plist`
//! keys and `AndroidManifest.xml` content survive regeneration
//! byte-for-byte after the first merge (sorted, canonical output).
//! `check` mode regenerates in memory and diffs against the committed
//! baseline, failing on any drift.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// Filesystem failure.
    Io(String),
    /// JSON parsing failure.
    Json(String),
    /// Plist parsing/serialization failure.
    Plist(String),
    /// XML parsing failure.
    Xml(String),
    /// An annotated permission is absent from the frozen data.
    UnknownPermission(String),
    /// A config or IR file was malformed.
    InvalidInput(String),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Io(message) => write!(f, "prebuild: io: {message}"),
            Self::Json(message) => write!(f, "prebuild: json: {message}"),
            Self::Plist(message) => write!(f, "prebuild: plist: {message}"),
            Self::Xml(message) => write!(f, "prebuild: xml: {message}"),
            Self::UnknownPermission(name) => {
                write!(f, "prebuild: permission not in frozen data: {name}")
            }
            Self::InvalidInput(message) => write!(f, "prebuild: {message}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// Emission switches (`strata.config.json`).
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(default = "default_true")]
    pub ios: bool,
    #[serde(default = "default_true")]
    pub android: bool,
}

const fn default_true() -> bool {
    true
}

impl Config {
    /// Load a config JSON file.
    ///
    /// # Errors
    /// [`Error::Io`] / [`Error::Json`] on failure.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let text = std::fs::read_to_string(path)?;
        serde_json::from_str(&text).map_err(|error| Error::Json(error.to_string()))
    }
}

#[derive(Debug, Deserialize)]
struct SpecIr {
    module: String,
    #[serde(default)]
    methods: Vec<IrMethod>,
}

#[derive(Debug, Deserialize)]
struct IrMethod {
    #[serde(default)]
    permissions: Vec<String>,
}

/// Frozen permission data loaded from `docs/permissions/`.
#[derive(Debug, Default)]
pub struct FrozenData {
    /// Android `constantValue` strings (e.g. `android.permission.CAMERA`).
    pub android: BTreeSet<String>,
    /// iOS usage key → frozen description text.
    pub ios_descriptions: BTreeMap<String, String>,
    /// Whether the frozen background-fetch row declares `fetch`.
    pub background_fetch: bool,
}

/// Resolved emission inputs after frozen-data validation.
#[derive(Debug, Default)]
pub struct ResolvedPermissions {
    pub android: BTreeSet<String>,
    pub ios: BTreeMap<String, IosValue>,
}

/// A plist value carried by the frozen data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IosValue {
    /// A usage-description string.
    Text(String),
    /// `UIBackgroundModes = ["fetch"]`.
    BackgroundFetch,
}

/// Discover module IR files under `<root>/packages/modules/*/spec.ir.json`.
#[must_use]
pub fn discover_ir(root: &Path) -> Vec<PathBuf> {
    let modules_dir = root.join("packages/modules");
    let Ok(entries) = std::fs::read_dir(&modules_dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("spec.ir.json"))
        .filter(|path| path.is_file())
        .collect();
    paths.sort();
    paths
}

/// Load frozen Android + iOS permission data.
///
/// # Errors
/// [`Error::Io`] / [`Error::Json`] / [`Error::InvalidInput`] on failure.
pub fn load_frozen(root: &Path) -> Result<FrozenData, Error> {
    let perms_dir = root.join("docs/permissions");
    let perms_text = std::fs::read_to_string(perms_dir.join("perms.json"))?;
    let perms: serde_json::Value =
        serde_json::from_str(&perms_text).map_err(|error| Error::Json(error.to_string()))?;
    let mut android = BTreeSet::new();
    if let Some(entries) = perms.get("permissions").and_then(|value| value.as_array()) {
        for entry in entries {
            if let Some(constant) = entry.get("constantValue").and_then(|value| value.as_str()) {
                android.insert(constant.to_string());
            }
        }
    }

    let id_map =
        std::fs::read_to_string(perms_dir.join("perms-unified-id-map.md")).unwrap_or_default();
    let (ios_descriptions, background_fetch) = parse_id_map(&id_map);

    let mut ios_descriptions = ios_descriptions;
    let raw_ios =
        std::fs::read_to_string(perms_dir.join("raw-perms-ios-doc.md")).unwrap_or_default();
    for (key, description) in parse_raw_ios(&raw_ios) {
        ios_descriptions.entry(key).or_insert(description);
    }

    Ok(FrozenData {
        android,
        ios_descriptions,
        background_fetch,
    })
}

fn parse_id_map(text: &str) -> (BTreeMap<String, String>, bool) {
    let mut descriptions = BTreeMap::new();
    let mut background_fetch = false;
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with('|') || line.contains("---") {
            continue;
        }
        let cells: Vec<String> = line
            .trim_matches('|')
            .split('|')
            .map(|cell| cell.trim().to_string())
            .collect();
        let Some(description) = cells.last() else {
            continue;
        };
        let description = clean_cell(description);
        for cell in &cells {
            for token in cell.split_whitespace() {
                let token = token.trim_matches(|c| c == '`' || c == '*' || c == '(' || c == ')');
                let is_usage_key = token.starts_with("NS") && token.contains("UsageDescription");
                if is_usage_key {
                    descriptions
                        .entry(token.to_string())
                        .or_insert_with(|| description.clone());
                } else if token == "UIBackgroundModes" {
                    descriptions
                        .entry(token.to_string())
                        .or_insert_with(|| description.clone());
                    if cell.contains("fetch") {
                        background_fetch = true;
                    }
                }
            }
        }
    }
    (descriptions, background_fetch)
}

fn parse_raw_ios(text: &str) -> BTreeMap<String, String> {
    let mut descriptions = BTreeMap::new();
    let lines: Vec<&str> = text.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        let Some(start) = line.find("[`") else {
            continue;
        };
        let Some(end) = line[start + 2..].find("`]") else {
            continue;
        };
        let key = &line[start + 2..start + 2 + end];
        if !key.starts_with("NS") || !key.contains("UsageDescription") {
            continue;
        }
        if descriptions.contains_key(key) {
            continue;
        }
        if let Some(description) = lines[index + 1..]
            .iter()
            .map(|candidate| candidate.trim())
            .find(|candidate| !candidate.is_empty())
        {
            descriptions.insert(key.to_string(), description.to_string());
        }
    }
    descriptions
}

fn clean_cell(cell: &str) -> String {
    cell.replace("**", "").replace('`', "").trim().to_string()
}

/// Collect module names + raw `platform:target` permission strings
/// from IR files.
///
/// # Errors
/// [`Error::Io`] / [`Error::Json`] on failure.
pub fn collect_permissions(ir_paths: &[PathBuf]) -> Result<(Vec<String>, BTreeSet<String>), Error> {
    let mut modules = Vec::new();
    let mut permissions = BTreeSet::new();
    for path in ir_paths {
        let text = std::fs::read_to_string(path)?;
        let ir: SpecIr =
            serde_json::from_str(&text).map_err(|error| Error::Json(error.to_string()))?;
        modules.push(ir.module);
        for method in &ir.methods {
            for permission in &method.permissions {
                permissions.insert(permission.clone());
            }
        }
    }
    modules.sort();
    Ok((modules, permissions))
}

/// Validate annotated permissions against the frozen data and resolve
/// them into emission inputs.
///
/// # Errors
/// [`Error::UnknownPermission`] for anything the frozen data lacks,
/// [`Error::InvalidInput`] for malformed annotation strings.
pub fn resolve_permissions(
    annotated: &BTreeSet<String>,
    frozen: &FrozenData,
) -> Result<ResolvedPermissions, Error> {
    let mut resolved = ResolvedPermissions::default();
    for entry in annotated {
        let (platform, target) = entry.split_once(':').ok_or_else(|| {
            Error::InvalidInput(format!("malformed @permission annotation: {entry}"))
        })?;
        match platform {
            "android" => {
                if !frozen.android.contains(target) {
                    return Err(Error::UnknownPermission(entry.clone()));
                }
                resolved.android.insert(target.to_string());
            }
            "ios" => {
                if target == "UIBackgroundModes" {
                    if !frozen.background_fetch {
                        return Err(Error::UnknownPermission(entry.clone()));
                    }
                    resolved
                        .ios
                        .insert(target.to_string(), IosValue::BackgroundFetch);
                } else if let Some(description) = frozen.ios_descriptions.get(target) {
                    resolved
                        .ios
                        .insert(target.to_string(), IosValue::Text(description.clone()));
                } else {
                    return Err(Error::UnknownPermission(entry.clone()));
                }
            }
            other => {
                return Err(Error::InvalidInput(format!(
                    "unknown @permission platform `{other}` in {entry}"
                )));
            }
        }
    }
    Ok(resolved)
}

/// Merge usage-description entries into plist XML (sorted, stable).
///
/// # Errors
/// [`Error::Plist`] on malformed existing input.
pub fn merge_plist(
    existing: Option<&str>,
    ios: &BTreeMap<String, IosValue>,
) -> Result<String, Error> {
    let mut entries: BTreeMap<String, plist::Value> = BTreeMap::new();
    if let Some(text) = existing {
        let value = plist::Value::from_reader_xml(Cursor::new(text))
            .map_err(|error| Error::Plist(error.to_string()))?;
        match value {
            plist::Value::Dictionary(dict) => {
                for (key, entry) in dict.iter() {
                    entries.insert(key.clone(), entry.clone());
                }
            }
            _ => {
                return Err(Error::Plist(
                    "existing Info.plist root is not a dictionary".to_string(),
                ));
            }
        }
    }
    for (key, value) in ios {
        let plist_value = match value {
            IosValue::Text(text) => plist::Value::String(text.clone()),
            IosValue::BackgroundFetch => {
                plist::Value::Array(vec![plist::Value::String("fetch".to_string())])
            }
        };
        entries.insert(key.clone(), plist_value);
    }

    let mut dictionary = plist::Dictionary::new();
    for (key, value) in entries {
        dictionary.insert(key, value);
    }
    let mut out = Vec::new();
    plist::Value::Dictionary(dictionary)
        .to_writer_xml(&mut out)
        .map_err(|error| Error::Plist(error.to_string()))?;
    String::from_utf8(out).map_err(|error| Error::Plist(error.to_string()))
}

/// Merge `<uses-permission>` lines into manifest XML, preserving the
/// rest of the document textually. Idempotent by construction.
///
/// # Errors
/// [`Error::Xml`] on malformed existing input or missing anchors.
pub fn merge_manifest(existing: Option<&str>, android: &BTreeSet<String>) -> Result<String, Error> {
    let scaffold = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <application android:label=\"Strata\" />\n</manifest>\n";
    let text = existing.unwrap_or(scaffold);

    let mut reader = quick_xml::Reader::from_str(text);
    let mut buffer = Vec::new();
    let mut present: BTreeSet<String> = BTreeSet::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(quick_xml::events::Event::Empty(event) | quick_xml::events::Event::Start(event))
                if event.name().as_ref() == b"uses-permission" =>
            {
                for attribute in event.attributes() {
                    let attribute = attribute.map_err(|error| Error::Xml(error.to_string()))?;
                    if attribute.key.as_ref() == b"android:name" {
                        present
                            .insert(String::from_utf8_lossy(attribute.value.as_ref()).into_owned());
                    }
                }
            }
            Ok(quick_xml::events::Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(Error::Xml(error.to_string())),
        }
        buffer.clear();
    }

    let missing: Vec<&String> = android.difference(&present).collect();
    if missing.is_empty() {
        return Ok(text.to_string());
    }
    // The insertion point already carries its line's indentation, so
    // the first line goes in flush and following lines re-indent once.
    let mut lines = missing
        .iter()
        .map(|name| format!("<uses-permission android:name=\"{name}\" />"))
        .collect::<Vec<_>>()
        .join("\n    ");
    lines.push_str("\n    ");
    if let Some(position) = text.find("<application") {
        let mut merged = String::with_capacity(text.len() + lines.len());
        merged.push_str(&text[..position]);
        merged.push_str(&lines);
        merged.push_str(&text[position..]);
        Ok(merged)
    } else if let Some(position) = text.find("</manifest>") {
        let mut merged = String::with_capacity(text.len() + lines.len());
        merged.push_str(&text[..position]);
        merged.push_str(&lines);
        merged.push_str(&text[position..]);
        Ok(merged)
    } else {
        Err(Error::Xml("manifest has no insertion anchor".to_string()))
    }
}

/// Render the SPM manifest skeleton (D-5: SPM-first, dev-pod fallback
/// documented in the decision record). Module names are listed for
/// traceability; products/targets land with the Go host (M7).
#[must_use]
pub fn render_spm(modules: &[String]) -> String {
    let mut out = String::new();
    out.push_str("// @generated by strata-prebuild. Do not edit.\n");
    out.push_str("// swift-tools-version:5.9\n");
    out.push_str("import PackageDescription\n\n");
    out.push_str("// Modules: ");
    out.push_str(&modules.join(", "));
    out.push_str("\nlet package = Package(\n");
    out.push_str("    name: \"StrataModules\",\n");
    out.push_str("    products: [\n");
    out.push_str("        .library(name: \"StrataModules\", targets: [\"StrataModules\"])\n");
    out.push_str("    ],\n");
    out.push_str("    targets: [\n");
    out.push_str("        .target(name: \"StrataModules\", path: \"Sources/StrataModules\")\n");
    out.push_str("    ]\n");
    out.push_str(")\n");
    out
}

/// Render Gradle settings including one project per module.
#[must_use]
pub fn render_gradle_settings(modules: &[String]) -> String {
    let mut out = String::new();
    out.push_str("// @generated by strata-prebuild. Do not edit.\n");
    out.push_str("pluginManagement {\n    repositories {\n        google()\n        mavenCentral()\n        gradlePluginPortal()\n    }\n}\n");
    out.push_str("dependencyResolutionManagement {\n    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)\n    repositories {\n        google()\n        mavenCentral()\n    }\n}\n");
    out.push_str("rootProject.name = \"strata\"\n");
    for module in modules {
        out.push_str(&format!("include(\":modules:{module}\")\n"));
    }
    out
}

/// Compute the four generated outputs (relative path, content) without
/// writing. `out_dir` supplies existing plist/manifest inputs for the
/// idempotent merges.
///
/// # Errors
/// Propagates IO/JSON/frozen-validation failures from the pipeline.
pub fn plan_outputs(
    root: &Path,
    config: &Config,
    out_dir: &Path,
) -> Result<Vec<(PathBuf, String)>, Error> {
    let ir_paths = discover_ir(root);
    let (modules, annotated) = collect_permissions(&ir_paths)?;
    let frozen = load_frozen(root)?;
    let resolved = resolve_permissions(&annotated, &frozen)?;

    let mut outputs = Vec::new();
    if config.ios {
        let existing = read_optional(&out_dir.join("ios/Info.plist"))?;
        outputs.push((
            PathBuf::from("ios/Info.plist"),
            merge_plist(existing.as_deref(), &resolved.ios)?,
        ));
        outputs.push((PathBuf::from("ios/Package.swift"), render_spm(&modules)));
    }
    if config.android {
        let existing = read_optional(&out_dir.join("android/AndroidManifest.xml"))?;
        outputs.push((
            PathBuf::from("android/AndroidManifest.xml"),
            merge_manifest(existing.as_deref(), &resolved.android)?,
        ));
        outputs.push((
            PathBuf::from("android/settings.gradle.kts"),
            render_gradle_settings(&modules),
        ));
    }
    Ok(outputs)
}

fn read_optional(path: &Path) -> Result<Option<String>, Error> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Error::from(error)),
    }
}

/// Write the planned outputs under `out_dir`, returning written paths.
///
/// # Errors
/// Propagates pipeline and IO failures.
pub fn generate(root: &Path, config: &Config, out_dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let planned = plan_outputs(root, config, out_dir)?;
    let mut written = Vec::new();
    for (relative, content) in planned {
        let path = out_dir.join(&relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, content)?;
        written.push(path);
    }
    Ok(written)
}

/// Compare planned outputs with the committed baseline under `out_dir`.
/// Returns drifted relative paths (empty = in sync).
///
/// # Errors
/// Propagates pipeline and IO failures.
pub fn check(root: &Path, config: &Config, out_dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let planned = plan_outputs(root, config, out_dir)?;
    let mut drifted = Vec::new();
    for (relative, content) in planned {
        let committed = read_optional(&out_dir.join(&relative))?;
        if committed.as_deref() != Some(content.as_str()) {
            drifted.push(relative);
        }
    }
    Ok(drifted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("strata-prebuild-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    fn write_fixture(root: &Path) {
        let perms_dir = root.join("docs/permissions");
        std::fs::create_dir_all(&perms_dir).unwrap();
        std::fs::write(
            perms_dir.join("perms.json"),
            r#"{"permissions": [
                {"name": "CAMERA", "constantValue": "android.permission.CAMERA"},
                {"name": "POST_NOTIFICATIONS", "constantValue": "android.permission.POST_NOTIFICATIONS"}
            ]}"#,
        )
        .unwrap();
        std::fs::write(
            perms_dir.join("perms-unified-id-map.md"),
            "| **camera_access** | `android.permission.CAMERA` | `NSCameraUsageDescription` | Grants access to the device camera. |\n\
             | **background_fetch** | (Implicit) | `UIBackgroundModes` → `fetch` | iOS requires declaring background modes. |\n",
        )
        .unwrap();
        std::fs::write(perms_dir.join("raw-perms-ios-doc.md"), "").unwrap();

        let module_dir = root.join("packages/modules/camera");
        std::fs::create_dir_all(&module_dir).unwrap();
        std::fs::write(
            module_dir.join("spec.ir.json"),
            r#"{"module": "camera", "methods": [{"permissions": ["android:android.permission.CAMERA", "ios:NSCameraUsageDescription", "ios:UIBackgroundModes"]}]}"#,
        )
        .unwrap();
    }

    #[test]
    fn generate_then_check_is_clean_and_idempotent() {
        let root = temp_root("roundtrip");
        write_fixture(&root);
        let config = Config {
            ios: true,
            android: true,
        };
        let out = root.join("apps/prebuild");

        let written = generate(&root, &config, &out).unwrap();
        assert_eq!(written.len(), 4);
        assert!(check(&root, &config, &out).unwrap().is_empty());

        let plist = std::fs::read_to_string(out.join("ios/Info.plist")).unwrap();
        assert!(plist.contains("NSCameraUsageDescription"));
        assert!(plist.contains("Grants access to the device camera."));
        assert!(plist.contains("fetch"));

        let manifest = std::fs::read_to_string(out.join("android/AndroidManifest.xml")).unwrap();
        assert!(manifest.contains("android.permission.CAMERA"));
        assert!(manifest.contains("<application"));

        // Regeneration is a byte-stable no-op.
        generate(&root, &config, &out).unwrap();
        assert!(check(&root, &config, &out).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn unknown_permission_fails_validation() {
        let root = temp_root("unknown");
        write_fixture(&root);
        let module_dir = root.join("packages/modules/camera");
        std::fs::write(
            module_dir.join("spec.ir.json"),
            r#"{"module": "camera", "methods": [{"permissions": ["android:android.permission.DOES_NOT_EXIST"]}]}"#,
        )
        .unwrap();
        let frozen = load_frozen(&root).unwrap();
        let (modules, annotated) = collect_permissions(&discover_ir(&root)).unwrap();
        assert_eq!(modules, vec!["camera".to_string()]);
        let error = resolve_permissions(&annotated, &frozen).unwrap_err();
        assert!(error.to_string().contains("DOES_NOT_EXIST"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn merges_preserve_existing_content() {
        let mut ios = BTreeMap::new();
        ios.insert(
            "NSCameraUsageDescription".to_string(),
            IosValue::Text("Grants access to the device camera.".to_string()),
        );
        let existing_plist = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n\t<key>CFBundleName</key>\n\t<string>Strata</string>\n</dict>\n</plist>\n";
        let merged = merge_plist(Some(existing_plist), &ios).unwrap();
        assert!(merged.contains("CFBundleName"));
        assert!(merged.contains("NSCameraUsageDescription"));
        let remerged = merge_plist(Some(&merged), &ios).unwrap();
        assert_eq!(merged, remerged);

        let mut android = BTreeSet::new();
        android.insert("android.permission.CAMERA".to_string());
        let existing_manifest = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- keep this comment -->\n<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <application android:label=\"Mine\" />\n</manifest>\n";
        let merged = merge_manifest(Some(existing_manifest), &android).unwrap();
        assert!(merged.contains("keep this comment"));
        assert!(merged.contains("android.permission.CAMERA"));
        assert!(merged.contains("Mine"));
        let remerged = merge_manifest(Some(&merged), &android).unwrap();
        assert_eq!(merged, remerged);
    }

    #[test]
    fn disabled_targets_skip_outputs() {
        let root = temp_root("flags");
        write_fixture(&root);
        let config = Config {
            ios: false,
            android: true,
        };
        let planned = plan_outputs(&root, &config, &root.join("out")).unwrap();
        assert_eq!(planned.len(), 2);
        assert!(planned.iter().all(|(path, _)| path.starts_with("android")));
        let _ = std::fs::remove_dir_all(&root);
    }
}
