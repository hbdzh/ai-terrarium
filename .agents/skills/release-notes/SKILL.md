---
name: release-notes
description: "Write or review accurate human-readable release notes, GitHub Release descriptions, changelogs, upgrade guides and app-store What's New text from verified changes between versions. Use for new version announcements, release summaries, multilingual release notes, 更新日志、版本说明、发版文案、商店更新内容. Does not build, tag, push, or publish releases."
---

# Release Notes

把版本间的真实净变化转化为面向用户的清晰说明，区分功能、修复、兼容性与升级注意事项。说明服务于用户决策，而非 commit 列表的机械翻译或营销广告。

## 1. 确定基线与输出目标

- 明确目标版本、渠道（stable/beta/nightly）、上一对比版本、目标 commit/tag、受众及所需语言；优先遵循项目已有 `CHANGELOG` 和发布模板。
- 根据分支祖先关系与实际发布历史选择对比基线；若为首次发布或缺少基线，直接介绍当前版本的真实能力。
- 确定输出形式（GitHub Release 正文、CHANGELOG 条目、应用商店短文案、升级指南）；无要求时不改动版本号或历史条目。

## 2. 核对真实变更

- 结合 `git log <base>..<target>`、`git diff <base> <target>`、相关 PR/Issue、代码、平台配置及构建报告，核实实际净变化。
- 合并重复提交、抵消掉的回滚项、纯内部重构与常规依赖更新；优先记录对用户可见的行为变化。
- 核实平台可用性、签名状态、最低系统要求变更、权限/配置变动与数据迁移要求。仅将有测试或测量依据的性能/安全改进写入正文，未实测时不虚构百分比。
- 遵循安全披露边界，不在公开说明中泄露凭据、私有路径或尚未公开的漏洞利用细节。

## 3. 撰写与结构

可参考 [版本说明模板与参考](references/notes-patterns.md)。

- **概述**：重要版本先用 1～3 句话概括核心变化；小型补丁可直接列出修复条目。
- **分类**：按需选用「新增功能 / 改进 / 问题修复 / 兼容性与重要变更 / 已知问题 / 下载与升级」，删除空分类，不强行拆凑条目。
- **表达**：每条聚焦“实际行为变化 + 用户影响”，平台专属变化明确标注（如仅 Windows / macOS）；文风自然克制，避免 emoji 堆叠、口号与“史诗级升级”“全面优化”等空泛词。
- **高风险置前**：破坏性变更、最低系统版本提升、签名变更或必须的数据迁移放在显眼位置；普通补丁不无故添加风险警告。
- **多语言与商店文案**：不同语言共享同一事实清单，译文自然；商店 What's New 遵守目标渠道字数限制，去掉商店不允许的外链与未上架平台信息。
- **致谢**：PR/Issue 引用与贡献者署名以真实可核实记录为准。

## 4. 核验与交付

- 仅需文案时直接输出 Markdown；要求更新仓库文件时按既有 CHANGELOG 格式追加，保留历史条目。
- 对照最终 diff 与构建报告复核版本、日期、平台可用性与下载链接；尚未正式发布的内容标注为草稿或待确认。
- 交付最终文案、对比基线与需要维护者确认的事项。实际打 tag、推送或发布交由 `app-release` 或维护者执行。
