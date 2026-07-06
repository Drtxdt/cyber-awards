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
