use cyber_awards_lib::everything::{
    build_electron_spotlight_metrics, count_electron_drives, count_portable_electron_candidates,
    electron_app_roots_from_evidence, electron_display_name_from_root, SOFTWARE_RULES,
};
use cyber_awards_lib::models::{HonorCategory, HonorTotals, IndexedPath};
use pretty_assertions::assert_eq;

#[test]
fn expanded_rules_classify_more_electron_apps() {
    let electron_names = SOFTWARE_RULES
        .iter()
        .filter(|rule| rule.category == HonorCategory::Electron)
        .map(|rule| rule.name.as_str())
        .collect::<Vec<_>>();

    assert!(electron_names.contains(&"Notion"));
    assert!(electron_names.contains(&"Typora"));
    assert!(electron_names.contains(&"微信开发者工具"));
    assert!(electron_names.contains(&"Slack"));
    assert!(electron_names.contains(&"Teams"));
    assert!(electron_names.contains(&"Figma"));
}

#[test]
fn electron_evidence_collapses_files_to_app_roots_across_drives() {
    let evidence = vec![
        IndexedPath {
            path: r"C:\Users\me\AppData\Local\Programs\Notion\resources\app.asar".to_string(),
            size_bytes: Some(10),
        },
        IndexedPath {
            path: r"C:\Users\me\AppData\Local\Programs\Notion\locales\zh-CN.pak".to_string(),
            size_bytes: Some(20),
        },
        IndexedPath {
            path: r"D:\Tools\Typora\resources\app.asar".to_string(),
            size_bytes: Some(30),
        },
        IndexedPath {
            path: r"E:\Portable\Figma\electron.exe".to_string(),
            size_bytes: Some(40),
        },
    ];

    let roots = electron_app_roots_from_evidence(&evidence);

    assert_eq!(
        roots,
        vec![
            r"C:\Users\me\AppData\Local\Programs\Notion".to_string(),
            r"D:\Tools\Typora".to_string(),
            r"E:\Portable\Figma".to_string(),
        ]
    );
    assert_eq!(count_electron_drives(&roots), 3);
    assert_eq!(count_portable_electron_candidates(&roots), 2);
}

#[test]
fn electron_display_name_prefers_app_names_over_versions_and_runtime_bits() {
    assert_eq!(
        electron_display_name_from_root(r"D:\Tools\Figma\CEF\118.0.5993.159\lib"),
        "Figma"
    );
    assert_eq!(
        electron_display_name_from_root(r"C:\Users\me\AppData\Local\Programs\Notion\resources"),
        "Notion"
    );
    assert_eq!(
        electron_display_name_from_root(r"E:\Portable\Strange Desk\app-3.2.1\resources"),
        "Strange Desk"
    );
}

#[test]
fn spotlight_metrics_turn_totals_into_fun_cards() {
    let totals = HonorTotals {
        electron_apps: 8,
        browsers: 4,
        messaging_apps: 5,
        developer_tools: 12,
        node_versions: 6,
        python_environments: 3,
        electron_evidence_files: 37,
        electron_portable_candidates: 4,
        electron_drive_count: 3,
        electron_colonization_index: 91,
        full_stack_score: 88,
    };

    let metrics = build_electron_spotlight_metrics(
        &totals,
        Some(1_610_612_736),
        Some(2_147_483_648),
        Some(1_073_741_824),
        Some(3_221_225_472),
        Some(8_589_934_592),
    );

    assert_eq!(metrics[0].title, "Chrome 内核殖民指数");
    assert_eq!(metrics[0].value, "91%");
    assert_eq!(metrics[1].title, "Electron 跨盘远征军");
    assert_eq!(metrics[1].value, "3 盘");
    assert_eq!(metrics[2].title, "便携版游击队");
    assert_eq!(metrics[2].value, "4 队");
    assert_eq!(metrics[4].title, "最大 Electron 荣誉候选");
    assert_eq!(metrics[4].value, "1.5 GB");
    assert_eq!(metrics[5].title, "Electron 家族占地面积");
    assert_eq!(metrics[5].value, "2.0 GB");
    assert_eq!(metrics[6].title, "缓存后勤总吨位");
    assert_eq!(metrics[6].value, "1.0 GB");
    assert_eq!(metrics[8].title, "荣誉总占地面积");
    assert_eq!(metrics[8].value, "8.0 GB");
    assert_eq!(metrics[9].title, "缓存后勤占比");
    assert_eq!(metrics[9].value, "12%");
}
