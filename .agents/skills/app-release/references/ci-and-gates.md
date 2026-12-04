# CI 与发布控制

## 推荐工作流阶段

1. **PR 验证**：编译、测试、lint 与必要审计，不注入生产发布密钥。
2. **候选构建**：固定 commit/tag，按实际目标平台构建并记录工具版本。
3. **签名与打包**：在受保护环境或安全签名服务中完成，限制仅授权分支或 tag 触发。
4. **汇总校验**：检查必需产物齐全、版本号一致、计算 SHA-256；不使用 `continue-on-error` 掩盖必需目标失败。
5. **草稿/公开**：先生成 Release 草稿或商店提审包，核对目标仓库、版本与附件后再正式公开。

## GitHub Actions 设计要点

- **Runner 与矩阵**：按真实工具链选型（GitHub 托管 runner 通常不预装 HarmonyOS SDK），仅包含项目实际支持的架构与平台。
- **最小权限与信任边界**：构建 job 仅授予读取权限，发布 job 单独授权；禁止不可信 fork PR 接触发布 secrets 或在高权限上下文直接检出执行。
- **供应链与并发**：第三方 Action 使用固定版本/SHA 引用；依赖缓存不含密钥；为同版本发布配置 `concurrency` 防止竞态。
- **自动更新机制**：若项目使用 Tauri updater 等更新机制，同步核对更新 manifest、签名公钥连续性及下载 URL 与安装包的一致性。
- 参考：[GitHub Actions 安全加固](https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions) · [GitHub Releases](https://docs.github.com/en/repositories/releasing-projects-on-github)。

## 交付报告结构

日常迭代可只输出精简清单；跨平台大版本发布使用以下结构（状态统一使用 `passed` / `failed` / `not-run` / `n/a`）：

```markdown
# Release Candidate Report
- **Version / Channel**: vX.Y.Z (stable/beta)
- **Source**: <commit> / <tag> (clean | dirty)
- **Verdict**: READY | CONDITIONAL | BLOCKED
- **Authorized Scope**: <e.g., local build & draft only>

| Platform / Arch | Artifact | Size | SHA-256 | Build | Sign | Install/Smoke |
| --- | --- | --- | --- | --- | --- | --- |

## Untested / Limitations
## Blockers & Next Action
```
