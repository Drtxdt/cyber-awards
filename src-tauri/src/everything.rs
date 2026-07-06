use crate::awards::generate_final_award;
use crate::classifier::extract_versions;
use crate::models::{
    DebugLargeCandidate, DebugReport, EverythingStatus, HonorCategory, HonorItem, HonorReport,
    HonorTotals, IndexedPath, RawDebugItem, SpotlightMetric,
};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::LazyLock;
use thiserror::Error;
use time::OffsetDateTime;

#[derive(Debug, Clone, serde::Deserialize)]
pub struct SoftwareRule {
    pub id: String,
    pub name: String,
    pub category: HonorCategory,
    pub terms: Vec<String>,
    pub jokes: Vec<String>,
}

pub static SOFTWARE_RULES: LazyLock<Vec<SoftwareRule>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../rules/software_rules.json"))
        .expect("software_rules.json must be valid")
});

#[derive(Debug, Error)]
pub enum EverythingError {
    #[error("检测到您尚未启动 Everything。\n\n为了避免像传统扫描工具一样疯狂读取磁盘，\n本程序需要借助 Everything 的实时索引。\n\n请启动 Everything 后重新点击继续。")]
    Unavailable,
    #[error("Everything 查询失败：{0}")]
    Query(String),
}

pub fn check_everything_status() -> EverythingStatus {
    match EverythingClient::load().and_then(|client| client.is_ready()) {
        Ok(true) => EverythingStatus {
            available: true,
            message: None,
        },
        _ => EverythingStatus {
            available: false,
            message: Some(
                "检测到您尚未启动 Everything。\n\n为了避免像传统扫描工具一样疯狂读取磁盘，\n本程序需要借助 Everything 的实时索引。\n\n请启动 Everything 后重新点击继续。"
                    .to_string(),
            ),
        },
    }
}

pub fn build_category_search(category: HonorCategory, rules: &[SoftwareRule]) -> String {
    let terms = rules
        .iter()
        .filter(|rule| rule.category == category)
        .flat_map(|rule| rule.terms.iter())
        .map(|term| format!("\"{}\"", term.replace('"', "")))
        .collect::<Vec<_>>();

    format!("({})", terms.join(" | "))
}

pub fn build_electron_broad_search() -> String {
    [
        r#""resources\app.asar""#,
        r#""app.asar.unpacked""#,
        r#""electron.exe""#,
        r#""chrome_100_percent.pak""#,
        r#""chrome_200_percent.pak""#,
        r#""locales\zh-CN.pak""#,
    ]
    .join(" | ")
}

pub fn collect_honor_report() -> Result<HonorReport, EverythingError> {
    let client = EverythingClient::load()?;
    if !client.is_ready()? {
        return Err(EverythingError::Unavailable);
    }

    let mut categories: BTreeMap<HonorCategory, Vec<HonorItem>> = BTreeMap::new();
    let mut all_paths = Vec::new();
    for rule in SOFTWARE_RULES.iter() {
        let search = rule
            .terms
            .iter()
            .map(|term| format!("\"{}\"", term))
            .collect::<Vec<_>>()
            .join(" | ");
        let results = client.query(&format!("({})", search), 80)?;
        if results.is_empty() {
            continue;
        }

        all_paths.extend(results.iter().map(|item| item.path.clone()));
        let total_size = results
            .iter()
            .filter_map(|result| result.size_bytes)
            .fold(0_u64, u64::saturating_add);
        let item = HonorItem {
            id: rule.id.to_string(),
            name: rule.name.to_string(),
            category: rule.category,
            count: results.len(),
            paths_sample: results
                .iter()
                .take(5)
                .map(|item| item.path.clone())
                .collect(),
            size_bytes: (total_size > 0).then_some(total_size),
            jokes: rule.jokes.iter().map(|joke| joke.to_string()).collect(),
        };
        categories.entry(rule.category).or_default().push(item);
    }

    let electron_evidence = client.query(&format!("({})", build_electron_broad_search()), 500)?;
    let electron_roots = electron_app_roots_from_evidence(&electron_evidence);
    append_electron_evidence_items(&mut categories, &electron_roots, &electron_evidence);

    let top_large_items = collect_large_items(&client)?;
    let largest_electron_size = categories
        .get(&HonorCategory::Electron)
        .into_iter()
        .flatten()
        .filter_map(|item| item.size_bytes)
        .max();
    let node_versions = extract_versions(
        &all_paths
            .iter()
            .filter(|path| path.to_ascii_lowercase().contains("node"))
            .cloned()
            .collect::<Vec<_>>(),
    )
    .len();
    let python_environments = extract_versions(
        &all_paths
            .iter()
            .filter(|path| {
                let lower = path.to_ascii_lowercase();
                lower.contains("python") || lower.contains("conda")
            })
            .cloned()
            .collect::<Vec<_>>(),
    )
    .len();

    let totals = HonorTotals {
        electron_apps: count_category(&categories, HonorCategory::Electron),
        browsers: count_category(&categories, HonorCategory::Browser),
        messaging_apps: count_category(&categories, HonorCategory::Messaging),
        developer_tools: count_category(&categories, HonorCategory::Developer),
        node_versions,
        python_environments,
        electron_evidence_files: electron_evidence.len(),
        electron_portable_candidates: count_portable_electron_candidates(&electron_roots),
        electron_drive_count: count_electron_drives(&electron_roots),
        electron_colonization_index: electron_colonization_index(
            count_category(&categories, HonorCategory::Electron),
            electron_evidence.len(),
            count_electron_drives(&electron_roots),
        ),
        full_stack_score: full_stack_score(&categories, node_versions, python_environments),
    };
    let electron_total_size = category_total_size(&categories, HonorCategory::Electron);
    let cache_total_size = category_total_size(&categories, HonorCategory::Cache);
    let large_total_size = total_item_size(&top_large_items);
    let report_total_size = total_categories_size(&categories).saturating_add(large_total_size);
    let spotlight_metrics = build_electron_spotlight_metrics(
        &totals,
        largest_electron_size,
        nonzero_size(electron_total_size),
        nonzero_size(cache_total_size),
        nonzero_size(large_total_size),
        nonzero_size(report_total_size),
    );
    let full_stack_suite = has_rules(
        &categories,
        &[
            "node", "rust", "go", "python", "docker", "wsl", "git", "java",
        ],
    );
    let award = generate_final_award(
        totals.developer_tools,
        totals.electron_apps,
        totals.node_versions,
        totals.python_environments,
        full_stack_suite,
    );

    Ok(HonorReport {
        generated_at: OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap_or_else(|_| "2026-07-06T00:00:00Z".to_string()),
        categories,
        totals,
        top_large_items,
        spotlight_metrics,
        final_award: award.title,
        easter_egg: award.easter_egg,
    })
}

pub fn collect_debug_report() -> Result<DebugReport, EverythingError> {
    let client = EverythingClient::load()?;
    if !client.is_ready()? {
        return Err(EverythingError::Unavailable);
    }
    let report = collect_honor_report()?;
    let raw_large = collect_raw_large_debug_items(&client)?;
    Ok(build_debug_report(report, raw_large))
}

pub fn export_debug_report_file() -> Result<PathBuf, EverythingError> {
    let debug_report = collect_debug_report()?;
    let file_name = debug_report_file_name(&debug_report.generated_at);
    let path = debug_export_dir().join(file_name);
    let content = serde_json::to_string_pretty(&debug_report)
        .map_err(|error| EverythingError::Query(format!("调试报告 JSON 序列化失败：{error}")))?;
    std::fs::write(&path, content)
        .map_err(|error| EverythingError::Query(format!("调试报告写入失败：{error}")))?;
    Ok(path)
}

pub fn debug_report_file_name(generated_at: &str) -> String {
    let safe = generated_at
        .chars()
        .map(|ch| match ch {
            ':' | '.' | '\\' | '/' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            _ => ch,
        })
        .collect::<String>();
    format!("cyber-awards-debug-{safe}.json")
}

pub fn build_debug_report(
    report: HonorReport,
    raw_large_candidates: Vec<RawDebugItem>,
) -> DebugReport {
    let unknown_large_candidates = raw_large_candidates
        .iter()
        .filter(|item| item.matched_category.is_none())
        .map(|item| DebugLargeCandidate {
            path: item.path.clone(),
            size_bytes: item.size_bytes,
        })
        .collect();

    DebugReport {
        schema_version: 1,
        generated_at: OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap_or_else(|_| "2026-07-06T00:00:00Z".to_string()),
        report,
        raw_large_candidates,
        unknown_large_candidates,
        notes: vec![
            "本调试报告只包含 Everything 索引元数据和本程序分类结果，不包含文件内容。".to_string(),
            "unknownLargeCandidates 可用于人工判断后续是否加入正式娱乐规则。".to_string(),
            "请不要把本报告用于删除、清理、卸载或优化建议。".to_string(),
        ],
    }
}

pub fn electron_app_roots_from_evidence(evidence: &[IndexedPath]) -> Vec<String> {
    let mut roots = BTreeSet::new();
    for item in evidence {
        if let Some(root) = electron_root_from_path(&item.path) {
            roots.insert(root);
        }
    }
    roots.into_iter().collect()
}

pub fn count_electron_drives(roots: &[String]) -> usize {
    roots
        .iter()
        .filter_map(|path| {
            let bytes = path.as_bytes();
            (bytes.len() >= 2 && bytes[1] == b':').then(|| path[..1].to_ascii_uppercase())
        })
        .collect::<BTreeSet<_>>()
        .len()
}

pub fn count_portable_electron_candidates(roots: &[String]) -> usize {
    roots
        .iter()
        .filter(|path| {
            let lower = path.to_ascii_lowercase();
            !lower.contains(r"\program files\")
                && !lower.contains(r"\program files (x86)\")
                && !lower.contains(r"\windowsapps\")
                && !lower.contains(r"\appdata\local\programs\")
        })
        .count()
}

pub fn electron_display_name_from_root(root: &str) -> String {
    let lower = root.to_ascii_lowercase();
    for (needle, name) in [
        ("notion", "Notion"),
        ("typora", "Typora"),
        ("figma", "Figma"),
        ("microsoft vs code", "VS Code"),
        ("visual studio code", "VS Code"),
        ("cursor", "Cursor"),
        ("discord", "Discord"),
        ("obsidian", "Obsidian"),
        ("postman", "Postman"),
        ("slack", "Slack"),
        ("microsoft teams", "Teams"),
        ("teams", "Teams"),
        ("wechatdevtools", "微信开发者工具"),
        ("wechatwebdevtools", "微信开发者工具"),
        ("微信开发者工具", "微信开发者工具"),
        ("bitwarden", "Bitwarden"),
        ("1password", "1Password"),
    ] {
        if lower.contains(needle) {
            return name.to_string();
        }
    }

    root.rsplit(['\\', '/'])
        .find(|segment| electron_name_segment_is_app_like(segment))
        .unwrap_or("Electron 荣誉候选")
        .to_string()
}

pub fn build_electron_spotlight_metrics(
    totals: &HonorTotals,
    largest_electron_size: Option<u64>,
    electron_total_size: Option<u64>,
    cache_total_size: Option<u64>,
    large_total_size: Option<u64>,
    report_total_size: Option<u64>,
) -> Vec<SpotlightMetric> {
    let cache_ratio = cache_total_size
        .zip(report_total_size)
        .filter(|(_, total)| *total > 0)
        .map(|(cache, total)| ((cache as f64 / total as f64) * 100.0).floor() as usize);

    vec![
        SpotlightMetric {
            id: "electron-colonization".to_string(),
            title: "Chrome 内核殖民指数".to_string(),
            value: format!("{}%", totals.electron_colonization_index),
            subtitle: format!(
                "{} 位 Electron 嘉宾，{} 条结构线索",
                totals.electron_apps, totals.electron_evidence_files
            ),
            joke: "浏览器内核代表团已经铺开红毯。".to_string(),
        },
        SpotlightMetric {
            id: "electron-drives".to_string(),
            title: "Electron 跨盘远征军".to_string(),
            value: format!("{} 盘", totals.electron_drive_count),
            subtitle: "Everything 索引内的盘符分布".to_string(),
            joke: "不止 C 盘，荣誉火种已经巡游多地。".to_string(),
        },
        SpotlightMetric {
            id: "electron-portable".to_string(),
            title: "便携版游击队".to_string(),
            value: format!("{} 队", totals.electron_portable_candidates),
            subtitle: "非典型安装位置的 Electron 候选".to_string(),
            joke: "他们不占主席台，但总能准时出现在会场。".to_string(),
        },
        SpotlightMetric {
            id: "full-stack-score".to_string(),
            title: "开发环境齐全度".to_string(),
            value: format!("{}%", totals.full_stack_score),
            subtitle: format!(
                "开发环境 {} 套，Node {} 个版本，Python {} 个环境",
                totals.developer_tools, totals.node_versions, totals.python_environments
            ),
            joke: "这不是电脑，这是工程实践纪念馆。".to_string(),
        },
        SpotlightMetric {
            id: "largest-electron".to_string(),
            title: "最大 Electron 荣誉候选".to_string(),
            value: largest_electron_size
                .map(format_bytes)
                .unwrap_or_else(|| "待揭晓".to_string()),
            subtitle: "只展示 Everything 索引元数据，不做任何处理".to_string(),
            joke: "体型不是问题，气场才是重点。".to_string(),
        },
        SpotlightMetric {
            id: "electron-total-size".to_string(),
            title: "Electron 家族占地面积".to_string(),
            value: electron_total_size
                .map(format_bytes)
                .unwrap_or_else(|| "待统计".to_string()),
            subtitle: "已识别 Electron 项目的合计体积".to_string(),
            joke: "他们说自己只是应用，硬盘说这是住宅小区。".to_string(),
        },
        SpotlightMetric {
            id: "cache-total-size".to_string(),
            title: "缓存后勤总吨位".to_string(),
            value: cache_total_size
                .map(format_bytes)
                .unwrap_or_else(|| "待统计".to_string()),
            subtitle: "缓存类荣誉的合计体积".to_string(),
            joke: "后勤部不站 C 位，但一卡车一卡车进场。".to_string(),
        },
        SpotlightMetric {
            id: "large-total-size".to_string(),
            title: "巨型嘉宾压轴吨位".to_string(),
            value: large_total_size
                .map(format_bytes)
                .unwrap_or_else(|| "待统计".to_string()),
            subtitle: "巨型荣誉展示区的合计体积".to_string(),
            joke: "压轴嘉宾没有台词，只有压强。".to_string(),
        },
        SpotlightMetric {
            id: "report-total-size".to_string(),
            title: "荣誉总占地面积".to_string(),
            value: report_total_size
                .map(format_bytes)
                .unwrap_or_else(|| "待统计".to_string()),
            subtitle: "本次可统计荣誉项目体积合计".to_string(),
            joke: "这不是扫描结果，这是磁盘春晚场馆规划图。".to_string(),
        },
        SpotlightMetric {
            id: "cache-share".to_string(),
            title: "缓存后勤占比".to_string(),
            value: cache_ratio
                .map(|ratio| format!("{ratio}%"))
                .unwrap_or_else(|| "待统计".to_string()),
            subtitle: "缓存体积占可统计荣誉总量".to_string(),
            joke: "幕后人员太多，主持人开始怀疑谁才是主角。".to_string(),
        },
    ]
}

fn append_electron_evidence_items(
    categories: &mut BTreeMap<HonorCategory, Vec<HonorItem>>,
    roots: &[String],
    evidence: &[IndexedPath],
) {
    let existing = categories
        .get(&HonorCategory::Electron)
        .into_iter()
        .flatten()
        .flat_map(|item| item.paths_sample.iter())
        .map(|path| path.to_ascii_lowercase())
        .collect::<Vec<_>>();

    let mut evidence_items = Vec::new();
    for (index, root) in roots.iter().enumerate() {
        let lower_root = root.to_ascii_lowercase();
        if existing
            .iter()
            .any(|path| path.contains(&lower_root) || lower_root.contains(path))
        {
            continue;
        }
        let related = evidence
            .iter()
            .filter(|item| item.path.to_ascii_lowercase().starts_with(&lower_root))
            .collect::<Vec<_>>();
        let total_size = related
            .iter()
            .filter_map(|item| item.size_bytes)
            .fold(0_u64, u64::saturating_add);
        evidence_items.push(HonorItem {
            id: format!("electron-evidence-{}", index + 1),
            name: electron_display_name_from_root(root),
            category: HonorCategory::Electron,
            count: related.len().max(1),
            paths_sample: vec![root.clone()],
            size_bytes: (total_size > 0).then_some(total_size),
            jokes: vec!["从 app.asar 和 Chromium 礼花里发现的隐藏嘉宾。".to_string()],
        });
    }

    categories
        .entry(HonorCategory::Electron)
        .or_default()
        .extend(evidence_items);
}

fn electron_root_from_path(path: &str) -> Option<String> {
    let lower = path.to_ascii_lowercase();
    for marker in [
        r"\resources\app.asar",
        r"\resources\app.asar.unpacked",
        r"\electron.exe",
        r"\chrome_100_percent.pak",
        r"\chrome_200_percent.pak",
        r"\locales\zh-cn.pak",
    ] {
        if let Some(index) = lower.find(marker) {
            return Some(path[..index].to_string());
        }
    }
    None
}

fn electron_colonization_index(apps: usize, evidence_files: usize, drives: usize) -> usize {
    (apps.saturating_mul(8) + evidence_files.saturating_mul(1) + drives.saturating_mul(9)).min(99)
}

fn full_stack_score(
    categories: &BTreeMap<HonorCategory, Vec<HonorItem>>,
    node_versions: usize,
    python_environments: usize,
) -> usize {
    let base = count_category(categories, HonorCategory::Developer).saturating_mul(7);
    (base + node_versions.saturating_mul(3) + python_environments.saturating_mul(3)).min(99)
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value >= 10.0 {
        format!("{:.0} {}", value, UNITS[unit])
    } else {
        format!("{:.1} {}", value, UNITS[unit])
    }
}

fn count_category(
    categories: &BTreeMap<HonorCategory, Vec<HonorItem>>,
    category: HonorCategory,
) -> usize {
    categories.get(&category).map_or(0, Vec::len)
}

fn total_categories_size(categories: &BTreeMap<HonorCategory, Vec<HonorItem>>) -> u64 {
    categories
        .values()
        .map(|items| total_item_size(items))
        .sum()
}

fn category_total_size(
    categories: &BTreeMap<HonorCategory, Vec<HonorItem>>,
    category: HonorCategory,
) -> u64 {
    categories
        .get(&category)
        .map_or(0, |items| total_item_size(items))
}

fn total_item_size(items: &[HonorItem]) -> u64 {
    items
        .iter()
        .filter_map(|item| item.size_bytes)
        .fold(0_u64, u64::saturating_add)
}

fn nonzero_size(bytes: u64) -> Option<u64> {
    (bytes > 0).then_some(bytes)
}

fn has_rules(categories: &BTreeMap<HonorCategory, Vec<HonorItem>>, ids: &[&str]) -> bool {
    let existing = categories
        .values()
        .flatten()
        .map(|item| item.id.as_str())
        .collect::<BTreeSet<_>>();
    ids.iter().all(|id| existing.contains(id))
}

fn electron_name_segment_is_app_like(segment: &&str) -> bool {
    let value = segment.trim();
    if value.is_empty() {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "app"
            | "bin"
            | "cef"
            | "lib"
            | "libs"
            | "locales"
            | "resources"
            | "runtime"
            | "x64"
            | "x86"
            | "win32"
            | "windows"
            | "current"
    ) {
        return false;
    }
    if lower.starts_with("app-") || lower.ends_with(".dll") || lower.ends_with(".exe") {
        return false;
    }
    !lower
        .chars()
        .all(|ch| ch.is_ascii_digit() || matches!(ch, '.' | '-' | '_' | 'v'))
}

fn collect_large_items(client: &EverythingClient) -> Result<Vec<HonorItem>, EverythingError> {
    let mut results = client.query("size:>512mb", 20)?;
    results.sort_by_key(|item| std::cmp::Reverse(item.size_bytes.unwrap_or(0)));
    Ok(results
        .into_iter()
        .take(20)
        .enumerate()
        .map(|(index, result)| HonorItem {
            id: format!("large-{}", index + 1),
            name: result
                .path
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or("荣誉文件")
                .to_string(),
            category: HonorCategory::Large,
            count: 1,
            paths_sample: vec![result.path],
            size_bytes: result.size_bytes,
            jokes: vec!["巨型荣誉代表，静静展示，不做任何处理。".to_string()],
        })
        .collect())
}

fn collect_raw_large_debug_items(
    client: &EverythingClient,
) -> Result<Vec<RawDebugItem>, EverythingError> {
    let mut results = client.query("size:>256mb", 200)?;
    results.sort_by_key(|item| std::cmp::Reverse(item.size_bytes.unwrap_or(0)));
    Ok(results
        .into_iter()
        .map(|item| {
            let matched = match_rule_for_path(&item.path);
            RawDebugItem {
                path: item.path,
                size_bytes: item.size_bytes,
                matched_category: matched.map(|rule| rule.category),
                matched_rule_id: matched.map(|rule| rule.id.to_string()),
                matched_rule_name: matched.map(|rule| rule.name.to_string()),
            }
        })
        .collect())
}

fn match_rule_for_path(path: &str) -> Option<&'static SoftwareRule> {
    let lower = path.to_ascii_lowercase();
    SOFTWARE_RULES
        .iter()
        .filter_map(|rule| {
            rule.terms
                .iter()
                .filter(|term| lower.contains(term.as_str()))
                .map(|term| (term.len(), rule))
                .max_by_key(|(len, _)| *len)
        })
        .max_by_key(|(len, _)| *len)
        .map(|(_, rule)| rule)
}

fn debug_export_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .map(|home| home.join("Downloads"))
        .filter(|path| path.is_dir())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|home| home.join("Downloads"))
                .filter(|path| path.is_dir())
        })
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(windows)]
struct EverythingClient {
    library: libloading::Library,
}

#[cfg(windows)]
impl EverythingClient {
    fn load() -> Result<Self, EverythingError> {
        let candidates = dll_candidates();
        for candidate in candidates {
            if let Ok(library) = unsafe { libloading::Library::new(&candidate) } {
                return Ok(Self { library });
            }
        }
        unsafe { libloading::Library::new("Everything64.dll") }
            .or_else(|_| unsafe { libloading::Library::new("Everything32.dll") })
            .map(|library| Self { library })
            .map_err(|_| EverythingError::Unavailable)
    }

    fn is_ready(&self) -> Result<bool, EverythingError> {
        unsafe {
            let is_db_loaded: libloading::Symbol<unsafe extern "system" fn() -> i32> = self
                .library
                .get(b"Everything_IsDBLoaded\0")
                .map_err(|_| EverythingError::Unavailable)?;
            Ok(is_db_loaded() != 0)
        }
    }

    fn query(&self, search: &str, max: u32) -> Result<Vec<IndexedPath>, EverythingError> {
        unsafe {
            let set_search: libloading::Symbol<unsafe extern "system" fn(*const u16)> =
                self.symbol(b"Everything_SetSearchW\0")?;
            let set_request_flags: libloading::Symbol<unsafe extern "system" fn(u32)> =
                self.symbol(b"Everything_SetRequestFlags\0")?;
            let set_max: libloading::Symbol<unsafe extern "system" fn(u32)> =
                self.symbol(b"Everything_SetMax\0")?;
            let query: libloading::Symbol<unsafe extern "system" fn(i32) -> i32> =
                self.symbol(b"Everything_QueryW\0")?;
            let get_num_results: libloading::Symbol<unsafe extern "system" fn() -> u32> =
                self.symbol(b"Everything_GetNumResults\0")?;
            let get_full_path: libloading::Symbol<
                unsafe extern "system" fn(u32, *mut u16, u32) -> u32,
            > = self.symbol(b"Everything_GetResultFullPathNameW\0")?;
            let get_size: libloading::Symbol<unsafe extern "system" fn(u32, *mut i64) -> i32> =
                self.symbol(b"Everything_GetResultSize\0")?;

            let wide = to_wide(search);
            set_search(wide.as_ptr());
            set_request_flags(0x0000_0001 | 0x0000_0002 | 0x0000_0010);
            set_max(max);

            if query(1) == 0 {
                return Err(EverythingError::Query(
                    "Everything IPC 未返回结果".to_string(),
                ));
            }

            let count = get_num_results().min(max);
            let mut items = Vec::with_capacity(count as usize);
            for index in 0..count {
                let mut buffer = vec![0_u16; 32_768];
                let copied = get_full_path(index, buffer.as_mut_ptr(), buffer.len() as u32);
                let len = copied as usize;
                let path = String::from_utf16_lossy(&buffer[..len.min(buffer.len())]);
                let mut raw_size = 0_i64;
                let size_bytes = (get_size(index, &mut raw_size as *mut i64) != 0 && raw_size >= 0)
                    .then_some(raw_size as u64);
                if !path.is_empty() {
                    items.push(IndexedPath { path, size_bytes });
                }
            }
            Ok(items)
        }
    }

    unsafe fn symbol<T>(&self, name: &[u8]) -> Result<libloading::Symbol<'_, T>, EverythingError> {
        self.library.get(name).map_err(|_| {
            EverythingError::Query(format!(
                "Everything SDK 缺少函数 {}",
                String::from_utf8_lossy(name)
            ))
        })
    }
}

#[cfg(not(windows))]
struct EverythingClient;

#[cfg(not(windows))]
impl EverythingClient {
    fn load() -> Result<Self, EverythingError> {
        Err(EverythingError::Unavailable)
    }

    fn is_ready(&self) -> Result<bool, EverythingError> {
        Ok(false)
    }

    fn query(&self, _search: &str, _max: u32) -> Result<Vec<IndexedPath>, EverythingError> {
        Err(EverythingError::Unavailable)
    }
}

#[cfg(windows)]
fn dll_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("Everything64.dll"));
            candidates.push(dir.join("Everything32.dll"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("Everything64.dll"));
        candidates.push(cwd.join("Everything32.dll"));
        candidates.push(
            cwd.join("src-tauri")
                .join("assets")
                .join("Everything64.dll"),
        );
        candidates.push(
            cwd.join("src-tauri")
                .join("assets")
                .join("Everything32.dll"),
        );
        candidates.push(
            cwd.join("src-tauri")
                .join("assets")
                .join("dll")
                .join("Everything64.dll"),
        );
        candidates.push(
            cwd.join("src-tauri")
                .join("assets")
                .join("dll")
                .join("Everything32.dll"),
        );
    }
    candidates.push(PathBuf::from(
        r"C:\Program Files\Everything\Everything64.dll",
    ));
    candidates.push(PathBuf::from(
        r"C:\Program Files (x86)\Everything\Everything32.dll",
    ));
    candidates
}

#[cfg(windows)]
fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[allow(dead_code)]
type EverythingVoid = *mut c_void;
