---
name: open-source-readiness
description: "Audit a repository before making it public or distributing open-source software: secrets in files and Git history, privacy, licensing and upstream attribution, dependencies, CI security, reproducible build and repository hygiene. Use for open-source readiness reviews, public repository preparation, 开源前审计、敏感信息检查、许可证合规、公开仓库检查. Do not use for ordinary feature work or as authorization to publish."
---

# Open Source Readiness

对拟公开的仓库与分发产物进行证据驱动的开源前审计。默认**只读检查**，输出脱敏的问题清单与修复建议；仅在明确授权后执行修复，不擅自重写历史或更改许可证。

## 1. 锁定审计范围

- 明确仓库路径、当前 commit/分支、工作区状态、拟公开的 refs/tag、子模块、LFS 及发布附件。
- 确认公开形态（源码、二进制或全部）：首次开源重点检查全量 Git 历史与权属；后续版本重点检查自上一可信版本以来的增量变更。
- 尊重项目现有规则与未提交改动；未经许可不安装额外扫描器，也不向外部服务上传私有源码。

## 2. 分维度审计

结合 [开源审计矩阵](references/audit-matrix.md) 选用本地工具与检查项，记录实际使用的工具、范围与未覆盖部分。

### 敏感信息与隐私
- 覆盖范围：已跟踪文件、拟提交/拟公开的未跟踪文件、拟公开分支的 Git 历史（`.gitignore` 不保护已跟踪文件与历史记录）、子模块、LFS 对象、文档截图及发布包。
- 重点排查：真实 API Key/Token、私钥、签名证书、`.env`、数据库文件、内部域名/IP、客户或个人数据、本地绝对路径与调试日志。区分示例占位符、公钥与真实凭据。
- **脱敏报告**：只记录文件路径、位置、凭据类型与脱敏指纹，绝不把明文秘密写入报告或仓库。
- 发现真实泄露时优先建议阻断公开、轮换/撤销凭据，再提供清理当前文件及 Git 历史的方案（重写历史、强推等操作须单独授权，并提醒无法收回已有克隆/缓存）。

### 许可证、版权与依赖
- 核对根目录 `LICENSE`、`NOTICE`、源码版权头、上游 fork/移植署名，以及随包分发的二进制、字体、图标、音频、模型与示例数据的分发权利。
- 依据锁文件与实际许可证文本排查直接/传递依赖的授权兼容性与署名/源码提供义务；缺失或冲突项如实标出。
- 不擅自选定或变更项目许可证（如默认套用 MIT），无权属依据或复杂冲突时交由维护者确认。
- 使用项目已有生态工具或离线数据进行依赖漏洞审计；注明工具覆盖范围与数据库时效限制，结合可达性判断实际影响。

### 工程、CI 与发布安全
- 核查清洁检出后的构建/测试流程、锁文件完整性、平台声明准确性，以及是否残留内部计划、测试账号、构建缓存或废弃资源。
- 审阅 GitHub Actions：最小 `permissions`、fork/PR 信任边界（防不可信代码接触 secrets 或脚本注入）、第三方 Action 来源与固定方式、日志/产物是否暴露密钥。
- 检查 `README`、`LICENSE` 及必要社区文件（按项目规模建议 `SECURITY.md`、`CONTRIBUTING.md`、Issue 模板等）。面向终端用户的应用额外核查遥测、隐私说明、更新渠道与签名安全。

## 3. 结论分级与交付

- **BLOCKED**：存在已确认的真实秘密泄露、严重可利用漏洞、关键分发权属冲突，或关键拟公开范围完全无法检查。
- **NEEDS_ACTION / CONDITIONAL**：无硬性阻断，但存在待处理的风险项、合规补全或未完成的验证。
- **READY**：定义范围内的必要检查均已通过，无未解决阻断。

按 [开源审计矩阵](references/audit-matrix.md) 的报告格式输出：审计范围与 commit、结论、按严重度排序的问题清单（含脱敏证据与修复建议）、实际执行的检查与未覆盖局限。含内部信息的完整报告仅在对话或指定安全位置交付，不放入拟公开仓库。
