---
name: app-release
description: "Plan, build, verify, package, sign, and stage application releases for Windows, macOS, Android, HarmonyOS, OpenHarmony, and other supported targets; maintain release CI, version consistency, artifact manifests, GitHub Releases and store distribution workflows. Use for app packaging, release candidates, cross-platform distribution, 自动打包、跨平台发版、安装包、签名、公证、鸿蒙发布. Public publishing requires explicit authorization."
---

# App Release

以仓库实际工具链与发布策略为准，为应用生成可追溯、可验证、可安装的发行产物。

## 1. 明确范围与授权

先确认用户需要的是发布方案、CI 配置、本地构建、签名、Release 草稿还是正式发布：
- **默认可执行**：读取项目配置、制定计划、运行本地构建与打包命令（不覆盖未提交修改；若工作树有脏改动，标注构建来源）。
- **需明确授权**：创建远程 Release 草稿、推送 tag、公开正式版本、提交应用商店审核、变更签名身份或发布渠道。

检查仓库的构建脚本、依赖锁文件、版本配置、签名策略与 CI workflow，识别实际支持的框架（如 Tauri/Rust、Flutter、Electron、Gradle、DevEco/Hvigor 或原生工程）、目标平台与可用环境。对缺失签名权限或工具链的目标，标注限制并继续完成其余安全准备工作。

## 2. 锁定候选版本

- 确定目标版本号、各平台内部构建号（如 `versionCode` 需满足单调递增）、源 commit/tag、发布渠道（stable/beta/nightly）及上一对比版本；沿用项目已有版本规范。
- 仅在任务要求时更新版本号，并同步检查 manifest、应用信息、安装器、更新器（updater）元数据的一致性。
- 确保同一版本的产物来自同一 commit 与锁定依赖，记录实际使用的 SDK、编译器版本与构建参数。
- 首次公开或涉及安全敏感变更时，建议先完成 `open-source-readiness` 审计。

## 3. 构建与 CI 自动化

需要平台细节时读取 [平台发布矩阵](references/platforms.md)；需要设计或修改 CI 时读取 [CI 与发布控制](references/ci-and-gates.md)。

- 优先使用项目现有的构建脚本与 wrapper；不确定的平台参数先核对项目配置与官方工具链文档。
- 在匹配的 OS/SDK/架构环境下构建；若当前环境缺乏目标 SDK 或 runner（例如非 macOS 下构建 DMG/公证、无 HarmonyOS SDK），输出待执行方案或 CI 配置，如实标注未构建。
- 复用并精简现有 CI：PR 检查与发布工作流分离，权限最小化，按实际目标平台拆分矩阵并在汇总阶段核对产物。
- 签名密钥与证书仅通过安全秘密存储或已有本地配置读取，不写入仓库、日志或产物；不要用 debug 签名替代正式发布签名。

## 4. 产物校验与清单

- 对每个已构建产物核对：文件非空、格式与渠道匹配（如区分 installer / portable / store 包，不把 Android AAB 或 HarmonyOS APP 上架包当作可直接侧载的安装包）、版本号/包名/架构正确、签名状态符合当前阶段。
- 在最终打包签名完成后计算 SHA-256，生成产物清单（文件名、平台/架构、版本、大小、SHA-256、签名与验证状态）。
- 在具备设备或环境条件时进行安装、首次启动、核心功能与升级验证；无真机或目标系统环境时如实标记 `not-run`，不将其视为阻断本地候选交付，交由维护者确认。
- 可配合 `release-notes` 生成更新说明，仅将已确认可用的平台写入可下载列表。

## 5. 发布门禁与异常恢复

- 区分**硬阻断**与**环境限制**：
  - **BLOCKED**：存在严重安全/秘密泄露、版本或源码不一致、授权缺失，或必需的核心构建失败。
  - **CONDITIONAL**：核心构建通过，但部分平台因缺少真机/证书/环境未完成签名或设备测试，由维护者决定是否按当前范围发布。
  - **READY**：授权范围内的构建、签名与必要校验均已通过。
- 区分分发渠道与状态：GitHub Releases、Microsoft Store、Mac App Store、Google Play、AppGallery Connect 各自独立，上传成功或提交审核不等于已公开。
- 远程操作失败时保留诊断信息与本地产物，不强推、不删已公开 tag、不覆盖已发布资产；重试前先查询远端状态避免重复创建。

## 6. 交付

按 [CI 与发布控制](references/ci-and-gates.md) 中的简明清单交付结果：目标版本与 commit、各平台产物与 SHA-256、构建与验证状态、未覆盖项及下一步安全操作。
