use cyber_awards_lib::everything::{build_category_search, SOFTWARE_RULES};
use cyber_awards_lib::models::HonorCategory;

#[test]
fn category_search_uses_only_filename_and_path_terms() {
    let search = build_category_search(HonorCategory::Developer, &SOFTWARE_RULES);

    assert!(search.contains("node.exe"));
    assert!(search.contains("python.exe"));
    assert!(search.contains("cargo.exe"));
    assert!(!search.contains("content:"));
    assert!(!search.contains("delete"));
    assert!(!search.contains("rebuild"));
}
