# 表格光标定位复测 · V090-R01-01

2026-12-31，Windows 11 Pro 10.0.26300 x64。**原定位问题在修复后的两次独立便携版实测中均通过。** 仅为本地验证，发布仍暂停。[首轮失败记录](../release-v0.9.0-preflight.md)与[首轮结果表](windows.csv)保持独立。

## 原因与修复

GPUI 绘制居中和右对齐文字时会按每个折行的实际宽度平移。原先的点击和光标查询仍以文本框左边为原点。普通命中还会取字形左边界，右侧内边距点击可能被外层单元格改写到开头。

[修复](../../../src/app/preview.rs)复用已排版的文字和折行边界，在鼠标命中、光标、选区、输入法标记范围与[键盘导航](../../../src/app/state.rs)之间共用同一套坐标。普通点击和拖选使用较近的插入边界，双击选词仍按目标字形处理。没有改 Markdown 存储、撤销、解析缓存或 GPUI 依赖。

## 两轮 Windows 桌面验证

基于 `335002a982e2ca9910f323368319ad6067351b7b` 及本地 0.9.0 版本变更。两个包均由 `cargo build --locked --release --bin markion` 和 `scripts/build-windows-portable.ps1` 生成，分别经过 ZIP 资源校验和 100、300、600、1024 KiB 的原生回调回放。每轮都用单独解包的程序、全新样本及隔离的 APPDATA 和 LOCALAPPDATA。回放结果不计入系统输入测试。

| 本机目录 | 变体 | 便携 ZIP 的 SHA-256 |
| --- | --- | --- |
| local | 对齐与边缘点击修复 | `8e6aff9d2188d1d8d82f7e87853c37371f000cf83d885f674d062b2201a74eaf` |
| final | 另含折行首字右半边命中修正 | `a61c3cd2b4f701c9843211551a7042f98f6e4c6138bc24ace91b48aac990cc23` |

原始目录为 `target/tmp/release-qa/v090/table-fix/`。两轮分别从 local、final 的 run-001/workspace 打开同一合成文稿 03-tables.md，英文界面、紧凑布局、Paper、Visual 模式，窗口截图约 1182 × 791。按 [R01](../../testing/cases/rendering.md) 用 Windows 鼠标和键盘实测，坐标仅用于本机复现。

| 操作 | 两轮保存的目标文字 | 复测 |
| --- | --- | --- |
| 右对齐，点 (946,420)，输入 8 | 最后8一格 | [光标截图](fixed-middle-caret.jpg) |
| 右侧边缘，点 (975,421)，输入 7 | 最后一格7 | 通过 |
| 从末尾向左移两次，输入 8 | 最后8一格 | [光标截图](fixed-keyboard-caret.jpg) |
| 左对齐，点 (219,420)，输入 8 | 最后8一行 | 通过 |
| 居中，点 (675,420)，输入 8 | Tab 8加行 | [光标截图](fixed-center-caret.jpg) |

每个变体均预先独立生成预期文件，输入后 Ctrl+S，与预期 614 字节全文相同。按一次 Ctrl+Z 再保存，均恢复到 SHA-256 为 `9093c9ae772b228546d880de37fef1ed9353ba01f03665b9fa9a4458f4c3ad2a` 的 613 字节基线。两轮共 20 次全文比对。退出后两份工作副本通过 `prepare.py verify --working`。最终包还验证了从“后”与“一”之间按 Shift+Left 时[高亮“后”字](fixed-selected-hou.jpg)。最终包 Alt+F4 关闭后退出码为 0，标准错误为空。

[逐项记录](table-retest.csv) · [两轮包、程序及完整文件摘要](table-retest.json) · [跨主机复测方法](handoff.md)

## 自动化与边界

- [回归测试](../../../src/app/tests.rs)使用独立的字形宽度推导目标坐标。修复前右对齐点击预期源码字节 76，实际 82。新增跨行用例最初遗漏移入表格的事件，拖动后选区仍为空。补齐移入、按下、拖动和释放顺序后，验证了折行首字、短行末端、跨 `<br>` 选择和原文不变。保留 red.log、green.log、green2.log、diagnose*.log 和首次 quality.log。
- 最终 `cargo test --locked --bin markion table` 筛选 100 项均通过。该筛选与工作区测试有重叠，不相加。工作区检查、格式、Clippy、MarkNice 和示例检查通过，保留非阻断警告。quality-final.log 共 57 组测试结果，2,755 通过、0 失败、7 默认忽略。严格 OpenSpec 校验 142 项通过。
- 默认忽略项中，另测 Windows 桌面截图、远程公开图标和 GitHub 版本查询通过。未安装 Pandoc、XeLaTeX，未运行 3 个外部导出测试。
- **后续已修复，见[透明度测试复测记录](windows-alpha-retest.md)**。通过 Cargo 单独运行 `windows_compact_backdrop_native_alpha` 三次，在取得预期像素样本之后，均在退出时发生线程局部存储访问异常。调用栈包含 `accesskit_windows::util::StringBuffer::acquire` 和 GPUI 窗口焦点处理。直接以隐藏窗口方式启动同一测试程序、重定向输出时通过。见 final/windows_compact_backdrop_native_alpha 下的 retest*.log 和 direct.log。当时启动方式不同，单凭这些结果无法判定成因。
- 本次系统输入使用半角数字。真实输入法、macOS、Linux、安装与升级仍待实测。旧分支制品不含本次修复。
