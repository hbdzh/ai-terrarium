---
name: github-readme-design
description: "Design, write, audit, or redesign a GitHub repository README and its visual presentation, screenshots, badges, download links, multilingual docs, and onboarding. Use for README creation, GitHub project homepage polish, documentation landing pages, or 开源项目首页、README 美化、中英文 README、安装说明. Not for release execution or general code documentation."
---

# GitHub README Design

为真实用户打造清晰、可信、有辨识度的 GitHub 项目首页。以产品定位、实际功能与可验证的安装路径为核心，避免写成纯技术栈堆砌或营销海报。

## 1. 收集事实与确定定位

- 读取现有 README、LICENSE、版本配置、应用入口、构建脚本、平台配置、发布工作流及已有视觉资产（Logo、截图、GIF）。
- 判断项目类型：面向普通用户的桌面/移动应用优先展示用途、界面效果与下载方式；开发库/CLI 优先展示安装、最小可运行示例与 API/命令用法。
- 整理事实清单：产品名、已实现功能、支持平台与架构、最低系统要求、安装渠道、许可证。明确区分**已发布**、**已实现未发布**与**计划中**。
- 复用已有品牌资产；若缺少截图，不编造虚假路径，在交付说明中列出待补充素材即可。
- 沿用项目已有语言习惯；提供中英文双语时保持互链、产品名不强行翻译、事实源一致。衍生或 fork 项目保留准确的原始署名与许可证说明。

## 2. 组织阅读结构

按项目类型裁剪章节，可参考 [README 结构与验收](references/readme-patterns.md)。面向普通用户的应用通常按以下顺序组织：

1. **首屏**：Logo（如有）、项目名、一句话产品定位，以及下载 / 文档 / 语言切换入口和少量真实状态徽章。
2. **视觉展示**：1 张最有代表性的主界面截图（必要时辅以少量有信息增量的截图）。
3. **核心功能**：按用户价值分组描述，而非罗列内部架构或所有菜单项。
4. **下载与安装**：平台、架构、最低系统要求、获取渠道与已知限制（如未签名版的系统提示）；将“直接下载”与“从源码构建”分开。
5. **进阶与社区**：详细文档入口（链接到 `docs/`）、贡献方式、许可证及必要的隐私/安全说明。

仅在确有需要时添加路线图、FAQ 或目录，不保留空章节。

## 3. 视觉与排版规范

- 以 GitHub Flavored Markdown 为主，首屏紧凑、留白适度、标题层级清晰；避免 emoji 堆叠、口号式形容词、徽章墙和过宽表格。
- 仅有限使用 GitHub 支持的 HTML（如居中排版、控制图片宽度、`<picture>` 适配深浅主题），正文保持 Markdown。
- 控制 Logo 尺寸以免挤占首屏下载入口；截图注意脱敏（不含真实密钥、个人账号或私有路径），使用有意义的 `alt` 文本。
- 徽章只展示可动态核实或确切存在的信息（如 Release 版本、License、CI 状态）。
- 安装命令、文件名与系统要求均来自仓库实际配置；如未签名，准确说明系统安全提示而非建议用户关闭系统防护。

## 4. 检查与交付

- 仅在用户要求修改时编辑 README 及相关文档；不改动业务代码或构建配置来迎合文案。
- 核对所有本地相对路径、图片引用、标题锚点与多语言互链；无法联网验证的外部链接标注“未联网核验”。
- 交付修改内容、关键结构调整说明、路径/链接核验结果，以及缺失的截图或待确认信息。不自动提交或推送。
