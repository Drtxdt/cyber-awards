use crate::awards::generate_final_award;
use crate::classifier::extract_versions;
use crate::models::{
    DebugLargeCandidate, DebugReport, EverythingStatus, HonorCategory, HonorItem, HonorReport,
    HonorTotals, IndexedPath, RawDebugItem, SpotlightMetric,
};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::c_void;
use std::path::PathBuf;
use thiserror::Error;
use time::OffsetDateTime;

#[derive(Debug, Clone, Copy)]
pub struct SoftwareRule {
    pub id: &'static str,
    pub name: &'static str,
    pub category: HonorCategory,
    pub terms: &'static [&'static str],
    pub jokes: &'static [&'static str],
}

pub const SOFTWARE_RULES: &[SoftwareRule] = &[
    SoftwareRule {
        id: "wechat",
        name: "微信",
        category: HonorCategory::Messaging,
        terms: &["wechat.exe", "weixin"],
        jokes: &["聊天记录已达到考古价值。"],
    },
    SoftwareRule {
        id: "qq",
        name: "QQ / TIM",
        category: HonorCategory::Messaging,
        terms: &["qq.exe", "tim.exe", "tencent\\qq"],
        jokes: &["青春没有售价，QQ 空间仍在放假。"],
    },
    SoftwareRule {
        id: "dingtalk",
        name: "钉钉",
        category: HonorCategory::Messaging,
        terms: &["dingtalk.exe"],
        jokes: &["组织架构向您发来贺电。"],
    },
    SoftwareRule {
        id: "lark",
        name: "飞书",
        category: HonorCategory::Messaging,
        terms: &["lark.exe", "feishu.exe"],
        jokes: &["协作文档已经准备好为您鼓掌。"],
    },
    SoftwareRule {
        id: "telegram",
        name: "Telegram",
        category: HonorCategory::Messaging,
        terms: &["telegram.exe"],
        jokes: &["全球消息网络授予您在线居民称号。"],
    },
    SoftwareRule {
        id: "chrome",
        name: "Chrome",
        category: HonorCategory::Browser,
        terms: &["chrome.exe", "google\\chrome"],
        jokes: &["Chrome 在您的电脑已经完成殖民。"],
    },
    SoftwareRule {
        id: "edge",
        name: "Edge",
        category: HonorCategory::Browser,
        terms: &["msedge.exe", "microsoft\\edge"],
        jokes: &["系统自带选手也参加了颁奖典礼。"],
    },
    SoftwareRule {
        id: "firefox",
        name: "Firefox",
        category: HonorCategory::Browser,
        terms: &["firefox.exe", "mozilla firefox"],
        jokes: &["古典浏览器精神仍在燃烧。"],
    },
    SoftwareRule {
        id: "vscode",
        name: "VSCode",
        category: HonorCategory::Electron,
        terms: &["code.exe", "microsoft vs code"],
        jokes: &["浏览器，也是 IDE。"],
    },
    SoftwareRule {
        id: "cursor",
        name: "Cursor",
        category: HonorCategory::Electron,
        terms: &["cursor.exe"],
        jokes: &["AI 工位已在您的电脑登记入住。"],
    },
    SoftwareRule {
        id: "discord",
        name: "Discord",
        category: HonorCategory::Electron,
        terms: &["discord.exe"],
        jokes: &["语音频道宣布您获得在线勋章。"],
    },
    SoftwareRule {
        id: "obsidian",
        name: "Obsidian",
        category: HonorCategory::Electron,
        terms: &["obsidian.exe"],
        jokes: &["第二大脑已为第一大脑热烈鼓掌。"],
    },
    SoftwareRule {
        id: "postman",
        name: "Postman",
        category: HonorCategory::Electron,
        terms: &["postman.exe"],
        jokes: &["接口宇宙向您投递了一封感谢信。"],
    },
    SoftwareRule {
        id: "notion",
        name: "Notion",
        category: HonorCategory::Electron,
        terms: &["notion.exe", "\\notion\\resources\\app.asar"],
        jokes: &["知识库主席台已经摆好奖状。"],
    },
    SoftwareRule {
        id: "typora",
        name: "Typora",
        category: HonorCategory::Electron,
        terms: &["typora.exe", "\\typora\\resources\\app.asar"],
        jokes: &["Markdown 红毯正式铺开。"],
    },
    SoftwareRule {
        id: "wechat-devtools",
        name: "微信开发者工具",
        category: HonorCategory::Electron,
        terms: &["wechatdevtools.exe", "微信开发者工具", "weappide"],
        jokes: &["小程序评审团宣布您通过初审。"],
    },
    SoftwareRule {
        id: "slack",
        name: "Slack",
        category: HonorCategory::Electron,
        terms: &["slack.exe", "\\slack\\resources\\app.asar"],
        jokes: &["频道掌声已发送到全员。"],
    },
    SoftwareRule {
        id: "teams",
        name: "Teams",
        category: HonorCategory::Electron,
        terms: &["teams.exe", "msteams.exe", "\\teams\\current"],
        jokes: &["会议室正在为您自动鼓掌。"],
    },
    SoftwareRule {
        id: "figma",
        name: "Figma",
        category: HonorCategory::Electron,
        terms: &["figma.exe", "\\figma\\resources\\app.asar"],
        jokes: &["设计稿代表团申请上台领奖。"],
    },
    SoftwareRule {
        id: "bitwarden",
        name: "Bitwarden",
        category: HonorCategory::Electron,
        terms: &["bitwarden.exe", "\\bitwarden\\resources\\app.asar"],
        jokes: &["密码保管处向您递交锦旗。"],
    },
    SoftwareRule {
        id: "onepassword",
        name: "1Password",
        category: HonorCategory::Electron,
        terms: &["1password.exe", "\\1password\\resources\\app.asar"],
        jokes: &["保险柜代表团保持低调入场。"],
    },
    SoftwareRule {
        id: "node",
        name: "Node.js",
        category: HonorCategory::Developer,
        terms: &["node.exe", "nodejs", "node-v"],
        jokes: &["恭喜您成为 node_modules 一级供应商。"],
    },
    SoftwareRule {
        id: "rust",
        name: "Rust / Cargo",
        category: HonorCategory::Developer,
        terms: &["rustc.exe", "cargo.exe", ".cargo"],
        jokes: &["恭喜获得《编译器战略合作伙伴》。"],
    },
    SoftwareRule {
        id: "go",
        name: "Go",
        category: HonorCategory::Developer,
        terms: &["go.exe", "\\go\\bin"],
        jokes: &["协程方阵已经开始排队入场。"],
    },
    SoftwareRule {
        id: "python",
        name: "Python",
        category: HonorCategory::Developer,
        terms: &["python.exe", "conda.exe", "miniforge", "anaconda"],
        jokes: &["环境数量具有科研展示价值。"],
    },
    SoftwareRule {
        id: "docker",
        name: "Docker",
        category: HonorCategory::Developer,
        terms: &["docker.exe", "docker desktop", "docker_data.vhdx", "\\docker-wsl\\"],
        jokes: &["您的电脑里可能已经住着几台 Ubuntu。"],
    },
    SoftwareRule {
        id: "wsl",
        name: "WSL",
        category: HonorCategory::Developer,
        terms: &["wsl.exe", "ubuntu.exe", "debian.exe", "\\wsl\\", "ext4.vhdx", "\\windowsapps\\canonicalgrouplimited"],
        jokes: &["Windows 与 Linux 在此握手言欢。"],
    },
    SoftwareRule {
        id: "virtual-machines",
        name: "虚拟机联合代表队",
        category: HonorCategory::Developer,
        terms: &["\\virtual machines\\", ".vmdk", ".vmem", "vmware\\installercache"],
        jokes: &["一台电脑开大会，里面还坐着好几台电脑。"],
    },
    SoftwareRule {
        id: "ai-toolkit",
        name: "AI 炼丹炉",
        category: HonorCategory::Developer,
        terms: &[
            "ggml-",
            "whisper.cpp",
            "rknn-toolkit",
            "libtorch",
            "torch_cuda",
            "torch\\lib",
            "tensorflow\\python\\_pywrap",
        ],
        jokes: &["显卡还没上台，CUDA 先把红毯铺满了。"],
    },
    SoftwareRule {
        id: "raspberry-pi",
        name: "树莓派外派办事处",
        category: HonorCategory::Developer,
        terms: &["raspberry pi imager", "raspberry pi\\imager", "lastdownload.cache"],
        jokes: &["小板子尚未到场，镜像先占了座。"],
    },
    SoftwareRule {
        id: "unity",
        name: "Unity 片场",
        category: HonorCategory::Developer,
        terms: &["\\unity\\editor\\", "\\locallow\\unity\\", "com.unity."],
        jokes: &["游戏引擎表示：我只是路过，顺便搭了个摄影棚。"],
    },
    SoftwareRule {
        id: "codex",
        name: "Codex 打工席",
        category: HonorCategory::Developer,
        terms: &["codex.exe", "openai.chatgpt", "@openai\\codex", "openai.codex"],
        jokes: &["自动化同事已入职，并自带工牌。"],
    },
    SoftwareRule {
        id: "jetrover",
        name: "JetRover 机器人资料团",
        category: HonorCategory::Developer,
        terms: &["jetrover_orin", "jetrover", "\\pi\\"],
        jokes: &["机器人代表团打包成八节车厢，正在隆重进站。"],
    },
    SoftwareRule {
        id: "lceda",
        name: "立创 EDA 资料库",
        category: HonorCategory::Developer,
        terms: &["lceda-pro", ".elib"],
        jokes: &["电路图还没亮灯，元件库先坐满了主席台。"],
    },
    SoftwareRule {
        id: "flutter-android",
        name: "Flutter / Android 构建团",
        category: HonorCategory::Developer,
        terms: &["\\.gradle\\caches", "libflutter.so", "flutter_windows.dll.pdb", "\\flutter\\bin\\cache"],
        jokes: &["移动端施工队扛着 arm64 横幅入场。"],
    },
    SoftwareRule {
        id: "llvm",
        name: "LLVM 编译器拜年团",
        category: HonorCategory::Developer,
        terms: &["llvm-", "\\llvm\\", "clang.exe"],
        jokes: &["编译器界代表送来一副对联：左边优化，右边链接。"],
    },
    SoftwareRule {
        id: "git",
        name: "Git",
        category: HonorCategory::Developer,
        terms: &["git.exe", "\\git\\cmd"],
        jokes: &["版本历史为您献上鲜花。"],
    },
    SoftwareRule {
        id: "java",
        name: "Java / Gradle / Maven",
        category: HonorCategory::Developer,
        terms: &["java.exe", "mvn.cmd", "gradle.bat"],
        jokes: &["企业级掌声正在热启动。"],
    },
    SoftwareRule {
        id: "steam",
        name: "Steam",
        category: HonorCategory::Game,
        terms: &["steam.exe", "steamapps"],
        jokes: &["游戏库代表团向您致意。"],
    },
    SoftwareRule {
        id: "epic",
        name: "Epic Games",
        category: HonorCategory::Game,
        terms: &["epicgameslauncher.exe"],
        jokes: &["免费游戏收藏夹正在闪闪发光。"],
    },
    SoftwareRule {
        id: "npm-cache",
        name: "npm cache",
        category: HonorCategory::Cache,
        terms: &["\\npm-cache", "\\_cacache"],
        jokes: &["缓存同学荣获幕后贡献奖。"],
    },
    SoftwareRule {
        id: "pnpm-store",
        name: "pnpm store",
        category: HonorCategory::Cache,
        terms: &["\\pnpm\\store", "pnpm-store"],
        jokes: &["硬链接艺术馆正式开馆。"],
    },
    SoftwareRule {
        id: "cargo-registry",
        name: "Cargo Registry",
        category: HonorCategory::Cache,
        terms: &["\\.cargo\\registry"],
        jokes: &["crate 仓库管理员向您敬礼。"],
    },
    SoftwareRule {
        id: "pip-cache",
        name: "pip cache",
        category: HonorCategory::Cache,
        terms: &["\\pip\\cache"],
        jokes: &["小轮子们排队领取纪念章。"],
    },
    SoftwareRule {
        id: "conda-pkgs",
        name: "Conda pkgs",
        category: HonorCategory::Cache,
        terms: &["\\conda\\pkgs", "\\anaconda3\\pkgs", "\\miniforge3\\pkgs"],
        jokes: &["科学计算后勤部获得优秀组织奖。"],
    },
    SoftwareRule {
        id: "jetbrains-patches",
        name: "JetBrains 更新礼盒",
        category: HonorCategory::Cache,
        terms: &["\\jetbrains\\", "\\patch-update\\patch-"],
        jokes: &["IDE 豪华补丁包，像俄罗斯套娃一样排队进场。"],
    },
    SoftwareRule {
        id: "tauri-build-cache",
        name: "Tauri / Rust 构建勋章",
        category: HonorCategory::Cache,
        terms: &["\\src-tauri\\target\\debug\\", "_lib.lib", "libnovelflow", "liblightmark", ".rlib"],
        jokes: &["编译器敲过的锣，都会留下金色回声。"],
    },
    SoftwareRule {
        id: "git-pack-cache",
        name: "Git 压缩史书",
        category: HonorCategory::Cache,
        terms: &["\\.git\\objects\\pack\\pack-"],
        jokes: &["版本历史浓缩成砖，知识密度疑似超标。"],
    },
    SoftwareRule {
        id: "baidu-netdisk-update",
        name: "网盘更新接待处",
        category: HonorCategory::Cache,
        terms: &["\\baidu\\baidunetdisk\\autoupdate", "baidunetdisk\\autoupdate", "fullpackage_"],
        jokes: &["下载管家举着号码牌：下一位升级包请上台。"],
    },
    SoftwareRule {
        id: "archive-warehouse",
        name: "压缩包仓储中心",
        category: HonorCategory::Cache,
        terms: &["summer-camp-2024", "day2.rar", "day3.rar", ".part01", ".part02", ".part03", ".part04", ".part05", ".part06", ".part07", ".part08"],
        jokes: &["压缩包们排成方阵，解压口号响彻会场。"],
    },
    SoftwareRule {
        id: "qq-wechat-files",
        name: "QQ / 微信文件传送门",
        category: HonorCategory::Messaging,
        terms: &["\\qq downloads\\", "\\xwechat_files\\", "\\tencent files\\", "nt_msg.db"],
        jokes: &["文件传输助手可能已经成为民间物流枢纽。"],
    },
    SoftwareRule {
        id: "course-materials",
        name: "课程资料巨著馆",
        category: HonorCategory::Large,
        terms: &["\\大学文件\\", "计算机系统cs", "\\讨论一\\", "\\讨论三\\", "\\cpp_education\\", "暑期集训"],
        jokes: &["知识点按吨入库，期末复习部发来锦旗。"],
    },
    SoftwareRule {
        id: "ebook-archive",
        name: "电子书考古馆",
        category: HonorCategory::Large,
        terms: &["\\ebook\\", "z-library", "python3网络爬虫开发实战", "深入理解计算机系统"],
        jokes: &["知识密度可压弯书架，PDF 仍然坚持上岗。"],
    },
    SoftwareRule {
        id: "recording-studio",
        name: "录屏素材放映厅",
        category: HonorCategory::Large,
        terms: &["\\屏幕录制\\", "作品演示视频", "fixed_color.mp4", "fixed.mp4"],
        jokes: &["放映厅灯光已暗，演示视频准备领奖。"],
    },
];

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
    for rule in SOFTWARE_RULES {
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
            paths_sample: results.iter().take(5).map(|item| item.path.clone()).collect(),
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
    let spotlight_metrics = build_electron_spotlight_metrics(&totals, largest_electron_size);
    let full_stack_suite = has_rules(&categories, &["node", "rust", "go", "python", "docker", "wsl", "git", "java"]);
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

pub fn build_debug_report(report: HonorReport, raw_large_candidates: Vec<RawDebugItem>) -> DebugReport {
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

pub fn build_electron_spotlight_metrics(
    totals: &HonorTotals,
    largest_electron_size: Option<u64>,
) -> Vec<SpotlightMetric> {
    vec![
        SpotlightMetric {
            id: "electron-colonization".to_string(),
            title: "Chrome 内核殖民指数".to_string(),
            value: format!("{}%", totals.electron_colonization_index),
            subtitle: format!("{} 位 Electron 嘉宾，{} 条结构线索", totals.electron_apps, totals.electron_evidence_files),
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
            subtitle: format!("开发环境 {} 套，Node {} 个版本，Python {} 个环境", totals.developer_tools, totals.node_versions, totals.python_environments),
            joke: "这不是电脑，这是工程实践纪念馆。".to_string(),
        },
        SpotlightMetric {
            id: "largest-electron".to_string(),
            title: "最大 Electron 荣誉候选".to_string(),
            value: largest_electron_size.map(format_bytes).unwrap_or_else(|| "待揭晓".to_string()),
            subtitle: "只展示 Everything 索引元数据，不做任何处理".to_string(),
            joke: "体型不是问题，气场才是重点。".to_string(),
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
        if existing.iter().any(|path| path.contains(&lower_root) || lower_root.contains(path)) {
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
            name: root.rsplit(['\\', '/']).next().unwrap_or("Electron 荣誉候选").to_string(),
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

fn count_category(categories: &BTreeMap<HonorCategory, Vec<HonorItem>>, category: HonorCategory) -> usize {
    categories.get(&category).map_or(0, Vec::len)
}

fn has_rules(categories: &BTreeMap<HonorCategory, Vec<HonorItem>>, ids: &[&str]) -> bool {
    let existing = categories
        .values()
        .flatten()
        .map(|item| item.id.as_str())
        .collect::<BTreeSet<_>>();
    ids.iter().all(|id| existing.contains(id))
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

fn collect_raw_large_debug_items(client: &EverythingClient) -> Result<Vec<RawDebugItem>, EverythingError> {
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
        .find(|rule| rule.terms.iter().any(|term| lower.contains(term)))
}

fn debug_export_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .map(|home| home.join("Downloads"))
        .filter(|path| path.is_dir())
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from).map(|home| home.join("Downloads")).filter(|path| path.is_dir()))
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
            let is_db_loaded: libloading::Symbol<unsafe extern "system" fn() -> i32> =
                self.library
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
                return Err(EverythingError::Query("Everything IPC 未返回结果".to_string()));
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
        self.library
            .get(name)
            .map_err(|_| EverythingError::Query(format!("Everything SDK 缺少函数 {}", String::from_utf8_lossy(name))))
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
        candidates.push(cwd.join("src-tauri").join("assets").join("Everything64.dll"));
        candidates.push(cwd.join("src-tauri").join("assets").join("Everything32.dll"));
        candidates.push(cwd.join("src-tauri").join("assets").join("dll").join("Everything64.dll"));
        candidates.push(cwd.join("src-tauri").join("assets").join("dll").join("Everything32.dll"));
    }
    candidates.push(PathBuf::from(r"C:\Program Files\Everything\Everything64.dll"));
    candidates.push(PathBuf::from(r"C:\Program Files (x86)\Everything\Everything32.dll"));
    candidates
}

#[cfg(windows)]
fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[allow(dead_code)]
type EverythingVoid = *mut c_void;
