//! Deterministic migration reports written next to every lifted spec.

use serde::{Deserialize, Serialize};

/// One parameter after lifting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParamReport {
    pub legacy: String,
    pub spec: String,
    pub status: String,
    pub reason: String,
}

/// One method after lifting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodReport {
    pub legacy_name: String,
    pub spec_name: String,
    pub legacy_return: String,
    pub spec_return: String,
    pub params: Vec<ParamReport>,
    pub thread: String,
    pub is_async: bool,
    pub status: String,
    pub reason: String,
    pub span: (u32, u32),
}

/// The source files used to produce a report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceReport {
    pub types: String,
    pub manifest: String,
    pub facade: String,
}

/// The complete migration report for one module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleReport {
    pub module: String,
    pub package_name: String,
    pub class: String,
    pub platforms: Vec<String>,
    pub interface_name: String,
    pub spec: String,
    pub source: SourceReport,
    pub methods: Vec<MethodReport>,
    pub diagnostics: Vec<String>,
}
