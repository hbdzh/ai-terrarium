# 平台发布矩阵

仅处理仓库实际支持且在本次发布范围内的平台。

| 目标 | 常见产物 | 核对重点 |
| --- | --- | --- |
| Windows | EXE、MSI、MSIX、Portable ZIP | x64/ARM64 目标；安装/卸载/升级；Authenticode 签名；WebView2 等运行库依赖 |
| macOS | DMG、PKG、.app ZIP | Apple Silicon/Intel/Universal；Developer ID 签名/公证（站外）或 App Store 链路；干净系统启动 |
| Android | 签名 APK、AAB | ABI、minSdk/targetSdk、applicationId、versionCode/Name、签名证书连续性 |
| HarmonyOS | HAP（测试/设备安装）、APP（AGC 上架） | DevEco/Hvigor、bundleName、versionCode、签名/Profile、真机与 AGC 流程 |
| OpenHarmony | 设备要求的 HAP 或特定格式 | 区分 OpenHarmony 设备包与商业 HarmonyOS；遵循设备厂商或项目规范 |
| 其他（按项目） | Linux AppImage/deb/rpm、iOS IPA | 仅在确有支持与工具链时纳入 |

## Windows

- 确认打包技术栈（原生、Tauri、Electron、.NET 等）与目标架构，不默认假设同时支持 x64 与 ARM64。
- 核对安装范围（单用户/系统级）、管理员权限、WebView2/运行时依赖及升级时用户数据保留。
- 有证书策略时使用授权证书及时间戳服务签名并验证（`signtool`）；无签名时明确提示系统可能触发 SmartScreen 警告。
- 参考：<https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool>

## macOS

- 核对 deployment target、架构与 entitlements；Universal 产物需确保主程序与嵌套 native 动态库/helper 均包含双架构。
- 区分站外分发与 Mac App Store：站外分发需 Developer ID 签名、hardened runtime、公证（notarization）与 staple；不要将本地 ad hoc 签名当作已公证分发包。
- 保持既有签名身份与 bundle identifier，避免破坏用户升级与钥匙串/数据访问权限。
- 参考：<https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution>

## Android

- 明确 APK（可直接安装）与 AAB（Google Play 等商店分发格式）的用途差异。
- 核查 release variant、包名、ABI、min/target SDK、版本号及签名指纹；保持 release keystore 连续性，区分 Google Play App Signing 的 app signing key 与 upload key。
- 设备/模拟器测试重点覆盖目标 API/ABI、权限弹窗、首次启动、数据保留与覆盖升级。
- 参考：<https://developer.android.com/studio/publish/app-signing> · <https://developer.android.com/guide/app-bundle>

## HarmonyOS / OpenHarmony

- 明确项目类型：原生 HarmonyOS（商业发行代际）、OpenHarmony 设备应用、还是跨平台框架适配（如 Tauri OHOS）。不混用 Android APK 与 HarmonyOS 包，也不将 OpenHarmony 验证等同于商业 HarmonyOS 真机验证。
- 从项目文件（`build-profile.json5`、`app.json5`、`module.json5`、`oh-package.json5` 等）读取 SDK/API 版本、Hvigor/ohpm 配置、bundleName、ABI 与模块组合，优先使用项目自带 wrapper。
- **HAP vs APP**：HAP 用于真机调试/测试安装（受签名与 Profile 设备列表限制）；上架 AppGallery Connect（AGC）使用 Release APP 包。注意区分调试 Profile 与发布 Profile。
- DevEco Studio / AGC 较新版本支持上传 APP 后由 AGC 重签名，旧流程需构建前手动签名，以项目实际使用的工具链版本为准。
- 若 CI 缺乏对应 SDK 或证书，采用受控自托管 runner 或本地构建后核验上传。
- 参考：<https://developer.huawei.com/consumer/cn/doc/HarmonyOS-Guides/ide-publish-app/> · <https://developer.huawei.com/consumer/en/doc/app/agc-help-releasefaq-0000001110342644/>
