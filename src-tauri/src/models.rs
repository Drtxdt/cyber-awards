use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HonorCategory {
    Messaging,
    Browser,
    Electron,
    Developer,
    Game,
    Cache,
    Large,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EverythingStatus {
    pub available: bool,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HonorItem {
    pub id: String,
    pub name: String,
    pub category: HonorCategory,
    pub count: usize,
    pub paths_sample: Vec<String>,
    pub size_bytes: Option<u64>,
    pub jokes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HonorTotals {
    pub electron_apps: usize,
    pub browsers: usize,
    pub messaging_apps: usize,
    pub developer_tools: usize,
    pub node_versions: usize,
    pub python_environments: usize,
    pub electron_evidence_files: usize,
    pub electron_portable_candidates: usize,
    pub electron_drive_count: usize,
    pub electron_colonization_index: usize,
    pub full_stack_score: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotlightMetric {
    pub id: String,
    pub title: String,
    pub value: String,
    pub subtitle: String,
    pub joke: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HonorReport {
    pub generated_at: String,
    pub categories: BTreeMap<HonorCategory, Vec<HonorItem>>,
    pub totals: HonorTotals,
    pub top_large_items: Vec<HonorItem>,
    pub spotlight_metrics: Vec<SpotlightMetric>,
    pub final_award: String,
    pub easter_egg: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawDebugItem {
    pub path: String,
    pub size_bytes: Option<u64>,
    pub matched_category: Option<HonorCategory>,
    pub matched_rule_id: Option<String>,
    pub matched_rule_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugLargeCandidate {
    pub path: String,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugReport {
    pub schema_version: u32,
    pub generated_at: String,
    pub report: HonorReport,
    pub raw_large_candidates: Vec<RawDebugItem>,
    pub unknown_large_candidates: Vec<DebugLargeCandidate>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinalAward {
    pub title: String,
    pub easter_egg: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexedPath {
    pub path: String,
    pub size_bytes: Option<u64>,
}
