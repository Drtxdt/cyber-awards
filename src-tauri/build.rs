fn main() {
    copy_everything_sdk_dlls();
    tauri_build::build()
}

fn copy_everything_sdk_dlls() {
    let Ok(out_dir) = std::env::var("OUT_DIR") else {
        return;
    };
    let profile_dir = std::path::PathBuf::from(out_dir)
        .ancestors()
        .nth(3)
        .map(std::path::Path::to_path_buf);
    let Some(profile_dir) = profile_dir else {
        return;
    };
    let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    let asset_dir = std::path::PathBuf::from(manifest_dir).join("assets").join("dll");
    for name in ["Everything64.dll", "Everything32.dll"] {
        let source = asset_dir.join(name);
        if source.exists() {
            let _ = std::fs::copy(source, profile_dir.join(name));
        }
    }
}
