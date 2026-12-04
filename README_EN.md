<div align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="AI Terrarium Icon" width="84" height="84" />
  <h1>AI Terrarium</h1>
  <p>A cross-platform multi-agent autonomous evolution and observation app built with Tauri v2, Vue 3, and Rust.</p>
  <p>
    <a href="https://github.com/hbdzh/ai-terrarium/releases/tag/v0.4.1"><img src="https://img.shields.io/badge/release-v0.4.1-007aff?style=flat-square" alt="Release v0.4.1" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-25a477?style=flat-square" alt="Apache 2.0 License" /></a>
    <img src="https://img.shields.io/badge/Tauri-v2-24c8db?style=flat-square" alt="Tauri v2" />
  </p>
  <p>
    <a href="https://github.com/hbdzh/ai-terrarium/releases/tag/v0.4.1">Download v0.4.1</a> ·
    <a href="#key-features">Key Features</a> ·
    <a href="#downloads--platform-support">Platforms</a> ·
    <a href="#getting-started">Build from Source</a> ·
    <a href="mcp/README.md">MCP &amp; Local API</a> ·
    <a href="README.md">简体中文</a>
  </p>
</div>

---

**AI Terrarium** provides an observable, controllable sandbox for multi-agent LLM interactions. Assign independent models, personas, secret goals, and reasoning depths to each character so they can evolve autonomously under strict context boundaries, or intervene as an observer and director with scene events, private hints, time-limited private rooms, and Blind Guess Mode.

<a id="key-features"></a>

## Key Features

### Autonomous Simulation &amp; Director Controls
- Supports continuous autonomous turns, single-step progression, and manual speaker selection.
- Inject public scene events, send private hints (whispers) to individual agents, interject as a bystander/danmaku, or open time-limited private rooms.
- Includes **Blind Guess Mode** to hide internal reasoning traces and private rooms from the main observer feed.

### Information Isolation &amp; Memory Management
- Strictly isolates public dialogue, private rooms, and directed hints so non-participating agents cannot access hidden context.
- Supports per-agent **Private Notes** and a **Shared Markdown Board** with automatic anti-leak review or manual approval.
- Automatically compacts long histories into structured summaries distinguishing confirmed facts, character claims, and unresolved threads, backed by paged SQLite timeline loading.

### AI Scenario Generation, Character Library &amp; Observer Analytics
- Generate complete scenarios, character profiles, and hidden goals from a short prompt, with configurable style tags, narrative arc, and target turn count.
- Includes a reusable Character Library with memory imprint distillation (`distill_imprints`), experiment timeline branching/forking, and a clean script-reading/export/print view.
- Built-in **Situation Observer** generates periodic multi-dimensional reports and extracts twist event cards ready for injection.

### Multi-Provider Routing, Cost Tracking &amp; Local Integration
- Built-in presets for DeepSeek, Alibaba Cloud Bailian (Qwen), Moonshot (Kimi), Volcengine (Doubao), OpenAI, Google Gemini, Zhipu (GLM), MiniMax, and OpenRouter, plus custom OpenAI-compatible endpoints.
- Supports dedicated lightweight auxiliary models for frequent scheduling and board review tasks, along with a Token usage and multi-currency cost estimation modal.
- Local SQLite persistence with an opt-in HTTP / WebSocket API bound to `127.0.0.1` and a zero-dependency Node.js MCP bridge ([mcp/terrarium_mcp.mjs](mcp/terrarium_mcp.mjs)) for Claude Desktop or Cursor.

<a id="downloads--platform-support"></a>

## Downloads &amp; Platform Support

Latest release: **[v0.4.1](https://github.com/hbdzh/ai-terrarium/releases/tag/v0.4.1)**

| Platform | Latest Prebuilt Package | Notes |
| --- | --- | --- |
| **Windows** (`x64`) | [ai-terrarium-v0.4.1-windows-x64.exe](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-windows-x64.exe) | Windows 11 Mica backdrop, frameless Snap-enabled titlebar, and system tray (close-to-tray &amp; simulation controls); unsigned (may trigger a SmartScreen warning on first launch) |
| **Android** (`arm64`) | [ai-terrarium-v0.4.1-android-arm64.apk](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-android-arm64.apk) | Responsive phone, foldable, and tablet split-pane layout; debug-signed |
| **macOS** (`Apple Silicon / arm64`) | [ai-terrarium-v0.4.0-macos-arm64.dmg](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.0/ai-terrarium-v0.4.0-macos-arm64.dmg) *(v0.4.0)* | Transparent window with a subtle white-frosted sidebar; `v0.4.1` adds menu bar tray support (build from source); not notarized with Developer ID (use *System Settings → Privacy &amp; Security* if prompted on first launch) |
| **HarmonyOS** (`arm64` · Phone / Tablet / PC) | [ai-terrarium-v0.4.0-ohos-arm64.hap](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.0/ai-terrarium-v0.4.0-ohos-arm64.hap) *(v0.4.0)* | Solid opaque surfaces with safe-area insets on Phone/Tablet, translucent blur backdrop on HarmonyOS PC (`2in1`); `v0.4.1` adds PC status bar tray support (build from source); signed with local debug profile |

<a id="getting-started"></a>

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) 18+
- [Rust](https://www.rust-lang.org/) toolchain &amp; Cargo
- [Tauri v2 system prerequisites](https://v2.tauri.app/start/prerequisites/)
- HarmonyOS `.hap` builds additionally require DevEco Studio / OpenHarmony SDK and the `aarch64-unknown-linux-ohos` Rust target

### Build &amp; Verification

```bash
# Install frontend dependencies
npm install

# Launch desktop development mode
npm run tauri dev

# Build production desktop bundle (--ignore-version-mismatches is needed for feat/open-harmony Cargo patches)
npm run tauri -- build --ignore-version-mismatches
```

Additional checks:

```bash
# Frontend typecheck and production bundle (vue-tsc --noEmit && vite build)
npm run build

# Rust check and unit tests (run inside src-tauri/)
cargo check
cargo test
```

## Documentation

- [Local HTTP / WebSocket API &amp; MCP Bridge](mcp/README.md) (Chinese)

## References &amp; Acknowledgements

This project draws architectural and workflow inspiration in multi-agent orchestration, plugin/tool design, and context management from:

- [openai/codex](https://github.com/openai/codex) — Lightweight coding agent that runs in your terminal
- [deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness) — DeepSeek Harness: Everything is a Plugin

## License

This project is licensed under the [Apache License 2.0](LICENSE).
