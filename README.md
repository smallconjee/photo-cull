# Photo Cull

Photo Cull 是一个 **Windows 优先、键盘优先、文件夹优先** 的本地照片筛选工具。

它不是通用相册管理器，也不是云相册或 AI 自动选片工具。第一阶段目标很简单：先做一个个人开发者能维护、自己真正愿意用来筛片的桌面软件。

## 当前目标

首个 MVP 聚焦这条主流程：

```text
打开照片文件夹 -> 扫描 RAW/JPG/XMP -> 同名配对 -> 快速预览 -> 打星/Reject -> 移动到 selects/rejects -> 撤销
```

已实现的基础能力：

- 直接打开本地文件夹。
- 扫描常见 RAW / JPEG / XMP 文件。
- 按同名 stem 把 RAW/JPG/XMP 合并为一张逻辑照片。
- 有同名 JPG 时，优先用 JPG 作为快速预览。
- 支持方向键切换、数字键打星、`X` 标记 Reject。
- 支持按星级筛选。
- 支持把配对文件一起移动到 `selects` 或 `rejects`。
- 支持设置多个快捷目标文件夹，并用按钮、`D` 或 `Alt+1` 到 `Alt+9` 快速移动当前照片。
- 支持 `Ctrl+Z` 撤销最近一次移动。
- 移动成功后会自动跳到下一张照片，方便连续筛选。

暂未实现：

- SQLite 持久化目录状态。
- XMP sidecar 读写。
- RAW 内嵌 JPEG 提取。
- 系统回收站/废纸篓。
- AI 自动选片。
- macOS 打包。

## 技术栈

- Tauri 2
- Vue 3
- TypeScript
- Vite
- Pinia
- Rust

当前版本的目录状态暂时保存在内存中。后续会加入 SQLite，用于保存评分、Reject、移动记录、撤销日志和缩略图缓存索引。

## 开发环境

需要先安装：

- Node.js
- Rust / Cargo
- Windows WebView2
- Visual Studio C++ Build Tools 或 Visual Studio Community

当前机器的 Tauri 环境检查结果：

- WebView2：已安装
- MSVC：已安装
- Rust/Cargo：已通过 Rustup 安装到 `C:\Users\Administrator\.cargo\bin`

如果当前终端找不到 `cargo`，可以临时补 PATH：

```powershell
$env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"
```

安装依赖：

```powershell
npm install
```

运行前端浏览器预览：

```powershell
npm run dev -- --host 127.0.0.1
```

浏览器预览模式只显示示例数据，不能访问真实文件系统。

运行 Tauri 桌面开发模式：

```powershell
$env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"
npm run tauri:dev
```

生产构建前端：

```powershell
npm run build
```

检查 Rust 后端：

```powershell
cd src-tauri
$env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo check
```

## 当前验证状态

已验证通过：

- `npm run typecheck`
- `npm run build`
- `cargo check`

已生成调试可执行文件：

```text
src-tauri/target/debug/photo-cull.exe
```

注意：`npm run tauri -- build --debug` 已经成功编译出调试 exe，但在后续 MSI 打包阶段尝试下载 WiX 工具包时超时。这个问题不影响当前 exe 调试运行，后续可以单独安装 WiX 或调整打包目标。

## 快捷键

| 动作 | 快捷键 |
|---|---|
| 上一张 / 下一张 | ← / → |
| 网格 / 大图切换 | Space |
| 返回网格 | G |
| 打星 | 1-5 |
| 清除星级 | 0 |
| Reject | X |
| 移动到 selects | M |
| 移动到 rejects | Shift+M |
| 移动到当前目标文件夹 | D |
| 移动到自定义目标文件夹 | 在目标列表中设置的快捷键，例如 Alt+1 / Alt+A |
| 撤销最近一次移动 | Ctrl+Z |
| 切换已选筛选 | F |

## 文件配对规则

按文件名 stem 忽略大小写配对：

```text
IMG_0001.CR3
IMG_0001.JPG
IMG_0001.xmp
```

会被视为一张逻辑照片。

当前预览策略：

1. 如果有 JPG，使用 JPG 作为预览。
2. 如果只有 RAW，先显示 RAW 占位。
3. 后续再加入 RAW 内嵌 JPEG 提取。

## 第一阶段路线图

1. 加入 SQLite，把评分、Reject、移动记录持久化。
2. 加入缩略图缓存目录，避免重复解码和加载。
3. 加入 XMP sidecar 写回，让评分结果能被其他软件读取。
4. 加入系统回收站支持，替代直接移动到 `rejects`。
5. 支持 RAW 内嵌 JPEG 提取。
6. Windows 版本稳定后，再考虑 macOS 打包。

## 设计原则

- 文件操作必须由 Rust 核心统一处理。
- 前端不直接拼路径、不直接移动或删除照片。
- 默认使用可撤销操作。
- 先做本地、离线、可靠的主流程。
- AI、云同步、多人协作都放到后续阶段。
