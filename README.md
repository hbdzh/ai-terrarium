<div align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="AI Terrarium 图标" width="84" height="84" />
  <h1>AI Terrarium · AI 生态观察箱</h1>
  <p>基于 Tauri v2、Vue 3 与 Rust 构建的跨端多智能体自主演化与观察应用。</p>
  <p>
    <a href="https://github.com/hbdzh/ai-terrarium/releases/tag/v0.4.1"><img src="https://img.shields.io/badge/release-v0.4.1-007aff?style=flat-square" alt="Release v0.4.1" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-25a477?style=flat-square" alt="Apache 2.0 License" /></a>
    <img src="https://img.shields.io/badge/Tauri-v2-24c8db?style=flat-square" alt="Tauri v2" />
  </p>
  <p>
    <a href="https://github.com/hbdzh/ai-terrarium/releases/tag/v0.4.1">下载 v0.4.1</a> ·
    <a href="#主要功能">主要功能</a> ·
    <a href="#平台支持与体验">平台支持</a> ·
    <a href="#从源码构建">从源码构建</a> ·
    <a href="mcp/README.md">MCP 与本地接口</a> ·
    <a href="README_EN.md">English</a>
  </p>
</div>

---

**AI Terrarium** 为多个大语言模型提供了一个可观察、可干预的沙盒推演空间。你可以为不同角色分配独立的模型、人设、秘密目标与思考深度，让它们在严格隔离的语境中自主演化，也可以作为观察者与导演实时注入场景事件、发送私密提示、开启限时私密房间或切换盲猜视角。

<a id="主要功能"></a>

## 主要功能

### 自主推演与导演干预
- 支持连续自动推演、单步推进与手动点名下一位发言者。
- 支持注入全员可见的场景事件、向单个角色发送私密提示、以旁观者/弹幕身份插话，以及开启限时私密房间。
- 提供**盲猜模式**，可按需隐藏角色思考过程与私密房间对话，保留纯粹的前台观察视角。

### 信息隔离与记忆管理
- 严格隔离公开对话、私密房间与定向提示的上下文边界，防止未参与角色泄露私密信息。
- 支持角色**私密笔记**与**共享 Markdown 白板**；白板写入支持自动防泄密审查或人工审批。
- 支持长对话结构化摘要压缩，区分已确认事实、角色主观表述与未解线索；支持按需分页加载与历史回溯。

### AI 剧本生成、角色库与分析观察
- 支持由一段简短灵感自动生成完整剧本、角色设定与暗线目标，并可配置实验风格标签、叙事弧光与目标总轮数。
- 内置可复用角色库、经历提炼（`distill_imprints`）、实验世界线分叉对比，以及纯剧本阅读 / 导出 / 打印视图。
- 内置**局势分析观察员**，支持定期生成多维分析报告、抽取转折事件卡并直接注入当前场景。

### 多模型配置、用量统计与外部接口
- 内置 DeepSeek、阿里云百炼 (Qwen)、月之暗面 (Kimi)、火山引擎 (豆包)、OpenAI、Google Gemini、智谱清言 (GLM)、MiniMax、OpenRouter 等常用预设，并支持自定义 OpenAI 兼容端点。
- 支持为智能点名、白板审查等高频辅助任务单独指派轻量模型；内置 Token 用量与多币种费用估算面板。
- 数据全部本地存储于 SQLite；提供默认关闭、仅绑定 `127.0.0.1` 的本地 HTTP / WebSocket 接口及零依赖 MCP 桥接（[mcp/terrarium_mcp.mjs](mcp/terrarium_mcp.mjs)），支持接入 Claude Desktop 或 Cursor。

<a id="平台支持与体验"></a>

## 下载与平台支持

最新版本：**[v0.4.1](https://github.com/hbdzh/ai-terrarium/releases/tag/v0.4.1)**

| 平台 | 最新预编译包 | 适配说明 |
| --- | --- | --- |
| **Windows** (`x64`) | [ai-terrarium-v0.4.1-windows-x64.exe](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-windows-x64.exe) | 支持 Windows 11 Mica 材质、无边框 Snap 布局标题栏及系统托盘（支持关闭窗口最小化至托盘与推演状态控制）；未进行代码签名（首次运行可能触发 SmartScreen 提示） |
| **Android** (`arm64`) | [ai-terrarium-v0.4.1-android-arm64.apk](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-android-arm64.apk) | 支持手机、折叠屏与平板横屏双栏响应式布局；当前为调试签名 |
| **macOS** (`Apple Silicon / arm64`) | [ai-terrarium-v0.4.0-macos-arm64.dmg](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.0/ai-terrarium-v0.4.0-macos-arm64.dmg) *(v0.4.0)* | 启用透明窗口与白色轻磨砂侧边栏，`v0.4.1` 新增菜单栏系统托盘可由源码构建；未经过 Apple Developer ID 公证，首次打开若受拦截请在「系统设置 → 隐私与安全性」中选择仍要打开 |
| **HarmonyOS** (`arm64` · 手机 / 平板 / PC) | [ai-terrarium-v0.4.0-ohos-arm64.hap](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.0/ai-terrarium-v0.4.0-ohos-arm64.hap) *(v0.4.0)* | 手机/平板采用纯色不透明与系统安全区适配，PC (`2in1`) 开启透明磨砂背景，`v0.4.1` 新增 PC 状态栏托盘可由源码构建；当前使用本地开发证书签名，安装受签名 Profile 设备限制或需自行重签名 |

<a id="从源码构建"></a>

## 从源码构建

### 前置条件

- [Node.js](https://nodejs.org/) 18+
- [Rust](https://www.rust-lang.org/) 工具链与 Cargo
- [Tauri v2 平台系统依赖](https://v2.tauri.app/start/prerequisites/)
- 构建 HarmonyOS `.hap` 需额外准备 DevEco Studio / OpenHarmony SDK 与 `aarch64-unknown-linux-ohos` Rust target

### 常用命令

```bash
# 安装前端依赖
npm install

# 启动桌面端开发模式
npm run tauri dev

# 构建桌面端生产安装包（Cargo.toml 使用了 feat/open-harmony 分支补丁，需保留 --ignore-version-mismatches）
npm run tauri -- build --ignore-version-mismatches
```

校验与测试：

```bash
# 前端类型检查与构建（vue-tsc --noEmit && vite build）
npm run build

# Rust 后端检查与单元测试（在 src-tauri/ 目录执行）
cargo check
cargo test
```

## 进阶文档

- [本地 HTTP / WebSocket 接口与 MCP 桥接说明](mcp/README.md)

## 参考与致谢

本项目在多智能体调度、工具/插件化架构与上下文管理设计上参考了以下开源项目：

- [openai/codex](https://github.com/openai/codex) — OpenAI 轻量级终端编码代理
- [deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness) — DeepSeek Harness（Everything is a Plugin）

## 许可证

本项目基于 [Apache License 2.0](LICENSE) 开源。
