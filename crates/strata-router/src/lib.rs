//! `strata-router` — static, file-based routing for Strata (M6).
//!
//! An `app/` directory compiles to two artifacts at build time:
//! - `routes.manifest.json`: the route table (paths, source files,
//!   layouts, typed params) consumed by bundler plugins;
//! - `routes.d.ts`: `RouteParams` + `navigate<Path>(path, params)`
//!   declarations for the virtual `strata:routes` module.
//!
//! Conventions:
//! - `index.tsx` maps to its directory path (`/` at the root),
//! - `[id].tsx` is a dynamic segment (`:id`, param `id: string`),
//! - `[...rest].tsx` is a catch-all segment (`*rest`, `rest: string[]`),
//! - `(group)/` directories are traversed but contribute no segment,
//! - `_layout.tsx` records a layout for its directory (not a page),
//! - only `.ts/.tsx/.js/.jsx` files are routes; everything else is
//!   ignored. Duplicate page paths are a hard error.
//!
//! There is deliberately no runtime route resolution: bundler plugins
//! (rspeedy/Rolldown adapters, following this crate) inject a typed
//! `navigate` that encodes params against the manifest at compile
//! time. This crate only emits the manifest + types.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// Filesystem failure.
    Io(String),
    /// A dynamic/catch-all segment name was malformed.
    InvalidSegment(String),
    /// Two page files claim the same route path.
    DuplicateRoute(String),
    /// The app directory does not exist.
    MissingAppDir(String),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Io(message) => write!(f, "router: io: {message}"),
            Self::InvalidSegment(segment) => {
                write!(f, "router: invalid route segment: {segment}")
            }
            Self::DuplicateRoute(path) => write!(f, "router: duplicate route: {path}"),
            Self::MissingAppDir(path) => write!(f, "router: app directory not found: {path}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// Whether a route entry is a page or a layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RouteKind {
    Page,
    Layout,
}

/// How a path segment captures parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ParamKind {
    Dynamic,
    CatchAll,
}

/// One typed path parameter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    pub kind: ParamKind,
}

/// One manifest row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteEntry {
    /// Pattern form, e.g. `/users/:id`, `/files/*rest`, `/` for index.
    pub path: String,
    /// Source file, relative to the app dir with forward slashes.
    pub file: String,
    pub kind: RouteKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<Param>,
}

/// The compiled route table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub routes: Vec<RouteEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Segment {
    Static(String),
    Dynamic(String),
    CatchAll(String),
}

fn parse_segment(raw: &str) -> Result<Option<Segment>, Error> {
    if raw.starts_with('(') && raw.ends_with(')') && raw.len() > 2 {
        return Ok(None);
    }
    if let Some(inner) = raw
        .strip_prefix("[...")
        .and_then(|rest| rest.strip_suffix(']'))
    {
        validate_param_name(inner, raw)?;
        return Ok(Some(Segment::CatchAll(inner.to_string())));
    }
    if let Some(inner) = raw
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        validate_param_name(inner, raw)?;
        return Ok(Some(Segment::Dynamic(inner.to_string())));
    }
    Ok(Some(Segment::Static(raw.to_string())))
}

fn validate_param_name(name: &str, segment: &str) -> Result<(), Error> {
    let valid = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if valid {
        Ok(())
    } else {
        Err(Error::InvalidSegment(segment.to_string()))
    }
}

fn is_page_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|ext| ext.to_str()),
        Some("ts" | "tsx" | "js" | "jsx")
    )
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') || name == "node_modules" {
                continue;
            }
            collect_files(&path, out)?;
        } else if is_page_file(&path) {
            out.push(path);
        }
    }
    Ok(())
}

/// Compile an `app/` directory into a manifest. Pages and layouts are
/// sorted by pattern path then file for deterministic output.
///
/// # Errors
/// [`Error::MissingAppDir`], [`Error::InvalidSegment`],
/// [`Error::DuplicateRoute`], or [`Error::Io`].
pub fn build_manifest(app_dir: &Path) -> Result<Manifest, Error> {
    if !app_dir.is_dir() {
        return Err(Error::MissingAppDir(app_dir.display().to_string()));
    }
    let mut files = Vec::new();
    collect_files(app_dir, &mut files)?;

    let mut routes: Vec<RouteEntry> = Vec::new();
    let mut seen_pages: BTreeMap<String, String> = BTreeMap::new();
    for file in &files {
        let relative = file.strip_prefix(app_dir).unwrap_or(file);
        let stem = relative
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let is_layout = stem == "_layout";

        let mut segments: Vec<Segment> = Vec::new();
        for component in relative
            .parent()
            .into_iter()
            .flat_map(|path| path.components())
        {
            let raw = component.as_os_str().to_string_lossy();
            if let Some(segment) = parse_segment(&raw)? {
                segments.push(segment);
            }
        }
        if !is_layout && stem != "index" {
            if let Some(segment) = parse_segment(&stem)? {
                segments.push(segment);
            }
        }

        let mut params = Vec::new();
        let mut pattern = String::new();
        for segment in &segments {
            match segment {
                Segment::Static(text) => {
                    pattern.push('/');
                    pattern.push_str(text);
                }
                Segment::Dynamic(name) => {
                    pattern.push_str(&format!("/:{name}"));
                    params.push(Param {
                        name: name.clone(),
                        kind: ParamKind::Dynamic,
                    });
                }
                Segment::CatchAll(name) => {
                    pattern.push_str(&format!("/*{name}"));
                    params.push(Param {
                        name: name.clone(),
                        kind: ParamKind::CatchAll,
                    });
                }
            }
        }
        if pattern.is_empty() {
            pattern = "/".to_string();
        }

        let file_label = relative.to_string_lossy().replace('\\', "/");
        let kind = if is_layout {
            RouteKind::Layout
        } else {
            RouteKind::Page
        };
        if kind == RouteKind::Page {
            if let Some(existing) = seen_pages.get(&pattern) {
                return Err(Error::DuplicateRoute(format!(
                    "{pattern} ({existing}, {file_label})"
                )));
            }
            seen_pages.insert(pattern.clone(), file_label.clone());
        }
        routes.push(RouteEntry {
            path: pattern,
            file: file_label,
            kind,
            params,
        });
    }

    routes.sort_by(|a, b| a.path.cmp(&b.path).then_with(|| a.file.cmp(&b.file)));
    Ok(Manifest { version: 1, routes })
}

/// Render the manifest JSON (stable pretty format + trailing newline).
#[must_use]
pub fn render_manifest(manifest: &Manifest) -> String {
    let mut text = serde_json::to_string_pretty(manifest).unwrap_or_else(|_| "{}".to_string());
    text.push('\n');
    text
}

fn bracket_path(entry: &RouteEntry) -> String {
    // Rebuild the file-convention path (`/users/[id]`) from the pattern.
    let mut path = String::new();
    for segment in entry.path.split('/').filter(|segment| !segment.is_empty()) {
        path.push('/');
        if let Some(name) = segment.strip_prefix(':') {
            path.push_str(&format!("[{name}]"));
        } else if let Some(name) = segment.strip_prefix('*') {
            path.push_str(&format!("[...{name}]"));
        } else {
            path.push_str(segment);
        }
    }
    if path.is_empty() {
        "/".to_string()
    } else {
        path
    }
}

/// Render the `strata:routes` type declarations. Types only — the
/// runtime `navigate` is injected by bundler plugins against the
/// manifest; there is no runtime URL parsing or resolution.
#[must_use]
pub fn render_dts(manifest: &Manifest) -> String {
    let mut out = String::new();
    out.push_str("// @generated by strata-router. Do not edit.\n");
    out.push_str("// Static route types compiled from the app/ directory.\n");
    out.push_str("// Runtime `navigate` is injected by bundler plugins against\n");
    out.push_str("// routes.manifest.json; there is no runtime route resolution.\n\n");
    out.push_str("declare module 'strata:routes' {\n");
    out.push_str("  export interface RouteParams {\n");
    for entry in manifest
        .routes
        .iter()
        .filter(|entry| entry.kind == RouteKind::Page)
    {
        let key = bracket_path(entry);
        if entry.params.is_empty() {
            out.push_str(&format!("    '{key}': Record<never, never>;\n"));
        } else {
            let fields = entry
                .params
                .iter()
                .map(|param| {
                    let ty = match param.kind {
                        ParamKind::Dynamic => "string",
                        ParamKind::CatchAll => "string[]",
                    };
                    format!("{}: {}", param.name, ty)
                })
                .collect::<Vec<_>>()
                .join("; ");
            out.push_str(&format!("    '{key}': {{ {fields} }};\n"));
        }
    }
    out.push_str("  }\n\n");
    out.push_str("  export type RoutePath = keyof RouteParams;\n\n");
    out.push_str("  export function navigate<Path extends RoutePath>(\n");
    out.push_str("    path: Path,\n");
    out.push_str("    params?: RouteParams[Path],\n");
    out.push_str("  ): void;\n\n");
    out.push_str("  export const routes: readonly RoutePath[];\n");
    out.push_str("}\n");
    out
}

/// Generate `routes.manifest.json` + `routes.d.ts` into `out_dir`.
///
/// # Errors
/// Propagates manifest-build and IO failures.
pub fn generate(app_dir: &Path, out_dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let manifest = build_manifest(app_dir)?;
    std::fs::create_dir_all(out_dir)?;
    let manifest_path = out_dir.join("routes.manifest.json");
    let dts_path = out_dir.join("routes.d.ts");
    std::fs::write(&manifest_path, render_manifest(&manifest))?;
    std::fs::write(&dts_path, render_dts(&manifest))?;
    Ok(vec![manifest_path, dts_path])
}

/// Compare freshly rendered artifacts against `out_dir`.
/// Returns drifted file names (empty = in sync).
///
/// # Errors
/// Propagates manifest-build and IO failures.
pub fn check(app_dir: &Path, out_dir: &Path) -> Result<Vec<String>, Error> {
    let manifest = build_manifest(app_dir)?;
    let mut drifted = Vec::new();
    for (name, expected) in [
        ("routes.manifest.json", render_manifest(&manifest)),
        ("routes.d.ts", render_dts(&manifest)),
    ] {
        let committed = std::fs::read_to_string(out_dir.join(name)).ok();
        if committed.as_deref() != Some(expected.as_str()) {
            drifted.push(name.to_string());
        }
    }
    Ok(drifted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_file(root: &Path, relative: &str) {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, "// fixture\n").unwrap();
    }

    fn fixture(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("strata-router-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let app = root.join("app");
        write_file(&app, "index.tsx");
        write_file(&app, "_layout.tsx");
        write_file(&app, "settings.tsx");
        write_file(&app, "(tabs)/feed.tsx");
        write_file(&app, "users/index.tsx");
        write_file(&app, "users/[id].tsx");
        write_file(&app, "files/[...rest].tsx");
        write_file(&app, "notes.md");
        write_file(&app, ".hidden/secret.tsx");
        root
    }

    #[test]
    fn manifest_covers_conventions() {
        let root = fixture("manifest");
        let app = root.join("app");
        let manifest = build_manifest(&app).unwrap();
        let paths: Vec<&str> = manifest
            .routes
            .iter()
            .map(|route| route.path.as_str())
            .collect();
        assert_eq!(
            paths,
            vec![
                "/",
                "/",
                "/feed",
                "/files/*rest",
                "/settings",
                "/users",
                "/users/:id"
            ]
        );
        let user = manifest
            .routes
            .iter()
            .find(|route| route.path == "/users/:id")
            .unwrap();
        assert_eq!(user.file, "users/[id].tsx");
        assert_eq!(
            user.params,
            vec![Param {
                name: "id".to_string(),
                kind: ParamKind::Dynamic
            }]
        );
        let layout = manifest
            .routes
            .iter()
            .find(|route| route.kind == RouteKind::Layout)
            .unwrap();
        assert_eq!(layout.path, "/");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn dts_is_typed_and_static() {
        let root = fixture("dts");
        let manifest = build_manifest(&root.join("app")).unwrap();
        let dts = render_dts(&manifest);
        assert!(dts.contains("'/users/[id]': { id: string }"));
        assert!(dts.contains("'/files/[...rest]': { rest: string[] }"));
        assert!(dts.contains("'/settings': Record<never, never>"));
        assert!(dts.contains("declare module 'strata:routes'"));
        assert!(dts.contains("export function navigate"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn duplicate_pages_and_bad_segments_fail() {
        let root = fixture("dup");
        let app = root.join("app");
        write_file(&app, "(other)/settings.tsx");
        let error = build_manifest(&app).unwrap_err();
        assert!(matches!(error, Error::DuplicateRoute(_)));
        let _ = std::fs::remove_dir_all(&root);

        let root = fixture("badseg");
        let app = root.join("app");
        write_file(&app, "bad/[not valid].tsx");
        let error = build_manifest(&app).unwrap_err();
        assert!(matches!(error, Error::InvalidSegment(_)));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn generate_check_round_trip() {
        let root = fixture("roundtrip");
        let app = root.join("app");
        let out = root.join("gen");
        let written = generate(&app, &out).unwrap();
        assert_eq!(written.len(), 2);
        assert!(check(&app, &out).unwrap().is_empty());
        std::fs::write(out.join("routes.d.ts"), "drifted\n").unwrap();
        assert_eq!(check(&app, &out).unwrap(), vec!["routes.d.ts".to_string()]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_app_dir_is_typed() {
        let error = build_manifest(Path::new("/definitely/not/here")).unwrap_err();
        assert!(matches!(error, Error::MissingAppDir(_)));
    }
}
