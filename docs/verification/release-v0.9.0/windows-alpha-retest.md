# Windows 原生透明度测试退出复测

2026-12-31，Windows 11 Pro 10.0.26300 x64。修复范围为 [Windows 测试](../../../src/app/compact_chrome_tests.rs)。应用运行时代码、图形参数、GPUI 依赖和用户配置均未修改。版本发布仍暂停。

## 复现与定位

[前次记录](table-retest.md)的三次失败均出现在采样完成后。两个带栈的日志显示，COM 清理期间还有窗口焦点变化，GPUI 的 `handle_activate_msg` 调用 AccessKit，后者在 `StringBuffer::acquire` 访问已销毁的线程局部存储。这次用旧代码重跑 3 次都通过，因此只看退出码难以稳定复现。

在旧测试中额外记录 HWND，等 GPUI 的 `run` 返回再检查。两次都触发了 `alpha test HWND still live after GPUI stopped`。这证实了窗口生命周期问题。该断言引发的失败与前次退出崩溃分开记录。

Windows 端的 [GPUI 窗口析构](../../../vendor/gpui/crates/gpui_platform_windows/src/window.rs)把 `DestroyWindow` 排入前台执行器。此前测试直接调用 `cx.quit()`，消息循环可能先停止。现改为显式退出，测试在采样完成或返回错误后先通过 GPUI 移除自己的窗口，异步等待 `IsWindow` 确认句柄失效，再退出事件循环。等待期间允许前台继续处理消息，5 秒超时会报错。桌面截图库复用同一逻辑。

## 验证结果

所有测试均用 Cargo 启动真实窗口，每次独立设置 APPDATA 和 LOCALAPPDATA。保留原像素断言。采样顺序为工具栏、侧栏、状态栏、文档。启用透明时应为 [209, 209, 209, 255]，关闭透明、标准布局或使用回退时均为 [255, 255, 255, 255]。

| 验证阶段 | 正常透明模式 | 关闭 DirectComposition | 结果 |
| --- | --- | --- | --- |
| 窗口清理修复后 | 18 次 | 10 次 | 均通过。其中 8 次尝试从外部观察，不能仅凭观察认定已激活辅助功能 |
| 最终代码，常规运行 | 6 次 | 6 次 | 均通过 |
| 最终代码，强制验证 AccessKit 已激活 | 2 次 | 2 次 | 4 份日志均确认采样前已激活，均通过 |

透明度测试修复后累计 44 次通过，其中最终代码 16 次。每次都核对完整采样矩阵、测试结论和进程退出码。另测 `windows_desktop_review_gallery` 3 次通过，包含最终代码 1 次。最终工作区质量检查通过，2,755 项通过、0 失败、7 项默认忽略，严格 OpenSpec 校验 143 项通过。单独运行的原生测试不计入默认通过数。

## 复测方法

在独立 Windows 桌面测试环境设置临时 APPDATA 与 LOCALAPPDATA，逐次执行以下命令。将 `GPUI_DISABLE_DIRECT_COMPOSITION` 分别设置为 `0` 和 `1`。常规运行时不设置 `MARKION_TEST_REQUIRE_A11Y`。验证辅助功能路径时将它设为 `1` 并让 UI Automation 客户端读取测试窗口。此模式最多等待 10 秒，GPUI 未确认激活会报错。确认日志包含 `AccessKit active before alpha sampling`。

```powershell
cargo test --locked --bin markion windows_compact_backdrop_native_alpha -- --ignored --nocapture
cargo test --locked --bin markion windows_desktop_review_gallery -- --ignored --nocapture
pwsh.exe -NoProfile -File scripts/check-quality.ps1
```

[运行状态与日志摘要](windows-alpha-checks.json)使用本地目录 `target/tmp/release-qa/v090/windows-alpha/` 下的相对路径。每次运行的日志和退出码分别为 test.log、status.txt。旧路径的临时检测补丁在 lifetime-before/instrument.patch。完整质量日志为 quality-final.log。原始失败回溯保留在相邻的 table-fix/final/windows_compact_backdrop_native_alpha 目录。此次验证仅覆盖上述测试进程。
