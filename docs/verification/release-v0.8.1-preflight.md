# Markion v0.8.1 发布验收记录

## 候选和发布决定 · 2026-12-23（UTC+8）

从 [v0.8.0](https://github.com/willmove/markion/releases/tag/v0.8.0) 到 [main 1304004c](https://github.com/willmove/markion/commit/1304004cd4e61f7bfa6fa298bec3b2880a722a73) 的变更包含 Markdown 排版、表格、保存和 Linux 兼容性修复。[分支质量检查](https://github.com/willmove/markion/actions/runs/51253913654)通过。[分支打包](https://github.com/willmove/markion/actions/runs/51253913693)的 Windows、Linux 和 macOS Intel 交叉构建通过。[Apple Silicon 作业](https://github.com/willmove/markion/actions/runs/51253913693/job/158331980414)因托管运行器容量不足未执行。标签工作流须重新验证全部架构。

维护者在 2026-12-23 的发布指令中明确授权仅本版的实机验收例外 **V081-EX-01**。当前仅有 Windows 工作站，缺少其余桌面、专用安装和升级环境。本轮未发现未解决的 P0 失败。已知 P0 失败、自动化质量检查、全平台构建、签名、公证、自动启动、GitHub 发布及 OSS 镜像均不在例外内。

- Windows NSIS 安装、两种 Mac、Linux X11 和 Wayland 未覆盖的原生操作，含保存、表格、实际输入法、各安装格式、浏览器下载后在启用 Gatekeeper 的 Mac 上首次启动，均保留未验状态。自动启动只证明对应包能打开窗口。
- [浏览器、微信与 Office 互操作](../marknice-workspace-release-evidence.md)、[真实来源 DOCX 兼容性](../docx-import-compatibility.md)和其余[实机用例](../testing/README.md)未完整覆盖。Windows NSIS、两种 macOS 应用、Linux AppImage、DEB、RPM 和 pacman 从 v0.8.0 升级以及取消、失败回退和未保存保护均缺少干净环境验证。仍有安装、输入、互操作与升级风险。未验项不计为通过。

## 自动化

Windows 11 专业版 x64 10.0.26300，Rust/Cargo 1.100.1，PowerShell 7.7.0，Python 3.14.7。应用版本差异只有 Cargo.toml、Cargo.lock 和 packager.toml，三文件 Git 补丁 SHA-256 为 `f2327fa9bcdc31d4d03ccf02d87c95f783dc4545cf7202a6589d0c079ec676a0`。Cargo 检查通过，全部 11 个工作区包均解析为 0.8.1。旧配置的新增可选项有默认值，文档无需转换。

[质量门禁摘要](release-v0.8.1/workspace.txt)记录格式、Clippy、`cargo test --workspace`（2714 通过，0 失败，6 默认忽略）、MarkNice 29 文件和 OpenSpec 严格校验 139 项。编译及 Clippy 有非阻断警告。另行通过 144 个 Markdown 示例和 62 组用例资料检查。

五项默认忽略测试已单独通过，含 Pandoc 3.11 的两项 DOCX 测试、远程图片、GitHub 更新查询和 Windows 透明度。缺少 XeLaTeX，未运行 Pandoc PDF 测试。Windows 透明度测试首次合跑和两种合成模式首次单跑的像素样本符合预期，但测试线程销毁时 AccessKit 焦点回调访问线程局部存储失败，进程以 `0xc0000409` 退出。关闭本次桌面自动化会话后，同一测试程序两种模式及原组合复跑均正常通过。该现象出现在测试进程退出时，未在便携应用中观察到。

## Windows 候选实测

[候选制品](https://github.com/willmove/markion/actions/runs/51253913693/job/158332036002)取自干净的 1304004c，版本号仍为 0.8.0。GitHub 制品 SHA-256 为 `2e46481885aae6fbb50338b82410fff853cc7b6a7ba0ca8a3fa709ea27faebe4`。[包与资源身份](release-v0.8.1/windows-candidate.json) · [逐项结果](release-v0.8.1/windows-candidate.csv)

- 使用 PowerShell 和 7-Zip 26.03 分别解开 ZIP 与 NSIS，两份 markion.exe 和 233 个资源的摘要逐项相同。各包 146 个示例文件与该提交的 Windows Git 导出完全一致，29 个 MarkNice 文件验证通过。仅运行便携版。
- 独立目录 `target/tmp/release-qa/v081-1304004c-01`，素材清单 SHA-256 为 `f2ea48d67f62b383cdc92dce5772fa379cbb495f0dd93dc050ccae3b303723aa`。启动 `candidate/portable/Markion/markion.exe`（PID 40904）。大纲切换写入 `profile/roaming/Markion`，日志写入 `profile/local/Markion/Logs`。测试进程已正常退出。
- 在可视编辑中点击合成文档的表格末格，按 Enter 后光标进入表下新段落，输入数字 7。保存、撤销输入后保存、再撤销换行后保存，分别为 37、36、33 字节，三次全文与独立预期完全一致。两次撤销后光标回到末格。证据路径相对上述运行目录。仅覆盖列明变体。

[发布说明](../release-notes/release-notes-v0.8.1.md) · [版本对比](https://github.com/willmove/markion/compare/v0.8.0...v0.8.1)

## 公开发布与复核 · 2026-12-23（UTC+8）

[Markion v0.8.1](https://github.com/willmove/markion/releases/tag/v0.8.1) 于 14:43 公开。附注标签指向 [68467189](https://github.com/willmove/markion/commit/68467189a052f3edf474f3ad00746cf57b47ab14)。[标签工作流](https://github.com/willmove/markion/actions/runs/51262843815)首次运行的 11 个作业全部成功。[同一提交的 main 质量检查](https://github.com/willmove/markion/actions/runs/51262842623)通过。[发布提交的分支打包](https://github.com/willmove/markion/actions/runs/51262842823)在 Windows、Linux 和 Intel 上成功。Apple Silicon 两次未取得运行器，第三次排队时被 [#165](https://github.com/willmove/markion/pull/165) 合入触发的新任务取代。该变更只调整分支打包工作流。标签的两种 Mac 构建及安装后启动均已单独完成。

- [公开资产记录](release-v0.8.1/public-verification.json)包含 GitHub 10 个发布包、7 份签名和 `update.json`。GitHub 的 NSIS 下载超时后续传成功。GitHub 与 OSS 分别下载的 10 个包逐一匹配 GitHub 资产摘要和镜像校验清单。OSS 的 21 个对象可下载，`manifest.json`、`update.json` 与 `packager.toml` 均为 0.8.1。两侧更新清单的 4 个平台和 3 个系统包均指向本渠道，格式、签名与附件一致。[签名作业](https://github.com/willmove/markion/actions/runs/51262843815/job/158361106030)使用 Minisign 验证了 7 个包。
- [Apple Silicon](https://github.com/willmove/markion/actions/runs/51262843815/job/158361106179) 和 [Intel](https://github.com/willmove/markion/actions/runs/51262843815/job/158361106223) 在对应架构执行 `verify-macos-release.sh`，核验 DMG 和内嵌应用的 Developer ID 签名、公证票据和架构，安装后均打开可见窗口。两个公开 DMG 的 SHA-256 分别与启动记录一致。
- [Linux 构建](https://github.com/willmove/markion/actions/runs/51262843815/job/158348810759)验证了 glibc 2.31、Mesa 20.0 llvmpipe 文字渲染、缺少桌面文件选择服务和仅支持文件的旧版服务、Arch 用户空间安装及四种包的资源。[AppImage 启动](https://github.com/willmove/markion/actions/runs/51262843815/job/158361106044)通过。未在银河麒麟或 Omarchy 桌面手动复测正式包。
- [Windows 正式制品](https://github.com/willmove/markion/actions/runs/51262843815/job/158348811507)的 ZIP 和 NSIS 与两个渠道的公开包一致。两份程序相同且不同于候选，233 个资源的清单摘要与候选一致，逐包验证 146 个示例和 29 个 MarkNice 文件。[身份](release-v0.8.1/windows-final.json) · [结果](release-v0.8.1/windows-final.csv)
- 正式版测试目录 `target/tmp/release-qa/v081-final-68467189-01` 使用新的素材副本和独立配置，素材清单与候选相同。PID 13748 启动并打开指定测试文件，桌面锁定使窗口无法激活。未验证窗口内容、表后续写、保存及撤销，保留 BLOCKED。复核时进程已退出，合成文件 33 字节未变。未安装 NSIS。

V081-EX-01 继续适用于前述未验范围。正式包签名验证与自动启动不涵盖旧版到新版的实际升级。
