use cyber_awards_lib::awards::generate_final_award;
use cyber_awards_lib::classifier::{classify_path, extract_versions};
use cyber_awards_lib::models::HonorCategory;
use pretty_assertions::assert_eq;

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
        assert_eq!(classify_path(path), Some(HonorCategory::Developer), "{path}");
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

    assert_eq!(award.title, "🏆 Windows 全栈模范居民");
    assert!(award.easter_egg.unwrap().contains("Node、Rust、Python、Go、Java、Docker、WSL"));
}
