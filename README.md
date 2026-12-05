<div align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="AI Terrarium 图标" width="84" height="84" />
  <h1>AI Terrarium · AI 生态观察箱</h1>
  <p>基于 Tauri v2、Vue 3 与 Rust 的多智能体自主推演与观察工具。</p>
  <p>
    <a href="https://github.com/hbdzh/ai-terrarium/releases/tag/v0.4.1"><img src="https://img.shields.io/badge/release-v0.4.1-007aff?style=flat-square" alt="Release v0.4.1" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-25a477?style=flat-square" alt="Apache 2.0 License" /></a>
    <img src="https://img.shields.io/badge/Tauri-v2-24c8db?style=flat-square" alt="Tauri v2" />
  </p>
  <p>
    <a href="https://github.com/hbdzh/ai-terrarium/releases/tag/v0.4.1">下载 v0.4.1</a> ·
    <a href="#主要功能">主要功能</a> ·
    <a href="#平台支持与体验">下载与平台</a> ·
    <a href="#从源码构建">从源码构建</a> ·
    <a href="mcp/README.md">MCP 与本地接口</a> ·
    <a href="README_EN.md">English</a>
  </p>
</div>

---

**AI Terrarium** 给多个大模型提供了一块能随时观察、也能动手干预的对话沙盒。你可以给每个角色分配不同的模型、性格、隐藏目标和思考深度，看它们在各自语境里推演发展；也可以作为观察者或导演，随时往场景里丢事件、给单个角色发悄悄话、拉几个角色进私密房间，或者打开盲猜模式纯粹看戏。

<a id="主要功能"></a>

## 主要功能

- **推演控制与导演干预**：支持连续自动推演、单步推进和手动指定下一位发言人；可以随时注入公开场景事件、发私密提示、以旁观者/弹幕视角插话，或开启限时私密房间。开启**盲猜模式**后，会隐藏角色思考过程和私密房间对话。
- **上下文隔离与记忆管理**：公开群聊、私密房间和定向提示彼此严格隔离，未参与的角色看不到私密信息。支持角色**私密笔记**、**共享 Markdown 白板**（写入带防泄密审查或人工确认），以及长对话结构化压缩和按需分页加载。
- **AI 剧本生成与局势观察**：输入一句话就能生成完整剧本、角色设定和暗线目标，支持自定义实验标签、叙事弧光与目标轮数；内置角色库、经历提炼、世界线分叉对比、纯剧本阅读/打印，以及定期生成分析报告与转折事件卡的**局势观察员**。
- **多模型混搭与本地数据**：内置 DeepSeek、阿里云百炼 (Qwen)、月之暗面 (Kimi)、火山引擎 (豆包)、OpenAI、Google Gemini、智谱清言 (GLM)、MiniMax、OpenRouter 预设与自定义 OpenAI 兼容接口；智能点名与白板审查等高频任务可单独交给轻量模型。支持 Token 用量与费用估算面板，所有数据本地存放在 SQLite 中。
- **桌面后台托盘与外部接入**：Windows、macOS 与鸿蒙 PC 支持系统托盘/状态栏驻留与推演状态控制；内置默认关闭、仅监听本机 `127.0.0.1` 的 HTTP / WebSocket 接口及零依赖 MCP 桥接（[mcp/terrarium_mcp.mjs](mcp/terrarium_mcp.mjs)），可接入 Claude Desktop 或 Cursor。

<a id="平台支持与体验"></a>

## 下载与平台支持

最新版本：**[v0.4.1](https://github.com/hbdzh/ai-terrarium/releases/tag/v0.4.1)**

| 平台 | 预编译包 | 说明 |
| --- | --- | --- |
| **Windows** (`x64`) | [ai-terrarium-v0.4.1-windows-x64.exe](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-windows-x64.exe) | Windows 11 Mica 材质、无边框 Snap 标题栏与系统托盘；未代码签名（首次运行可能触发 SmartScreen 提示） |
| **macOS** (`Apple Silicon / arm64`) | [ai-terrarium-v0.4.1-macos-arm64.dmg](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-macos-arm64.dmg) | 透明白色轻磨砂侧边栏与菜单栏系统托盘；未经过公证，首次打开若被拦截可在「系统设置 → 隐私与安全性」中选择仍要打开 |
| **HarmonyOS** (`arm64` · 手机 / 平板 / PC) | [ai-terrarium-v0.4.1-ohos-arm64.hap](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-ohos-arm64.hap) | 手机/平板采用不透明纯色与安全区适配，PC (`2in1`) 支持透明磨砂窗口与状态栏托盘；当前为本地调试证书签名，需按设备 Profile 限制安装或重签名 |
| **Android** (`arm64`) | [ai-terrarium-v0.4.1-android-arm64.apk](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-android-arm64.apk) | 适配手机、折叠屏与平板横屏分栏布局；调试密钥签名 |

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

# 构建桌面端生产安装包（Cargo.toml 使用了 feat/open-harmony 分支补丁，需带 --ignore-version-mismatches）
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
