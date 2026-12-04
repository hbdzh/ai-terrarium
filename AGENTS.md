# AGENTS.md

## 项目概览

**AI Terrarium（AI 生态观察箱）**：基于 **Tauri v2 + Vue 3 + TypeScript + Rust** 的桌面/跨端双智能体自主演化与观察应用（包名 `ai-terrarium`，标识 `com.aiterrarium.desktop`）。

## 目录结构

- `src/` — Vue 3 + TypeScript + Vite + Tailwind CSS v4 前端
  - `components/` & `components/ui/` — 业务界面与基础 UI 组件（基于 `reka-ui` / `lucide-vue-next`）
  - `utils/` — 配置、主题、Markdown/KaTeX 渲染、平台/原生能力封装等
  - `constants/` — Provider、实验标签与机制说明常量
  - `types.ts` — 前端核心数据结构定义
- `src-tauri/src/` — Rust 后端（Tokio + Axum + Reqwest + SQLite `rusqlite`）
  - `engine/` — 调度器（`scheduler.rs`）、提示词构建（`prompt_builder.rs`）、干预逻辑（`intervene.rs`）
  - `db.rs` / `snapshot.rs` / `compactor.rs` — 持久化、快照与上下文压缩
  - `llm.rs` / `local_api.rs` / `observer.rs` / `sandbox_tools.rs` — 模型调用、本地 HTTP/WS 接口、观察者与沙盒工具
  - `ohos_compat.rs` / `win_chrome.rs` — OpenHarmony 与 Windows 窗口外观适配
- `mcp/` — MCP 桥接服务（`terrarium_mcp.mjs`）
- `.agents/skills/` — 项目内置技能（`github-readme-design`、`open-source-readiness`、`app-release`、`release-notes`）

## 常用命令

- 前端开发：`npm run dev`
- 前端类型检查与构建：`npm run build`（执行 `vue-tsc --noEmit && vite build`）
- Tauri 开发运行：`npm run tauri dev`
- Tauri 打包：`npm run tauri build`
- Rust 编译检查 / 单元测试（在 `src-tauri/` 目录执行）：`cargo check` / `cargo test`

## 开发约定

1. **前后端类型同步**：修改 Tauri Command 参数、返回值或事件载荷时，同步更新 `src-tauri/src/models.rs` 与 `src/types.ts`。
2. **TypeScript 严格校验**：`tsconfig.json` 启用了 `strict`、`noUnusedLocals` 和 `noUnusedParameters`；前端改动后运行 `npm run build` 确认零报错。
3. **跨平台与 OpenHarmony 条件编译**：
   - `src-tauri/Cargo.toml` 依赖 `feat/open-harmony` 分支的 Tauri/plugin patches，并对 `dialog` / `fs` / `clipboard-manager` 使用了 `cfg(not(target_env = "ohos"))`。
   - 新增或调整系统级 API、窗口样式或原生插件调用时，注意兼容 `ohos_compat.rs`（OpenHarmony）与 `win_chrome.rs`（Windows）。
4. **安全与发布边界**：不将真实 API Key、签名证书或本地数据库文件写入源码；涉及开源审计、README 设计、版本说明或跨平台打包发布时，遵循 `.agents/skills/` 中对应技能的流程。
