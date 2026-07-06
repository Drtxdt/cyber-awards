# cyber-awards 喜报

一个 Windows 桌面娱乐软件。它会根据 Everything 已经建立好的索引，把你的电脑包装成一场年度表彰大会。

如果你电脑里有 Electron、Node、Docker、WSL、各种缓存、各种压缩包、各种看起来像技术遗址的文件，它会认真地颁奖。态度很庄重，结论很离谱。

![1](1.png)

## 项目定位

本项目只报喜。

它不会扫描磁盘，不会建立索引，不会删除文件，不会修改文件，不会上传数据，也不会给出清理建议。

它依赖用户已经运行的 Everything，通过 Everything SDK / IPC 读取索引元数据，然后把这些元数据加工成一份很难绷的 Windows 荣誉报告。

你关闭软件以后，电脑会继续保持它原来的样子。只是你可能会开始重新审视 `node_modules` 的社会地位。

## 你干嘛~

- 检测 Everything 是否正在运行。
- 统计通讯软件、浏览器、Electron 家族、开发环境、游戏平台、常见缓存、巨型文件候选。
- 展示夸张指标，例如 Electron 家族占地面积、缓存后勤总吨位、Chrome 内核殖民指数。
- 生成最终大奖，例如 Windows 全栈模范居民之类的严肃头衔。
- 播放喜庆 BGM，让扫描过程拥有村口表彰大会级别的仪式感。
- 导出调试 JSON，方便把未识别的大文件加入后续娱乐规则。

它看到大文件以后只会说一些胡话。请不要把胡话当作运维手册。

## 前置要求

- Windows（不然呢？我们还不支持其他的！如果你用的操作系统不分盘，你还来看个锤子）
- [Everything](https://www.voidtools.com/) 已安装并正在运行
- Node.js（这个和下面那个对于快速开始不必要）
- Rust 工具链

Everything 需要先启动。程序检测不到 Everything 时，会提示重新检测。

## 快速开始

新手小白去release里面找一个你喜欢的exe下载运行即可。

## 开发运行

安装依赖：

```powershell
npm install
```

启动前端开发服务器：

```powershell
npm run dev
```

启动 Tauri 开发模式：

```powershell
npm run tauri -- dev
```

构建前端：

```powershell
npm run build
```

构建桌面程序：

```powershell
npm run tauri -- build
```

构建产物通常位于：

```text
src-tauri\target\release\cyber-awards.exe
```

## 灵感来源

[ShirasawaSama/CefDetector: Check how many CEFs are on your computer. 检测你电脑上有几个CEF.](https://github.com/ShirasawaSama/CefDetector)

这回我们不仅支持cef了，我们还支持各种缓存（bushi

## 测试

运行 Rust 测试：

```powershell
cargo test --manifest-path src-tauri\Cargo.toml
```

建议在提交前至少跑：

```powershell
npm run build
cargo test --manifest-path src-tauri\Cargo.toml
```

如果你改了 Tauri、Everything SDK、打包配置，再跑：

```powershell
npm run tauri -- build
```

## 调试 JSON

界面里可以导出调试 JSON。文件名形如：

```text
cyber-awards-debug-2026-07-06T03-24-05-6784868Z.json
```

调试 JSON 只包含 Everything 索引元数据和程序分类结果，不包含文件内容。

它的用途是帮助维护规则：看到未知大文件以后，可以判断它属于 Electron、缓存、开发环境、课程资料，还是纯粹的神秘嘉宾。判断完成后，把规则写入正式映射表。

## 规则维护

软件识别规则集中在：

```text
src-tauri\rules\software_rules.json
```

每条规则包含：

- `id`：稳定标识。
- `name`：展示名称。
- `category`：分类。
- `terms`：路径或文件名匹配关键词。
- `jokes`：颁奖词。

新增规则时请尽量使用具体路径特征，少用泛化后缀。比如 `day3.rar` 这种规则可以收，单独匹配所有 `.rar` 会让回收站和系统目录也加入颁奖队伍，场面会变得过于热闹。

系统敏感路径要保持克制，例如：

- `pagefile.sys`
- `System Volume Information`
- `Windows\Installer`
- `$RECYCLE.BIN`
- `Recovery`

这些地方适合沉默，不适合敲锣。

## 目录说明

```text
src\                  Vue 3 前端界面
src-tauri\src\         Rust 后端与 Everything IPC
src-tauri\rules\       软件识别规则
src-tauri\tests\       Rust 行为测试
src-tauri\assets\      Everything SDK 相关文件
assests\              BGM 资源目录，名字保持现状，拼写先别追责
THIRD_PARTY_ASSETS.md 第三方资源记录
```

## 资源说明

Everything SDK 的来源和用途记录在 `THIRD_PARTY_ASSETS.md`。

当前 BGM 位于 `assests/Herbert von Karajan - 拉德斯基进行曲.ogg`，由项目所有者加入。公开分发前，请补充来源和授权信息，或者替换为授权明确的音频。

## 项目气质

它应该像一张贴在公告栏里的喜报，严肃、热烈、红得发亮，并且在读到“缓存后勤总吨位”时让人短暂失去表情管理。

请保持以下原则：

- 只做娱乐展示。
- 只读 Everything 元数据。
- 只写轻松调侃。
- 不制造焦虑。
- 不输出清理建议。

电脑已经很努力了。给它发张奖状，问题不大。
