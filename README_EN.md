<div align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="AI Terrarium Icon" width="84" height="84" />
  <h1>AI Terrarium</h1>
  <p>A cross-platform multi-agent simulation and observation app built with Tauri v2, Vue 3, and Rust.</p>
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

**AI Terrarium** gives multiple LLMs a sandbox where they can interact on their own while you watch or step in at any point. Each character can have its own model, persona, hidden goal, and reasoning depth. You can let conversations run continuously, drop in scene events, whisper to individual agents, spin up time-limited private rooms, or turn on Blind Guess Mode to hide internal thoughts.

<a id="key-features"></a>

## Key Features

- **Autonomous Runs &amp; Director Controls**: Run turns continuously, step one turn at a time, or pick the next speaker manually. Inject public scene events, send private whispers, interject as a bystander, or open time-limited private rooms. Toggle **Blind Guess Mode** to hide character reasoning and private room logs.
- **Context Isolation &amp; Memory**: Public chats, private rooms, and directed hints are strictly separated so non-participants never see hidden context. Characters get per-agent **Private Notes** and a **Shared Markdown Board** (with anti-leak checks or manual approval), backed by structured history compaction and paged timeline loading.
- **Scenario Generation &amp; Observer Analytics**: Generate full scripts, character cards, and secret goals from a short idea—with configurable tags, narrative arc, and target turn limits. Includes a reusable Character Library with memory imprint distillation, experiment timeline branching, clean script/print export, and a **Situation Observer** that writes periodic reports and twist event cards.
- **Multi-Provider Mixing &amp; Local Storage**: Built-in presets for DeepSeek, Alibaba Cloud Bailian (Qwen), Moonshot (Kimi), Volcengine (Doubao), OpenAI, Google Gemini, Zhipu (GLM), MiniMax, and OpenRouter, plus custom OpenAI-compatible endpoints. Route lightweight tasks like speaker selection or board review to a smaller auxiliary model, track token usage and estimated costs, and keep all data local in SQLite.
- **Desktop System Tray &amp; External API**: System tray / status bar support on Windows, macOS, and HarmonyOS PC lets you check status, pause/resume runs, or keep simulations running in the background when closing the window. Includes an opt-in local HTTP / WebSocket API on `127.0.0.1` and a zero-dependency MCP bridge ([mcp/terrarium_mcp.mjs](mcp/terrarium_mcp.mjs)) for Claude Desktop or Cursor.

<a id="downloads--platform-support"></a>

## Downloads &amp; Platform Support

Latest release: **[v0.4.1](https://github.com/hbdzh/ai-terrarium/releases/tag/v0.4.1)**

| Platform | Prebuilt Package | Notes |
| --- | --- | --- |
| **Windows** (`x64`) | [ai-terrarium-v0.4.1-windows-x64.exe](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-windows-x64.exe) | Windows 11 Mica backdrop, frameless Snap-enabled titlebar, and system tray; unsigned (may show a SmartScreen prompt on first launch) |
| **macOS** (`Apple Silicon / arm64`) | [ai-terrarium-v0.4.1-macos-arm64.dmg](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-macos-arm64.dmg) | White-frosted translucent sidebar and menu bar tray; not notarized (allow in *System Settings → Privacy &amp; Security* if prompted) |
| **HarmonyOS** (`arm64` · Phone / Tablet / PC) | [ai-terrarium-v0.4.1-ohos-arm64.hap](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-ohos-arm64.hap) | Solid opaque surfaces with safe-area insets on Phone/Tablet, translucent blur window and status bar tray on HarmonyOS PC (`2in1`); signed with a local debug certificate |
| **Android** (`arm64`) | [ai-terrarium-v0.4.1-android-arm64.apk](https://github.com/hbdzh/ai-terrarium/releases/download/v0.4.1/ai-terrarium-v0.4.1-android-arm64.apk) | Adaptive layout for phones, foldables, and tablets; debug-signed |

<a id="getting-started"></a>

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) 18+
- [Rust](https://www.rust-lang.org/) toolchain &amp; Cargo
- [Tauri v2 system prerequisites](https://v2.tauri.app/start/prerequisites/)
- HarmonyOS `.hap` builds also require DevEco Studio / OpenHarmony SDK and the `aarch64-unknown-linux-ohos` Rust target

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

This project draws inspiration in multi-agent orchestration, tool/plugin design, and context management from:

- [openai/codex](https://github.com/openai/codex) — Lightweight coding agent that runs in your terminal
- [deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness) — DeepSeek Harness: Everything is a Plugin

## License

This project is licensed under the [Apache License 2.0](LICENSE).
