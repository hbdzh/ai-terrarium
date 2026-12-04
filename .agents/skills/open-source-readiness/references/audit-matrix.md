# 开源审计矩阵

| 维度 | 检查重点 | 典型阻断 |
| --- | --- | --- |
| 工作区与文件 | 已跟踪文件、`.env`、私钥/签名、数据库、文档与截图 | 真实凭据、私有或用户数据 |
| Git 历史与 Refs | 拟公开分支/tag 可达历史、LFS、子模块 | 历史中仍有效的密钥或未授权文件 |
| 许可证与版权 | `LICENSE`、`NOTICE`、版权头、上游署名、素材与依赖许可 | 无分发权利、严重许可冲突 |
| 依赖安全 | 锁文件、依赖树、内置二进制 | 严重且实际可利用的已知漏洞 |
| CI/CD | workflow 权限、PR 信任边界、脚本注入、Action 固定、secrets | 不可信 PR 可访问发布权限或密钥 |
| 构建与工程卫生 | 独立检出构建、工具链版本、硬编码本机路径、内部文档 | 声称支持但无法构建且未作说明 |
| 隐私与说明文档 | 默认配置、日志/遥测、下载链接、许可证与安全反馈入口 | 泄露敏感信息或关键事实严重不符 |

## 常用只读检查工具（按需选用）

确认本地已安装后再调用，不作为强制全跑清单：

- **Git**：`git status --short`、`git ls-files`、`git for-each-ref`、`git log --all --oneline`（注意：仅列提交不等于秘密扫描）。
- **Secrets**：优先使用本地 Gitleaks / TruffleHog（禁用在线验证，开启脱敏）；若仅靠正则/人工检索，在报告中说明漏报/误报局限。
- **依赖**：使用项目对应生态工具（如 `cargo audit`、`pnpm audit`、`gradle`、`ohpm` 等）；需联网时提前确认。
- **归档/二进制**：使用本地归档工具查看包内文件列表与异常体积，不直接运行来源不明的可执行文件。

## 报告结构

大型仓库或首次公开建议使用以下结构；局部快速审计可按需精简：

```markdown
# Open-Source Readiness Review
- **Scope**: <repo / commit / intended refs / artifacts>
- **Verdict**: READY | CONDITIONAL | BLOCKED
- **Coverage**: <tools, executed checks, exclusions>

| ID | Severity | Status | Evidence (redacted) | Remediation |
| --- | --- | --- | --- | --- |

## Release Blockers
## Recommended Improvements
## Limitations / Checks Not Performed
## Decisions Required from Maintainer
```

严重度使用 `Critical / High / Medium / Low / Info`；状态区分 `confirmed / suspected / not-checked / passed`。疑似高风险凭据若无法排除且拟公开，建议保持阻断直到维护者确认。
