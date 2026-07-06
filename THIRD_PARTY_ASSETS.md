# Third Party Assets

No third-party image or music files are bundled in this MVP.

The current celebration background, fireworks, confetti, and gong-style loop are generated with local CSS and Web Audio code in `src/styles.css` and `src/App.vue`. This keeps the first implementation free of unclear media licensing.

## Bundled SDK

- Source URL: https://www.voidtools.com/Everything-SDK.zip
- Author: voidtools
- Purpose: `Everything64.dll` and `Everything32.dll` for read-only IPC queries to a user-running Everything instance
- Download date: 2026-07-06
- Local files:
  - `src-tauri/assets/Everything-SDK.zip`
  - `src-tauri/assets/dll/Everything64.dll`
  - `src-tauri/assets/dll/Everything32.dll`

The SDK documentation says the DLL/Lib interface communicates with Everything over IPC and requires Everything to run in the background. The app uses query/result-reading functions only.

## Bundled BGM

- Local file: `assests/Herbert von Karajan - 拉德斯基进行曲.ogg`
- Purpose: looping celebration BGM during scanning/results
- Added by: project owner
- License/source: not recorded in this repository yet

Before public distribution, record the source URL and license for this BGM or replace it with a file whose commercial/public redistribution rights are explicit.

Before bundling external media, record each asset here with:

- Source URL
- Author
- License name and license URL
- Whether commercial use is allowed
- Download date
- Local file path

Candidate source categories for a later media pass:

- Public domain or CC0 images from Wikimedia Commons or Openverse
- Royalty-free music with explicit commercial-use permission from Pixabay, FreePD, or a comparable source
- Self-authored generated image or audio assets with the prompt/source retained in this file
