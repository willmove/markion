# 第三阶段验收 · 高效流畅

2026-12-16，在 Apple Silicon 原生窗口使用隔离的本地会话验证。分支 `feat/efficient-navigation-phase3`，基线 [acac88b](https://github.com/willmove/markion/commit/acac88b2d79d1885c4d29817675a5d7941948c39)，应用验收提交 [154c416](https://github.com/willmove/markion/commit/154c41698602a986ce9ec0aa8590d8f415e1c4d5)。[使用指南](../user-guide.md) · [快捷键](../keyboard-shortcuts.md) · [OpenSpec 归档](../../openspec/changes/archive/2026-12-16-enable-efficient-navigation/tasks.md) · [第四阶段接续](../lightweight-workspace-phase4-handoff.md)

## 工作区和工具链

远端主干 `80e1a6f` 已在第二阶段历史内，第一阶段 `7155b5b` 也已包含。开工时没有第三阶段分支，未找到以第二或第三阶段分支为头的 PR。从第二阶段远端建立独立工作树，在新分支执行 `git merge --ff-only origin/main`，已是最新。没有改动主工作区、合入主干或发布。

Mac mini M4，macOS 27.2.1 (26B131)，1920 × 1080，60 Hz，1× 显示。Rust 和 Cargo 1.100.1，OpenSpec 1.13.0 与 `.github/workflows/quality.yml` 一致。使用锁定依赖的开发构建，未计入发布包或性能基准。分别隔离 HOME、CFFIXED_USER_HOME 和 XDG 配置、缓存、数据目录，关闭单实例复用。基线候选停顿单独开启一秒自动保存，导航夹具关闭自动保存，并在退出后核验源文件。

## 基线复核

在本机重新构建第二阶段，12 个针对性自动测试通过。原生 GPUI 窗口另做以下检查。

| 操作 | 观察 |
| --- | --- |
| 634 项目录外部增至 635，筛选、像素滚动并打开末项 | 打开 `note-0635.md`。造成内外两份修改后保存触发[磁盘冲突](efficient-navigation-phase3/baseline-conflict.png)，取消后外部内容 `external survives` 仍在，再显式重载 |
| [系统拼音组字](efficient-navigation-phase3/baseline-ime.png)停留约 1.85 秒 | 预编辑期间文件仍为 0 字节，确认后保存「采用」 |
| 可视编辑、源码、分栏在 CRLF 行尾输入 x，保存并撤销再保存 | 从 `A\r\nB\r\n` 到 `Ax\r\nB\r\n`，再逐字节还原 |
| 查找框切换标签，取消长文试排，退出沉浸后首次分栏 | 命中 3 → 0，两侧提示同步。16 → 17 后取消，字号、行宽和行距仍为 16、44、100。分栏从文首开始，原稿不变 |

## 第三阶段原生窗口

系统输入法为 macOS 简体拼音 `com.apple.inputmethod.SCIM.ITABC`，用 ABC 切入，按空格选词后切回 ABC。按键和指针由 Swift 通过 CGEvent 投递，AX 设置前台与窗口尺寸，检查前台进程并截取测试窗口。候选截图包含系统浮窗。输入法、应用、磁盘和重启均在真机运行，事件为脚本驱动。没有把 GPUI 模拟按键、OCR 结果或合成滚轮计作真人键入或触控板手势。

### 文件和标题

测试目录含 9,997 个 `note-00001.md` 至 `note-09997.md`、两份 `路径A/Spec中文.md` 与 `路径B/Spec中文.md`，另有 90 节的 `writing.md`，共 10,000 篇。长文为 UTF-8、11,052 字节、540 组 CRLF，每节依次包含标题、段落和相对链接。每组使用独立配置和 820 高窗口。

1. 用 ⌘+P 输入 `spec`，核对父目录。输入 `>pdf` 检查[命令和 ⌘⇧P](efficient-navigation-phase3/command.png)，Esc 取消。导出专项留到第四阶段。
2. 输入 `note-`，用 ↑ 从第一项回绕到[第 9,997 项](efficient-navigation-phase3/last.png)，回车打开。再定位 `writing` 和 [`#chapter42`](efficient-navigation-phase3/heading.png)，进入第 42 节。通过 ⌘+Q 正常退出，使用相同配置、不带文件参数启动，再退出。核对[恢复后的窗口](efficient-navigation-phase3/restart.png)、会话和磁盘。
3. 另启独立配置，输入 `spec` 后切入系统拼音。`zhongwen` 的[候选窗](efficient-navigation-phase3/ime.png)出现后按 Esc，保留 `spec`。再次组字、空格确认，↓ 选择[路径 B](efficient-navigation-phase3/mixed.png)，回车打开。以退出后会话中实际激活的路径和原稿字节为准。

| 窗口宽 | 缩放 | 主题 | 键盘末项 | 无参数重启 | 拼音确认后打开 | 原稿 |
| --- | --- | --- | --- | --- | --- | --- |
| 800 | 125% | Paper | 09997 | 第 42 节，偏移 5025 | 路径 B | 一致 |
| 800 | 125% | Ink | 09997 | 第 42 节，偏移 5025 | 路径 B | 一致 |
| 800 | 150% | Paper | 09997 | 第 42 节，偏移 5025 | 路径 B | 一致 |
| 800 | 150% | Ink | 09997 | 第 42 节，偏移 5025 | 路径 B | 一致 |
| 1280 | 125% | Paper | 09997 | 第 42 节，偏移 5025 | 路径 B | 一致 |
| 1280 | 125% | Ink | 09997 | 第 42 节，偏移 5025 | 路径 B | 一致 |
| 1280 | 150% | Paper | 09997 | 第 42 节，偏移 5025 | 路径 B | 一致 |
| 1280 | 150% | Ink | 09997 | 第 42 节，偏移 5025 | 路径 B | 一致 |

### 阅读和工作区

- 第一轮重启曾从第 42 节回到第 1 节。macOS 路径 `/tmp` 与 `/private/tmp` 分别生成了记录。改用标签与启动会话共用的路径身份，增加路径别名回归并重新跑完矩阵。
- 英文界面通过 `>Pin current workspace` 收藏目录，`>SetReadMode` 进入阅读模式，`#chapter42` 定位。点击该节的相对链接打开 `note-00001.md`，再选择 [`>Go back`](efficient-navigation-phase3/back.png) [回到第 42 节](efficient-navigation-phase3/return.png)。关闭后从外部在文首插入 54 字节，[重启仍找到第 42 节](efficient-navigation-phase3/shift.png)，记录从 5025 变为 5079。外部移走目录后用 [`>Unpin workspace`](efficient-navigation-phase3/unpin.png) 移除失效收藏，再关闭和清除阅读记忆。打开移动后的文件，跳转并退出，记录仍为空，失效收藏没有重新出现，文件与外部插入后的副本一致。
- 测试期间发现备份与同步面板可以被快速打开盖住，已为该面板及内层菜单补齐拦截，增加 GPUI 断言。全量测试首次发现快捷键数量断言漏掉按旧配置有条件安装的快速打开，补齐两条路径的计数并验证实际键表。

### 构建与字节证据

| 对象 | SHA-256 |
| --- | --- |
| 基线应用 | `4a911824c92ba93909a8827085bf9a2746e9cd39b49d5bd0e795608287f5ba71` |
| 导航与拼音矩阵应用 | `006a872e44f80cfd8e9ede7aa831139dd039246f1572928c806d0a60ed1db74f` |
| 补充测试断言后重新构建的应用 | `4ba24c31d5fa0b08e2157cff8a2d40cc886d11c3fcbcc770caca79098fc228cb` |
| 原始长文 | `7b6e61e8f3bcda1b0b38ff8e9d5d219ed4a67d38c702847b4e1acf878afe90ba` |
| 外部插入后 | `e9c436bd0eea46e01604a7cc4d8ead43b5d5af2346a9c941cc5d9af3f585645d` |

## 自动化与检查

| 层级 | 结果 |
| --- | --- |
| 单元和 GPUI 回归 | 检查实际绑定及冲突、拼音标记与选区、目录投影复用、版本过期、10,000 条同名结果的末项、相对链接返回、重复段落与标题退回、UTF-8 边界、路径别名、移动、草稿保护、旧会话、空目录和失效收藏。GPUI 构造 10,000 个索引项并只创建实际打开的末项，与上方真机目录分开 |
| `cargo test --workspace --locked --no-fail-fast` | 54 组结果共 2,617 通过，0 失败，5 忽略。与交接记录相比新增 11 个通过项 |
| 另行执行默认忽略项 | GitHub 最新版查询及仓库公开 SVG 的外部图片请求 2 项通过，不重复计入上述总数。3 项 DOCX/PDF 集成用例依赖 Pandoc，本机缺少该工具 |
| `cargo fmt --all --check`、`cargo build --locked --bin markion`、`git diff --check` | 通过。macOS 测试编译保留原有 Linux 包管理器两个未用方法警告 |
| `openspec validate enable-efficient-navigation --strict --no-interactive` 与 `openspec validate --all --strict --no-interactive` | 变更通过。归档前全量 131 项通过，归档后 130 项通过，均为 0 失败。10 项任务全部勾选，归档同步 3 份规范、5 项新增要求 |

## 边界和后续工作

- 文件切换只查询已加载路径，未增加跨文档正文索引。中文使用系统输入法确认后的文本匹配，未实现拼音首字母检索。八语沿用翻译表，原生窗口抽测简中和英文。矩阵覆盖可视编辑与重新启动，阅读模式另测链接返回。没有声称四种视图与八种语言全排列均已手测。
- 阅读记录在离开已保存文档或正常退出时更新，最多 128 项。按所在行、标题指纹和邻近偏移找回，遇到大幅改写或重复段落有歧义时只能近似定位。应用内移动跟随路径，外部移动不自动猜测。返回栈在内存中保留最多 32 个位置，原标签关闭后跳过。
- 当前没有 Retina、物理触控板、Windows 或 Linux 原生验证环境。候选窗和像素滚动结果不推及高分屏、真实惯性或其他系统。[UOS X11 搜狗拼音 LNX-076-07](release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md) 仍为独立的 P0 风险。万篇定位是功能验证，未测量端到端延迟分位数、耗电或发布包性能。交付和性能专项见第四阶段。
