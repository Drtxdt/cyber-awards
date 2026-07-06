use cyber_awards_lib::awards::generate_final_award;
use cyber_awards_lib::classifier::{classify_path, extract_versions};
use cyber_awards_lib::everything::SOFTWARE_RULES;
use cyber_awards_lib::models::HonorCategory;
use pretty_assertions::assert_eq;

#[test]
fn loads_software_rules_from_json_data_file() {
    let rules = SOFTWARE_RULES
        .iter()
        .map(|rule| rule.id.as_str())
        .collect::<Vec<_>>();

    assert!(rules.contains(&"jetrover"));
    assert!(rules.contains(&"lghub"));
    assert!(rules.contains(&"modern-windows-apps"));
    assert!(rules.contains(&"delivery-optimization-cache"));
}

#[test]
fn classifies_common_windows_honor_paths() {
    assert_eq!(
        classify_path(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
        Some(HonorCategory::Browser)
    );
    assert_eq!(
        classify_path(r"C:\Users\me\AppData\Local\Programs\Microsoft VS Code\Code.exe"),
        Some(HonorCategory::Electron)
    );
    assert_eq!(
        classify_path(r"C:\Program Files\nodejs\node.exe"),
        Some(HonorCategory::Developer)
    );
    assert_eq!(
        classify_path(r"C:\Program Files (x86)\Steam\steam.exe"),
        Some(HonorCategory::Game)
    );
    assert_eq!(
        classify_path(r"C:\Users\me\AppData\Local\pnpm\store\v3\files"),
        Some(HonorCategory::Cache)
    );
}

#[test]
fn classifies_debug_report_large_candidates_as_honors() {
    let developer_paths = [
        r"D:\wsl\Ubuntu-22.04\ext4.vhdx",
        r"D:\Virtual Machines\Ubuntu 64 位-s004.vmdk",
        r"D:\docker-wsl\DockerDesktopWSL\disk\docker_data.vhdx",
        r"E:\OpenSource\whisper.cpp\ggml-medium.bin",
        r"E:\OpenSource\rknn-toolkit2\rknn140\lib\python3.8\site-packages\torch\lib\libtorch_cuda.so",
        r"C:\Users\dell\AppData\Local\Raspberry Pi\Raspberry Pi Imager\cache\lastdownload.cache",
        r"D:\Unity\Editor\Data\Resources\PackageManager\Editor\com.unity.burst-1.8.21.tgz",
        r"D:\nvm\v22.14.0\node_modules\@openai\codex\node_modules\@openai\codex-win32-x64\vendor\x86_64-pc-windows-msvc\bin\codex.exe",
    ];
    for path in developer_paths {
        assert_eq!(
            classify_path(path),
            Some(HonorCategory::Developer),
            "{path}"
        );
    }

    let cache_paths = [
        r"C:\Users\dell\AppData\Local\JetBrains\IntelliJIdea2025.1\tmp\patch-update\patch.jar",
        r"E:\my_code\AI-novel\src-tauri\target\debug\novelflow_studio_lib.lib",
        r"E:\HNU-resourses\.git\objects\pack\pack-e6f7567adf2d2e3a13df1b9635610a96eccd6a52.pack",
        r"C:\Users\dell\AppData\Roaming\baidu\BaiduNetdisk\AutoUpdate\Download\MainApp\fullpackage.cab",
    ];
    for path in cache_paths {
        assert_eq!(classify_path(path), Some(HonorCategory::Cache), "{path}");
    }
}

#[test]
fn classifies_more_mystery_guests_from_latest_debug_report() {
    let developer_paths = [
        r"E:\pi\JetRover_Orin_20260122.part06.rar",
        r"D:\lceda-pro\resources\app\assets\db\lceda-std.elib",
        r"C:\Users\dell\.gradle\caches\8.14\transforms\arm64-v8a\libflutter.so",
        r"D:\flutter\bin\cache\artifacts\engine\windows-x64\flutter_windows.dll.pdb",
        r"E:\LLVM-18.1.8-win64.exe",
        r"C:\ProgramData\LGHUB\cache\4692e1fc82ac21dbabd5e2c9ff3702a2a7e64ea4fecc8bc7077efba35e7f2f06",
        r"C:\Program Files\WindowsApps\Microsoft.Paint_11.2603.251.0_x64__8wekyb3d8bbwe\PaintApp\mager.onnxe",
    ];
    for path in developer_paths {
        assert_eq!(
            classify_path(path),
            Some(HonorCategory::Developer),
            "{path}"
        );
    }

    let messaging_paths = [
        r"E:\QQ Downloads\2025杭电暑期多校-全部数据.zip",
        r"E:\xwechat_files\wxid_01alcl3p3ebt22_a5df\msg\file\2025-05\Python3网络爬虫开发实战 第2版.pdf",
        r"E:\Tencent Files\Tencent Files\3775516122\nt_qq\nt_db\nt_msg.db",
    ];
    for path in messaging_paths {
        assert_eq!(
            classify_path(path),
            Some(HonorCategory::Messaging),
            "{path}"
        );
    }

    let large_paths = [
        r"E:\大学文件\2026计算机系统CS\讨论一\input.mp4",
        r"D:\dell\Videos\屏幕录制\屏幕录制 2026-05-30 134816.mp4",
        r"E:\ebook\Python\图灵进阶系列\Python3网络爬虫开发实战 第2版 (崔庆才) (Z-Library).pdf",
        r"E:\2026037008-智农云盾——AI病虫害识别与智能巡检车的“云车联动”设计\2026037008-04作品演示视频\2026037008-作品演示视频.mp4",
    ];
    for path in large_paths {
        assert_eq!(classify_path(path), Some(HonorCategory::Large), "{path}");
    }

    let cache_paths = [
        r"E:\cpp_education\ACM\2025暑期集训-比赛\校内训练第二次\day3\summer-camp-2024-day3-data.zip",
        r"E:\QQ Downloads\day3.rar",
        r"D:\DeliveryOptimization\Cache\4c09d563-848f-46cb-8a36-975e184fdb0c\content.bin",
        r"C:\Users\dell\.codex\logs_2.sqlite",
    ];
    for path in cache_paths {
        assert_eq!(classify_path(path), Some(HonorCategory::Cache), "{path}");
    }
}

#[test]
fn keeps_system_sensitive_large_files_out_of_honor_rules() {
    let system_paths = [
        r"D:\pagefile.sys",
        r"C:\System Volume Information\{6eb0e5be-76a1-11f1-aac0-005056c00008}{3808876b-c176-4e48-b7ae-04046e6cc752}",
        r"C:\Windows\Installer\232ae.msi",
        r"D:\$RECYCLE.BIN\S-1-5-21-2548711782-3190991558-1812682935-1001\$ROZTDUZ.zip",
        r"C:\Recovery\OEM\winre.wim",
    ];
    for path in system_paths {
        assert_eq!(classify_path(path), None, "{path}");
    }
}

#[test]
fn extracts_tool_versions_without_duplicates() {
    let versions = extract_versions(&[
        r"C:\Program Files\nodejs\node-v20.11.1.exe".to_string(),
        r"C:\Users\me\.pyenv\pyenv-win\versions\3.12.2\python.exe".to_string(),
        r"C:\Users\me\.pyenv\pyenv-win\versions\3.12.2\python.exe".to_string(),
        r"C:\go\pkg\mod\golang.org\toolchain@v0.0.1-go1.23.0.windows-amd64".to_string(),
    ]);

    assert_eq!(versions, vec!["1.23.0", "3.12.2", "20.11.1"]);
}

#[test]
fn final_award_prefers_full_stack_developer_easter_egg() {
    let award = generate_final_award(8, 6, 11, 14, true);

    assert_eq!(award.title, "Windows 全栈模范居民");
    assert!(!award.title.contains('\u{1F3C6}'));
    assert!(award
        .easter_egg
        .unwrap()
        .contains("Node、Rust、Python、Go、Java、Docker、WSL"));
}
