# Markion v0.9.0 最终发布核验

[正式版下载](https://github.com/willmove/markion/releases/tag/v0.9.0) · [中英文版本说明](../../release-notes/release-notes-v0.9.0.md) · [发布流程](https://github.com/willmove/markion/actions/runs/52943243438) · [包校验和](sha256sums.txt) · [完整核验数据](public-verification.json)

**2026-12-31 18:50:45 核验完成。** 本页时间均为北京时间。修订后的 v0.9.0 已发布，GitHub 和 OSS 均提供包含 [MAC-01 修复](https://github.com/willmove/markion/commit/0b37199b2a35bcdf56b5671e5427dd26f1affc84) 的构建。13 个发布任务全部通过。其余未完成的人工验收按本版授权记录为例外。

> **首批 v0.9.0 用户请重新下载安装。** 两批文件的名称、版本号相同，应用内更新可能不会提示。可用下表的 SHA-256 识别修订版。

## 发布身份与时间线

- GitHub 保留[首轮发布](https://github.com/willmove/markion/actions/runs/52936175940)的时间 17:33:53 和 Release ID `505161369`。经维护者授权，公开标签从 `5ef27ce6` 移至 `0b37199b2a35bcdf56b5671e5427dd26f1affc84`，重新构建并替换同版文件。附注标签对象为 `ebf4a3b28e749ce695c5c0635ed7769a036b8014`。核验时本地与远端 main 均指向该提交，工作区干净。
- 18:26:05 生成更新清单，18:45:48 生成 OSS 清单，18:46:27 完成 GitHub 附件替换，18:48:26 镜像任务通过。已回读最新正式版的标题、标签、双语说明和[完整变更对比](https://github.com/willmove/markion/compare/v0.8.3...v0.9.0)，确认无草稿或预发布标记。

## 回归与验收范围

- [首轮候选记录](../release-v0.9.0-preflight.md)保留原始失败与暂停结论。Windows [表格定位](table-retest.md)及[透明度测试退出](windows-alpha-retest.md)修复后复测通过。
- [MAC-01 复测](../../../openspec/changes/archive/2026-12-31-fix-visual-inline-drag-boundaries/verification.md)在 macOS arm64 开发版通过 55 项原生编辑与 4 项剪贴板检查，覆盖隐藏标记下的拖选、复制、剪切、替换和撤销。
- 本地 Windows 与[标签质量检查](https://github.com/willmove/markion/actions/runs/52943243438/job/163936027643)各 2,759 项通过、0 失败、7 默认忽略，包含 4 项新增拖选回归。OpenSpec 严格校验 143 项通过。
- Windows 便携 ZIP、两款 macOS 更新归档和两款 Linux DEB 的程序架构、内置更新公钥均正确。五份可执行文件均已变化，每份的 146 个示例和 MarkNice 清单的 29 个文件均与标签一致。可在[核验数据](public-verification.json)的 `payloads` 和 `smoke` 中查阅各平台的结果。
- 公开 DMG 的摘要与 [Apple Silicon](https://github.com/willmove/markion/actions/runs/52943243438/job/163935968842) 和 [Intel](https://github.com/willmove/markion/actions/runs/52943243438/job/163935970677) 安装任务相符。两种架构均通过 Developer ID 签名、公证票据和 Gatekeeper 检查，安装后成功打开可见窗口。
- 无 GPU 或系统 Vulkan 驱动时，两个 AppImage 均使用内置软件渲染。[x86_64](tag-appimage-x86_64.png) 与 [aarch64](tag-appimage-aarch64.png) 启动截图均显示编辑器工具栏、文档标签和输入区域。

**仅适用于 v0.9.0 的例外。** 维护者授权在部分实机环境与外部应用尚不齐备时发布。尚未完成的安装与数据保留、浏览器下载后的 Gatekeeper 首启、真实输入法、微信与 Office 等外部应用、十条旧版升级路径继续保留未验证状态。验签结果不能证明安装、授权提示、升级或数据保留在所有设备上均正常。

## 分发文件与签名

GitHub 的 24 个附件 ID 全部更换，13 个包的摘要均与首批不同。分别下载 GitHub 24 个附件与 OSS 27 个对象后，13 个包和 10 份签名在两端逐字节一致。包摘要匹配 GitHub 元数据、发布作业输出与[归档的 OSS 校验和](sha256sums.txt)，所有包均低于 60,000,000 字节。10 份签名和 GitHub 更新清单与签名任务的制品一致。使用 v0.8.3 便携版内置公钥逐包验证 Minisign 成功。

[GitHub 更新清单](https://github.com/willmove/markion/releases/download/v0.9.0/update.json)与 [OSS 更新清单](https://marknice.oss-cn-heyuan.aliyuncs.com/markion-releases/latest/update.json)在核验时均为 0.9.0。各含 5 个平台和 5 个系统包条目，URL 分别指向各自的下载源，签名内容一致。OSS 另含 manifest.json、packager.toml 和 sha256sums.txt。OSS 的 `latest/` 会随之后的版本更新，历史比对请使用本目录的记录。

| 下载文件 | 字节 | 更新签名 | SHA-256 |
| --- | ---: | --- | --- |
| [Markion_0.9.0_aarch64.app.tar.gz](https://github.com/willmove/markion/releases/download/v0.9.0/Markion_0.9.0_aarch64.app.tar.gz) | 29,975,745 | 通过 | `df06a52df9aa5d82f351bc8f53597f4749071cd52d1b0ea1aaac0b5ce45961d6` |
| [Markion_0.9.0_aarch64.dmg](https://github.com/willmove/markion/releases/download/v0.9.0/Markion_0.9.0_aarch64.dmg) | 30,046,735 | 无需独立更新签名 | `0bf7117c53606e9c7139d7059f695565cf0f5a36eae7ba7a272bc27a8d1c63bf` |
| [Markion_0.9.0_x64.app.tar.gz](https://github.com/willmove/markion/releases/download/v0.9.0/Markion_0.9.0_x64.app.tar.gz) | 31,697,478 | 通过 | `e71804b3ddbb6e73372b03aaed1d1e146979817a15eed1b8891b754c5a89cf20` |
| [Markion_0.9.0_x64.dmg](https://github.com/willmove/markion/releases/download/v0.9.0/Markion_0.9.0_x64.dmg) | 31,737,322 | 无需独立更新签名 | `141113539f66989b623772e46bd93afe7d0988da3e221208b852cbbe5283a4a2` |
| [markion-0.9.0-1-x86_64.pkg.tar.zst](https://github.com/willmove/markion/releases/download/v0.9.0/markion-0.9.0-1-x86_64.pkg.tar.zst) | 36,105,693 | 通过 | `ffcc4f74f99b700f8873c85d11bc35b6f40df6cffecfc45877f426dfb819f780` |
| [markion_0.9.0_aarch64.AppImage](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_aarch64.AppImage) | 56,336,768 | 通过 | `eb9d03d3f2b9e0701b5fe7f8bb604c56d79158de2c03926c1717a3cac337078d` |
| [markion_0.9.0_aarch64.rpm](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_aarch64.rpm) | 36,737,199 | 通过 | `1710fd456ddfe26446a12390bd09ab9a630fbef92361662ac5c80de8e5ad1c94` |
| [markion_0.9.0_amd64.deb](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_amd64.deb) | 40,581,266 | 通过 | `c1bdbec1df33bfc2f9bdd04200652885b0be6fc76923e07abea0eee20be80251` |
| [markion_0.9.0_arm64.deb](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_arm64.deb) | 36,434,242 | 通过 | `0671cde448761004b8fee87fc98c626924cc711f174377fd8b794856e7ce7355` |
| [markion_0.9.0_x64-portable.zip](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_x64-portable.zip) | 33,342,768 | 无需独立更新签名 | `ed8bfe7c03c7f460af87fbf8b5bb5218f1ed3ce75221356f122e135bea0fd559` |
| [markion_0.9.0_x64-setup.exe](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_x64-setup.exe) | 24,650,652 | 通过 | `ac4c6aa3d4a8ba26740971892feaf279afb9e126f3b651f4d62c3c45d1c0006d` |
| [markion_0.9.0_x86_64.AppImage](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_x86_64.AppImage) | 59,143,360 | 通过 | `1422bde67912c30522e24aeed71373d48c910e2d04781aef58598629d7ecb14d` |
| [markion_0.9.0_x86_64.rpm](https://github.com/willmove/markion/releases/download/v0.9.0/markion_0.9.0_x86_64.rpm) | 38,146,723 | 通过 | `f8817cab209566dc31b6895948c6e058d6881ccf665097d2b7236b9bd2face9d` |

## GitHub Actions

[修订版发布流程](https://github.com/willmove/markion/actions/runs/52943243438)首次运行时，[Apple Silicon 启动任务](https://github.com/willmove/markion/actions/runs/52943243438/job/163928605953)受托管运行器容量限制，排队 15 分钟后取消，未执行测试步骤。[GitHub 原始说明](attempt-1-arm64-annotations.json)。第二次运行沿用同一提交和已签名的构建，重试后全部通过。

| 任务与日志 | 结果 | 完成时间 |
| --- | --- | ---: |
| [构建 macOS Intel](https://github.com/willmove/markion/actions/runs/52943243438/job/163936012935) | 通过 | 18:07:51 |
| [构建 Windows x64](https://github.com/willmove/markion/actions/runs/52943243438/job/163935969272) | 通过 | 18:09:19 |
| [构建 macOS Apple Silicon](https://github.com/willmove/markion/actions/runs/52943243438/job/163935969793) | 通过 | 18:12:27 |
| [构建 Linux ARM64](https://github.com/willmove/markion/actions/runs/52943243438/job/163936021780) | 通过 | 18:14:47 |
| [标签提交质量检查](https://github.com/willmove/markion/actions/runs/52943243438/job/163936027643) | 通过 | 18:15:34 |
| [构建 Linux x86_64](https://github.com/willmove/markion/actions/runs/52943243438/job/163935968541) | 通过 | 18:23:51 |
| [ARM64 AppImage 无 GPU 启动](https://github.com/willmove/markion/actions/runs/52943243438/job/163935970284) | 通过 | 18:24:52 |
| [x86_64 AppImage 无 GPU 启动](https://github.com/willmove/markion/actions/runs/52943243438/job/163936018303) | 通过 | 18:25:01 |
| [Intel Mac 安装启动](https://github.com/willmove/markion/actions/runs/52943243438/job/163935970677) | 通过 | 18:25:50 |
| [签署更新包并生成清单](https://github.com/willmove/markion/actions/runs/52943243438/job/163935970688) | 通过 | 18:26:08 |
| [Apple Silicon 安装启动](https://github.com/willmove/markion/actions/runs/52943243438/job/163935968842) | 通过 | 18:45:37 |
| [发布 GitHub Release](https://github.com/willmove/markion/actions/runs/52943243438/job/163938704307) | 通过 | 18:46:30 |
| [同步至阿里云 OSS](https://github.com/willmove/markion/actions/runs/52943243438/job/163938704299) | 通过 | 18:48:26 |
