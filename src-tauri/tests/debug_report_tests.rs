use cyber_awards_lib::everything::{build_debug_report, debug_report_file_name};
use cyber_awards_lib::models::{
    DebugLargeCandidate, HonorCategory, HonorItem, HonorReport, HonorTotals, RawDebugItem,
};
use pretty_assertions::assert_eq;
use std::collections::BTreeMap;

#[test]
fn debug_report_keeps_unknown_large_candidates_for_later_rule_work() {
    let report = HonorReport {
        generated_at: "2026-07-06T00:00:00Z".to_string(),
        categories: BTreeMap::from([(
            HonorCategory::Developer,
            vec![HonorItem {
                id: "node".to_string(),
                name: "Node.js".to_string(),
                category: HonorCategory::Developer,
                count: 1,
                paths_sample: vec![r"C:\Program Files\nodejs\node.exe".to_string()],
                size_bytes: Some(1024),
                jokes: vec!["node_modules 一级供应商".to_string()],
            }],
        )]),
        totals: HonorTotals {
            electron_apps: 0,
            browsers: 0,
            messaging_apps: 0,
            developer_tools: 1,
            node_versions: 1,
            python_environments: 0,
            electron_evidence_files: 0,
            electron_portable_candidates: 0,
            electron_drive_count: 0,
            electron_colonization_index: 0,
            full_stack_score: 10,
        },
        top_large_items: vec![],
        spotlight_metrics: vec![],
        final_award: "🏆 Windows 模范居民".to_string(),
        easter_egg: None,
    };
    let raw_large = vec![
        RawDebugItem {
            path: r"D:\Mystery\huge.dat".to_string(),
            size_bytes: Some(2_147_483_648),
            matched_category: None,
            matched_rule_id: None,
            matched_rule_name: None,
        },
        RawDebugItem {
            path: r"C:\Program Files\nodejs\node.exe".to_string(),
            size_bytes: Some(1024),
            matched_category: Some(HonorCategory::Developer),
            matched_rule_id: Some("node".to_string()),
            matched_rule_name: Some("Node.js".to_string()),
        },
    ];

    let debug = build_debug_report(report, raw_large);

    assert_eq!(debug.schema_version, 1);
    assert_eq!(debug.raw_large_candidates.len(), 2);
    assert_eq!(
        debug.unknown_large_candidates,
        vec![DebugLargeCandidate {
            path: r"D:\Mystery\huge.dat".to_string(),
            size_bytes: Some(2_147_483_648),
        }]
    );
    assert!(debug
        .notes
        .iter()
        .any(|note| note.contains("Everything 索引元数据")));
}

#[test]
fn debug_report_file_name_is_windows_safe() {
    let name = debug_report_file_name("2026-07-06T12:34:56.789Z");

    assert_eq!(name, "cyber-awards-debug-2026-07-06T12-34-56-789Z.json");
    assert!(!name.contains(':'));
}
