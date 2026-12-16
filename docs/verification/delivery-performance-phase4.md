# Markion 第四阶段验收 · 交付与性能

本轮在 macOS Apple Silicon 进行。附[性能对照表和复测步骤](delivery-performance-phase4/performance.md)、[生成夹具的脚本](../../scripts/phase4/fixtures.py)、[输入 SHA-256](delivery-performance-phase4/fixtures.json)、[输出 SHA-256 与结构检查](delivery-performance-phase4/document-check.json)及[下一阶段交接](../lightweight-workspace-phase5-handoff.md)。

## 接续与环境

- 在 `willmove/markion` 核查远程、分支、PR、归档与历史内容。第三阶段 `429470472dee81198fd247fb11e26d36f24cb1ef` 含第二阶段 `acac88b2d79d1885c4d29817675a5d7941948c39`。启动时未找到已合入或等效压缩提交，也没有在途的第三、四阶段 PR。主干和第三阶段各有 5 和 26 个独有提交。
- 独立 worktree 从第三阶段远端建立 `feat/delivery-performance-phase4`，在该分支向内合并 `origin/main` 的 `ac27f07920f09821d30c12eb72ed310844753d44`。保留主干 AppKit 选择器和输入处理及第三阶段导航。合并时合并了两边已归档的规范内容。基线 [77f951a](https://github.com/willmove/markion/commit/77f951ac54d4a4eb1ed32d0c5f47e3f6f0bd28a5) 工作区 2,622 项通过，0 失败，5 默认忽略，严格验证 130 项。未向主干写入、打标签或发布。
- 推前再次获取到主干新增的 `8abecced29c227724e57f23ec820c6383324bbcd`，只包含既有 v0.7.6 的发布核验文档。已在本开发分支的 `9fc2cd6` 向内集成。`src`、`crates`、`assets`、Cargo 清单和锁文件与测量提交无差异。
- 本机 Apple M4 Mac mini、24 GiB、macOS 27.2.1 (26B131)、1920 × 1080、1×。Rust 和 Cargo 1.100.1，`aarch64-apple-darwin`，OpenSpec 1.13.0 与质量流水线一致。工作区从源码本地构建。原生指实际 AppKit/GPUI 窗口、系统输入源及 CoreGraphics 事件。脚本未使用个人笔记、应用配置或个人浏览器会话。

## 早期阶段复核

| 范围 | 实际观察 |
| --- | --- |
| 原生保存与组字 | 外部改写后保存出现冲突，磁盘侧未被覆盖。简体拼音候选停顿 1.85 秒超过 1 秒自动保存阈值，落盘仍为 0 字节。确认“采用”、撤销恢复空稿。首次 CRLF 试跑仍在拼音组字，改用 ABC 重跑，可视、源码、分栏三种视图写入 `Ax` 再撤销，逐字节保留 CRLF |
| 原生写作 | 查找切换文档归零，退出沉浸后可切分栏，取消排版试读后保留原宽度、字号、行距与原稿 |
| 原生导航 | 800 宽、150%、Ink，万篇目录中 9,997 个编号文件、两份同名中文路径及长稿，过滤后打开末项 `note-09997.md`。拼音取消与确认后选择路径 B。标题 42 重启后恢复，文首插入 54 字节使位置从 5,025 移至 5,079，复核相对链接返回、固定及移除失效收藏、关闭阅读记录。最终构建另在 1280 宽、100%、Paper 重跑万篇目录、位置恢复与拼音选择路径 B，原稿一致 |
| 代码与模拟 | `c6d2fbb` 的 `openspec/` 中有 635 个 `spec.md`，末项为 `specs/workspace/spec.md`。GPUI 用例验证第 635 项可达、100 次编辑复用同一目录投影、同大小变更失效，以及自定义按键优先和热改键。该组计入 Cargo 测试 |

主干新增的 [UOS 实机对照记录](release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md) 在 GTK、Qt 和 xterm 比较后将 LNX-076-07 归为 Fcitx5 与搜狗的系统行为，解除该项发布阻断。XIM 生命周期修复单独跟踪。本轮没有 UOS、Linux 或 Windows 原生机器，未用 macOS 结果改变该归类。

## 同一篇稿件的三个出口

`article.md` 是 2,663 字节 UTF-8 CRLF。含中英文、相对 PNG、一处缺图、跨级标题、行内公式、重复引用脚注、60 行 6 列表格及 Mermaid。文首输入 `xyz` 保持未保存，首行由标题变为普通段落，检查正确报告剩余一个 H3。保存到不同文件，退出前撤销。输入文件与生成器的原件相同。

| 步骤 | 实测证据 |
| --- | --- |
| [Word 检查](delivery-performance-phase4/review-word.png) | 从快速命令执行 DOCX，识别未保存修改、A4、目录关闭、图片、脚注、公式与图表。问题按行排列，包含缺图、跳级和宽长表。截图取自首次实测，之后精简了图片策略旁的勾号和 Pandoc 回退措辞 |
| [Word 成品](delivery-performance-phase4/word-done.png) | 内置 DOCX 包 CRC 正常，`xyz`、缺图替代、1 个 OMML、脚注部分、61 个表行、2 个内嵌媒体文件。打开展示与定位操作可见。未使用 Microsoft Word GUI 重新排版或编辑 |
| [德语检查](delivery-performance-phase4/de-word.png) | 最终构建 1280 宽、100%，未修改的原稿显示两个标题。Cmd+Shift+D 后取消，没有成品，源文件一致。重开后确认并[显示成品](delivery-performance-phase4/de-success.png)，通过 Finder 辅助功能树核实目录包含 `article.docx` 与 `article.assets`。系统默认查看器为 WPS，本次未打开 WPS |
| [PDF 检查](delivery-performance-phase4/review-pdf.png) | Cmd+Shift+P，A4、25 mm、页码开启、目录关闭、系统字体。选择已有 0444 文件，确认覆盖后出现[权限错误和重试](delivery-performance-phase4/pdf-readonly.png)，原 `locked` 哨兵保留。移开哨兵后点重试、确认检查、选新路径成功 |
| [PDF 栅格检查](delivery-performance-phase4/pdf-page-1.png) | 内置输出共 3 页。页码和表头跨页，60 行顺序完整，中文和脚注可提取，字体子集嵌入。公式以固定版面呈现，可见但不能按可编辑数学文本提取。Mermaid 在此路径显示为源码。核查目录开关与 Word 目录的自动化断言，未手工逐页检查所有目录模板 |
| [MarkNice 原生](delivery-performance-phase4/review-mn.png) | 通过导出菜单打开检查，显示 UTC、未保存修改和浏览器边界，列出第 5、7 行两处资源。下一处再定位，[原稿滚到缺图位置](delivery-performance-phase4/mn-locate.png)。本次原生路径停在定位，未自动操作用户的默认浏览器 |
| [MarkNice 浏览器](delivery-performance-phase4/mn-browser.png) | 独立 Chromium 160.0.8195.19 与真实本地服务通过同一快照构造函数交接。时间转换为浏览器本地时区，保留 UTC。最初 2 张图片无法随富文本带走，取消时剪贴板仍为哨兵。修改浏览器稿后马上复制，确认数量变为 1，剪贴板 HTML 无本地标记。删图后提示消失，刷新回到 `xyz` 快照，原稿字节不变 |
| 本地资源边界 | 本稿浏览器测试没有外部请求。自测页验证 15 个主题、格式、导出、外观、Word 和 PDF，拦截 6 个非本服务请求，页面脚本错误 0。固定的 29 文件资源包校验通过。未向公众号实际发布、上传或粘贴。真实稿件引用的远程图片仍可能联系原站 |

### 复测交付

```sh
T=$(mktemp -d)
python3 scripts/phase4/fixtures.py "$T/source"
mkdir "$T/output"
cp -R "$T"/source/article* "$T/output/"
cargo build --locked --bin markion --example preview_delivery
# 在隔离的应用配置下打开 output/article.md，按上表生成 article.docx 与 article.pdf。
python3 scripts/phase4/check_output.py "$T/source/article.md" "$T/output"
cargo run --locked -p wechat-workspace --bin verify-bundle -- assets/marknice-workspace
npm install --prefix "$T/web" playwright@1.66.0
export PLAYWRIGHT_BROWSERS_PATH="$T/web/browsers"
"$T/web/node_modules/.bin/playwright" install chromium
NODE_PATH="$T/web/node_modules" node scripts/phase4/browser.cjs "$PWD/target/debug/examples/preview_delivery" "$T/source/article.md" "$T/browser.png"
```

输出脚本使用 Poppler 与 Python 标准库。系统字体、子集名称、生成时间或后端变化时以内容检查为准。浏览器脚本仅向启动的回环地址放行网络访问，未记录一次性链接。

## 质量记录

应用代码核对点为 [952372f](https://github.com/willmove/markion/commit/952372fc7d7269624d276153bc19482a1dcbb717)。验证脚本及文档随后提交。临时解开的 Homebrew Pandoc 在含 YAML 输入上退出 139，切换到经发布摘要核对的官方 ARM64 zip 后成功。隔离使用 Pandoc 3.14、TinyTeX Darwin 2026.12.04 和 XeTeX 0.999998。未替换系统工具。详见[二进制和工具 SHA-256](delivery-performance-phase4/tools.sha256)。

| 核查 | 结果 |
| --- | --- |
| `cargo test --workspace --locked --no-fail-fast` | 2,627 通过、0 失败、5 默认忽略。新增结构与定位、只读和原稿保护、检查取消和过期、快照来源、行列缓存一致性测试 |
| `cargo test --workspace --locked --no-fail-fast -- --ignored` | 5 通过，另计。两项 DOCX、一项 Pandoc PDF、GitHub 最新发布查询、公开仓库图标请求。图标使用 `MARKION_TEST_REMOTE_IMAGE_URL=https://raw.githubusercontent.com/willmove/markion/ac27f07920f09821d30c12eb72ed310844753d44/assets/markion-logo.svg`。该环境变量缺失的首次全组补测不能用作通过证据 |
| `cargo clippy --workspace --locked` | 退出 0。仓库仍有既有警告，包括 macOS 上未调用的 Linux 更新辅助函数及清单依赖警告 |
| `cargo build --locked --bin markion` | 开发构建完成。性能另用同机 release 构建 |
| OpenSpec | 先读现行规范并分别建立提案，再实现与测试。归档前 `openspec validate --all --strict --no-interactive` 为 133/133。三个变更的 11 个任务全部勾选，CLI 归档后复验 130/130，0 失败 |
| 归档后质量门 | `cargo fmt --all --check`、锁定测试、构建、Clippy、资源清单、`git diff --check` 及相对主干的提交差异检查通过。复测确认 2,627 + 5 项通过。上述数字取自归档提交 `295634a`，之后只补充本文与交接记录 |

## 限制

- 预检的表格阈值为至少 6 列或 25 行。提示是启发式检查，版面随字体、模板与查看器变化。图片检查按引用在后台进行，资源在检查与生成之间仍可能被移动。远程 URL 在预检中只提示，随后沿用现有的资源策略。
- 未模拟真实作者判断，也未启动受众侧发布。浏览器复制测试不能证明公众号平台最终保留所有样式。用户导航使用系统事件和截图，未覆盖真实读屏发音、实体触控板、高密度屏或所有系统语言组合。
- 第四阶段的三项变更为 [文档交付](../../openspec/changes/archive/2026-12-16-review-document-delivery/tasks.md)、[MarkNice](../../openspec/changes/archive/2026-12-16-explain-marknice-handoff/tasks.md) 和 [性能证据](../../openspec/changes/archive/2026-12-16-measure-native-writing-costs/tasks.md)。
