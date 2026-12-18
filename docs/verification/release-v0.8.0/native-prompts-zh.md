# Markion v0.8.0 各平台提示词

每段均可单独完整复制，其他平台不需要先拿到 Linux 工作区。

# Markion v0.8.0 候选验收 · Windows x86_64

维护者已要求先完成其他系统实机验收。当前阶段只做候选包测试，回传结果后停止，正式包步骤请留到 v0.8.0 发布后另行执行。候选包不带正式版更新公钥，预期不能模拟正式签名升级。请在当前机器按 Markion 仓库的 AGENTS.md、docs/release-process.md 第 4.1、6、8 节和 docs/testing/README.md、human-runbook.md、codex-runbook.md 执行 v0.8.0 实机验收。只做验证，不发布、不推标签、不修改产品或日常数据。先确认系统、CPU、图形会话、权限和目标包身份。在专用测试账户或 VM 使用独立配置和文档，保留原有进程。没有隔离环境时不要覆盖安装、卸载或升级日用软件。

候选阶段使用 [main 构建 50091042459](https://github.com/willmove/markion/actions/runs/50091042459) 的制品，提交 89c0a89ca647063860e98ab17b8e9f625a2b53e3。优先用本验收包 packages 目录内的制品，按下方哈希逐个核验。如果只有提示词，使用下方命令下载。包内显示旧版号 0.7.7，应按候选提交识别，勿混用已发布的 v0.7.7。本次不下载任何正式包。记录程序和资源哈希、测试 PID、系统版本、缩放、GPU、输入法、浏览器和 Office 版本。

运行 python docs/testing/fixtures/prepare.py prepare --output target/tmp/release-qa/v080-唯一编号，验证 baseline 和工作副本。先做 P01，再按 D、E、R、W、X、G、A、P 执行所有适用 P0/P1，实际使用各包，拆分输入法、取消和失败分支。用真实键鼠和输入法，验证新建稿首次撤销、普通与表格拼音上屏、保存及一次撤销的完整字节、自动保存与恢复、四种视图、快速打开、搜索范围和返回定位、旧 set-edit-mode 绑定迁移、导出前检查、1 MiB 文档滚动跳尾后连续输入 96 字和撤销。核对离线样例、模板链接与图片，执行 MarkNice 默认浏览器、微信粘贴、Word 及第二查看器互操作矩阵，仅用合成内容，不实际发送或发布。Git 仅用本地 remote，AI 仅用无密钥 mock。不得把 UI 回调或自动测试填作真实输入。

正式包逐包做 P01/P02/P06/P07，并复测保存、系统 IME、表格。干净环境从官方 v0.7.7 验证脏文档阻止升级、保存后验签、取消和失败可恢复、升级后重启与配置保留，不改生产端点。若发现 P0 立即回报最短复现、完整环境、日志和前后内容，保留现场。交回 release-report.md、results.csv、包和程序 SHA-256、证据目录、失败与缺失清单。系统缺失记 BLOCKED，未执行记 NOT_RUN，不擅自豁免。仅退出自己启动的测试程序。

## 本机重点

使用 markion-windows-x86_64。NSIS 和 portable ZIP 分开执行，检查当前用户安装、开始菜单、卸载与数据保留、ZIP 顶层结构和资源。测试微软拼音、CF_HTML、中文路径、系统保存对话框和真实 DPI。签名更新从已安装 NSIS 版开始，核验被动安装与手动回退。便携 ZIP 单独记录手动替换。记录实际 SmartScreen 提示，不绕过安全策略。

## 执行与回传

有现成仓库时，先核对 git rev-parse HEAD。若当前工作区有改动，保留原状，在新目录用独立工作树检出指定提交。只有验收包时，可从解压目录使用自带的 docs/testing 素材与模板。自动化门禁另需完整仓库，无法执行的部分如实列出。先执行 python docs/testing/fixtures/prepare.py check。

仅在候选包内验证功能。不要将此构建用于生产升级；候选的版本号与上一稳定版相同。包哈希不匹配时停止并反馈，不用相似文件替换。macOS 临时签名仅用于开发测试，保持 Gatekeeper 与系统安全策略开启，受阻时记录提示，不移除隔离属性。使用真实微信、Office 客户端时，只使用已授权的专用测试环境，粘贴后不发送。

回传一个以平台、架构、日期和 89c0a89 命名的 ZIP。包含 release-report.md、逐项填写的 results.csv、系统与包身份记录、失败复现、脱敏日志和关键截图，注明 PASS、FAIL、BLOCKED、NOT_RUN、SKIP、N/A 数量。不得包含凭据、一次性预览网址、个人文件或私有路径。请直接交还维护者，不上传、不提交或推送，不建标签。

## 候选包下载与校验

如需从 GitHub 重新下载，在全新位置执行以下命令。需要有 Actions 制品读取权限。

```sh
gh run download 50091042459 -R willmove/markion -n markion-windows-x86_64 -D candidate-89c0a89-windows-x64
```

候选包的 SHA-256 如下。请根据当前系统使用 Get-FileHash、shasum -a 256 或 sha256sum 核对。

```text
5a33a0ccf63e75c8cbb39ee13633439f2c432ddb75cabac857857f8ecb60d111  markion_0.7.7_x64-portable.zip
ebe55818061e9bf91ad22fd88666afc31d7a0e025f179835f622676fd2a03c18  markion_0.7.7_x64-setup.exe
```


---

# Markion v0.8.0 候选验收 · macOS Apple Silicon

维护者已要求先完成其他系统实机验收。当前阶段只做候选包测试，回传结果后停止，正式包步骤请留到 v0.8.0 发布后另行执行。候选包不带正式版更新公钥，预期不能模拟正式签名升级。请在当前机器按 Markion 仓库的 AGENTS.md、docs/release-process.md 第 4.1、6、8 节和 docs/testing/README.md、human-runbook.md、codex-runbook.md 执行 v0.8.0 实机验收。只做验证，不发布、不推标签、不修改产品或日常数据。先确认系统、CPU、图形会话、权限和目标包身份。在专用测试账户或 VM 使用独立配置和文档，保留原有进程。没有隔离环境时不要覆盖安装、卸载或升级日用软件。

候选阶段使用 [main 构建 50091042459](https://github.com/willmove/markion/actions/runs/50091042459) 的制品，提交 89c0a89ca647063860e98ab17b8e9f625a2b53e3。优先用本验收包 packages 目录内的制品，按下方哈希逐个核验。如果只有提示词，使用下方命令下载。包内显示旧版号 0.7.7，应按候选提交识别，勿混用已发布的 v0.7.7。本次不下载任何正式包。记录程序和资源哈希、测试 PID、系统版本、缩放、GPU、输入法、浏览器和 Office 版本。

运行 python docs/testing/fixtures/prepare.py prepare --output target/tmp/release-qa/v080-唯一编号，验证 baseline 和工作副本。先做 P01，再按 D、E、R、W、X、G、A、P 执行所有适用 P0/P1，实际使用各包，拆分输入法、取消和失败分支。用真实键鼠和输入法，验证新建稿首次撤销、普通与表格拼音上屏、保存及一次撤销的完整字节、自动保存与恢复、四种视图、快速打开、搜索范围和返回定位、旧 set-edit-mode 绑定迁移、导出前检查、1 MiB 文档滚动跳尾后连续输入 96 字和撤销。核对离线样例、模板链接与图片，执行 MarkNice 默认浏览器、微信粘贴、Word 及第二查看器互操作矩阵，仅用合成内容，不实际发送或发布。Git 仅用本地 remote，AI 仅用无密钥 mock。不得把 UI 回调或自动测试填作真实输入。

正式包逐包做 P01/P02/P06/P07，并复测保存、系统 IME、表格。干净环境从官方 v0.7.7 验证脏文档阻止升级、保存后验签、取消和失败可恢复、升级后重启与配置保留，不改生产端点。若发现 P0 立即回报最短复现、完整环境、日志和前后内容，保留现场。交回 release-report.md、results.csv、包和程序 SHA-256、证据目录、失败与缺失清单。系统缺失记 BLOCKED，未执行记 NOT_RUN，不擅自豁免。仅退出自己启动的测试程序。

## 本机重点

使用 markion-macos-arm64 和对应 aarch64 DMG。核实 arm64 原生运行。候选为临时签名。正式包保持 Gatekeeper 开启，用浏览器下载、通过 Finder 拖入 Applications 并首次打开，保留隔离属性。按 scripts/verify-macos-release.sh 的参数要求检查 DMG、挂载应用的 Developer ID、staple、公证、架构和 SHA-256。测系统简体拼音、Cmd/Option、public.html、原生缩放。升级用安装好的 v0.7.7，验证 aarch64.app.tar.gz 的签名、应用原子替换及重启。

## 执行与回传

有现成仓库时，先核对 git rev-parse HEAD。若当前工作区有改动，保留原状，在新目录用独立工作树检出指定提交。只有验收包时，可从解压目录使用自带的 docs/testing 素材与模板。自动化门禁另需完整仓库，无法执行的部分如实列出。先执行 python docs/testing/fixtures/prepare.py check。

仅在候选包内验证功能。不要将此构建用于生产升级；候选的版本号与上一稳定版相同。包哈希不匹配时停止并反馈，不用相似文件替换。macOS 临时签名仅用于开发测试，保持 Gatekeeper 与系统安全策略开启，受阻时记录提示，不移除隔离属性。使用真实微信、Office 客户端时，只使用已授权的专用测试环境，粘贴后不发送。

回传一个以平台、架构、日期和 89c0a89 命名的 ZIP。包含 release-report.md、逐项填写的 results.csv、系统与包身份记录、失败复现、脱敏日志和关键截图，注明 PASS、FAIL、BLOCKED、NOT_RUN、SKIP、N/A 数量。不得包含凭据、一次性预览网址、个人文件或私有路径。请直接交还维护者，不上传、不提交或推送，不建标签。

## 候选包下载与校验

如需从 GitHub 重新下载，在全新位置执行以下命令。需要有 Actions 制品读取权限。

```sh
gh run download 50091042459 -R willmove/markion -n markion-macos-arm64 -D candidate-89c0a89-macos-arm64
```

候选包的 SHA-256 如下。请根据当前系统使用 Get-FileHash、shasum -a 256 或 sha256sum 核对。

```text
da051449d638c26cefcb23c5c8048dee1b10bdab24991a39633f33872080c9ef  Markion_0.7.7_aarch64.app.tar.gz
3dbe4bba7f3ffb13edc66372e8c49ba93606b09f427ffcfe7f8beb7b4c878d38  Markion_0.7.7_aarch64.dmg
```


---

# Markion v0.8.0 候选验收 · macOS Intel

维护者已要求先完成其他系统实机验收。当前阶段只做候选包测试，回传结果后停止，正式包步骤请留到 v0.8.0 发布后另行执行。候选包不带正式版更新公钥，预期不能模拟正式签名升级。请在当前机器按 Markion 仓库的 AGENTS.md、docs/release-process.md 第 4.1、6、8 节和 docs/testing/README.md、human-runbook.md、codex-runbook.md 执行 v0.8.0 实机验收。只做验证，不发布、不推标签、不修改产品或日常数据。先确认系统、CPU、图形会话、权限和目标包身份。在专用测试账户或 VM 使用独立配置和文档，保留原有进程。没有隔离环境时不要覆盖安装、卸载或升级日用软件。

候选阶段使用 [main 构建 50091042459](https://github.com/willmove/markion/actions/runs/50091042459) 的制品，提交 89c0a89ca647063860e98ab17b8e9f625a2b53e3。优先用本验收包 packages 目录内的制品，按下方哈希逐个核验。如果只有提示词，使用下方命令下载。包内显示旧版号 0.7.7，应按候选提交识别，勿混用已发布的 v0.7.7。本次不下载任何正式包。记录程序和资源哈希、测试 PID、系统版本、缩放、GPU、输入法、浏览器和 Office 版本。

运行 python docs/testing/fixtures/prepare.py prepare --output target/tmp/release-qa/v080-唯一编号，验证 baseline 和工作副本。先做 P01，再按 D、E、R、W、X、G、A、P 执行所有适用 P0/P1，实际使用各包，拆分输入法、取消和失败分支。用真实键鼠和输入法，验证新建稿首次撤销、普通与表格拼音上屏、保存及一次撤销的完整字节、自动保存与恢复、四种视图、快速打开、搜索范围和返回定位、旧 set-edit-mode 绑定迁移、导出前检查、1 MiB 文档滚动跳尾后连续输入 96 字和撤销。核对离线样例、模板链接与图片，执行 MarkNice 默认浏览器、微信粘贴、Word 及第二查看器互操作矩阵，仅用合成内容，不实际发送或发布。Git 仅用本地 remote，AI 仅用无密钥 mock。不得把 UI 回调或自动测试填作真实输入。

正式包逐包做 P01/P02/P06/P07，并复测保存、系统 IME、表格。干净环境从官方 v0.7.7 验证脏文档阻止升级、保存后验签、取消和失败可恢复、升级后重启与配置保留，不改生产端点。若发现 P0 立即回报最短复现、完整环境、日志和前后内容，保留现场。交回 release-report.md、results.csv、包和程序 SHA-256、证据目录、失败与缺失清单。系统缺失记 BLOCKED，未执行记 NOT_RUN，不擅自豁免。仅退出自己启动的测试程序。

## 本机重点

使用 markion-macos-x86_64 和对应 x64 DMG。在真实 Intel Mac 核实 x86_64 原生运行，不接受 Apple Silicon 转译替代。候选为临时签名。正式包保持 Gatekeeper 开启，用浏览器下载、通过 Finder 拖入 Applications 并首次打开，保留隔离属性。按 scripts/verify-macos-release.sh 的参数要求检查 DMG、挂载应用的 Developer ID、staple、公证、架构和 SHA-256。测系统简体拼音、Cmd/Option、public.html、原生缩放。升级用安装好的 v0.7.7，验证 x64.app.tar.gz 的签名、应用原子替换及重启。

## 执行与回传

有现成仓库时，先核对 git rev-parse HEAD。若当前工作区有改动，保留原状，在新目录用独立工作树检出指定提交。只有验收包时，可从解压目录使用自带的 docs/testing 素材与模板。自动化门禁另需完整仓库，无法执行的部分如实列出。先执行 python docs/testing/fixtures/prepare.py check。

仅在候选包内验证功能。不要将此构建用于生产升级；候选的版本号与上一稳定版相同。包哈希不匹配时停止并反馈，不用相似文件替换。macOS 临时签名仅用于开发测试，保持 Gatekeeper 与系统安全策略开启，受阻时记录提示，不移除隔离属性。使用真实微信、Office 客户端时，只使用已授权的专用测试环境，粘贴后不发送。

回传一个以平台、架构、日期和 89c0a89 命名的 ZIP。包含 release-report.md、逐项填写的 results.csv、系统与包身份记录、失败复现、脱敏日志和关键截图，注明 PASS、FAIL、BLOCKED、NOT_RUN、SKIP、N/A 数量。不得包含凭据、一次性预览网址、个人文件或私有路径。请直接交还维护者，不上传、不提交或推送，不建标签。

## 候选包下载与校验

如需从 GitHub 重新下载，在全新位置执行以下命令。需要有 Actions 制品读取权限。

```sh
gh run download 50091042459 -R willmove/markion -n markion-macos-x86_64 -D candidate-89c0a89-macos-intel
```

候选包的 SHA-256 如下。请根据当前系统使用 Get-FileHash、shasum -a 256 或 sha256sum 核对。

```text
f02568d0755d1a5b9393e7ee8baf592ca086a740fab8bd313beb6cadc30c9749  Markion_0.7.7_x64.app.tar.gz
9722b0933f8243c519b9c9741d2e29cbdc0651651b56b6843752170ba5d6ce5e  Markion_0.7.7_x64.dmg
```


---

# Markion v0.8.0 候选验收 · Linux Wayland 与其他发行版

维护者已要求先完成其他系统实机验收。当前阶段只做候选包测试，回传结果后停止，正式包步骤请留到 v0.8.0 发布后另行执行。候选包不带正式版更新公钥，预期不能模拟正式签名升级。请在当前机器按 Markion 仓库的 AGENTS.md、docs/release-process.md 第 4.1、6、8 节和 docs/testing/README.md、human-runbook.md、codex-runbook.md 执行 v0.8.0 实机验收。只做验证，不发布、不推标签、不修改产品或日常数据。先确认系统、CPU、图形会话、权限和目标包身份。在专用测试账户或 VM 使用独立配置和文档，保留原有进程。没有隔离环境时不要覆盖安装、卸载或升级日用软件。

候选阶段使用 [main 构建 50091042459](https://github.com/willmove/markion/actions/runs/50091042459) 的制品，提交 89c0a89ca647063860e98ab17b8e9f625a2b53e3。优先用本验收包 packages 目录内的制品，按下方哈希逐个核验。如果只有提示词，使用下方命令下载。包内显示旧版号 0.7.7，应按候选提交识别，勿混用已发布的 v0.7.7。本次不下载任何正式包。记录程序和资源哈希、测试 PID、系统版本、缩放、GPU、输入法、浏览器和 Office 版本。

运行 python docs/testing/fixtures/prepare.py prepare --output target/tmp/release-qa/v080-唯一编号，验证 baseline 和工作副本。先做 P01，再按 D、E、R、W、X、G、A、P 执行所有适用 P0/P1，实际使用各包，拆分输入法、取消和失败分支。用真实键鼠和输入法，验证新建稿首次撤销、普通与表格拼音上屏、保存及一次撤销的完整字节、自动保存与恢复、四种视图、快速打开、搜索范围和返回定位、旧 set-edit-mode 绑定迁移、导出前检查、1 MiB 文档滚动跳尾后连续输入 96 字和撤销。核对离线样例、模板链接与图片，执行 MarkNice 默认浏览器、微信粘贴、Word 及第二查看器互操作矩阵，仅用合成内容，不实际发送或发布。Git 仅用本地 remote，AI 仅用无密钥 mock。不得把 UI 回调或自动测试填作真实输入。

正式包逐包做 P01/P02/P06/P07，并复测保存、系统 IME、表格。干净环境从官方 v0.7.7 验证脏文档阻止升级、保存后验签、取消和失败可恢复、升级后重启与配置保留，不改生产端点。若发现 P0 立即回报最短复现、完整环境、日志和前后内容，保留现场。交回 release-report.md、results.csv、包和程序 SHA-256、证据目录、失败与缺失清单。系统缺失记 BLOCKED，未执行记 NOT_RUN，不擅自豁免。仅退出自己启动的测试程序。

## 本机重点

使用 markion-linux-x86_64。分别在原生 Wayland、适用的 X11 会话和兼容发行版验证 DEB、RPM、Arch/Omarchy pacman 及 AppImage。记录 compositor、实际显示协议、Fcitx/IBus、中文和韩文输入、窗口四角和首帧光标、剪贴板与 GPU/软件 Vulkan。AppImage 从可写位置直接启动并验证原位更新，不能只跑解包后的程序。DEB、RPM、pacman 从旧版分别验证系统包管理器、PolicyKit 取消与允许、签名和 /usr/bin/markion 重启。在专用环境核实没有覆盖用户文档。

本次 Linux X11 的 FUSE 挂载在隔离环境受限，请补测可用 FUSE 的原生系统。Wayland 要区分原生协议与 XWayland。在对应发行版的专用账户或可恢复虚拟机验证安装、移除和保留文档，分平台回传。

## 执行与回传

有现成仓库时，先核对 git rev-parse HEAD。若当前工作区有改动，保留原状，在新目录用独立工作树检出指定提交。只有验收包时，可从解压目录使用自带的 docs/testing 素材与模板。自动化门禁另需完整仓库，无法执行的部分如实列出。先执行 python docs/testing/fixtures/prepare.py check。

仅在候选包内验证功能。不要将此构建用于生产升级；候选的版本号与上一稳定版相同。包哈希不匹配时停止并反馈，不用相似文件替换。macOS 临时签名仅用于开发测试，保持 Gatekeeper 与系统安全策略开启，受阻时记录提示，不移除隔离属性。使用真实微信、Office 客户端时，只使用已授权的专用测试环境，粘贴后不发送。

回传一个以平台、架构、日期和 89c0a89 命名的 ZIP。包含 release-report.md、逐项填写的 results.csv、系统与包身份记录、失败复现、脱敏日志和关键截图，注明 PASS、FAIL、BLOCKED、NOT_RUN、SKIP、N/A 数量。不得包含凭据、一次性预览网址、个人文件或私有路径。请直接交还维护者，不上传、不提交或推送，不建标签。

## 候选包下载与校验

如需从 GitHub 重新下载，在全新位置执行以下命令。需要有 Actions 制品读取权限。

```sh
gh run download 50091042459 -R willmove/markion -n markion-linux-x86_64 -D candidate-89c0a89-linux-x64
```

候选包的 SHA-256 如下。请根据当前系统使用 Get-FileHash、shasum -a 256 或 sha256sum 核对。

```text
b4612054a9c5a33b3fb05b0bdf91179f32292243a57d09dcb9ca2ff08b57c5f7  markion-0.7.7-1-x86_64.pkg.tar.zst
1eb0d3065509ab5b8bef43acd836b4c9039f7b44dade2b6cfd69421e36dac0fe  markion_0.7.7_x86_64.AppImage
b7a5219417a4df64c0c9a9ddb1ff7b216f79fae68cb44f6cf31ef90787ac4782  markion_0.7.7_amd64.deb
bb7aff4c1facc814da43601fc0b2661ff4fb7491b5e9639c352eae25e08f4990  markion_0.7.7_x86_64.rpm
```
