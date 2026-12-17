# Markion 轻量工作区第一阶段验证记录

**日期**　2026 年 12 月 16 日　　**基线**　[c6d2fbb](https://github.com/willmove/markion/commit/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8)　　**路线**　[轻量化与写作体验改进建议第 6 节](../lightweight-workspace-roadmap.md#6-实施路线)

本次检查聚焦日常写作。原生窗口、GPUI 模拟交互、独立 Rust 用例和静态检查分别记录。原生窗口测试只写入临时配置与样例文件。未合并到主干，未创建发行版本。

## 1. 改动与验收口径

| 场景 | 改动 | 如何复核 |
| --- | --- | --- |
| 新建、修改、保存、恢复 | 未命名文档保留草稿含义。已保存到本地与备份同步独立显示。源文件缺失或被改写时优先显示磁盘状态 | 切换 8 种界面语言，检查未命名、带路径、脏状态与冲突的组合。撤销回已保存文本后仍保留冲突。迟到的结果不能清除新冲突 |
| 写作栏 | 简洁界面和宽度小于 1100 逻辑像素的标准窗口用字符数按钮展开详情。标准宽窗直接显示。未配置的常规同步入口和空闲禁用的 AI 不占用写作栏 | 800 像素下点击字符数两次，检查详情出现和消失、文档不变。1280 像素标准界面核对行列、分支和词数。只读模式省略行列 |
| 大目录导航 | 按搜索词和当前目录状态缓存文件索引、计数和宽度，宽度只计算一次。GPUI 固定行高列表按需测量和绘制。新建和重命名可定位到视口外的目标 | 用 635 项目录查看末项、点击打开、定位重命名。用新增、删除、移动、折叠、扫描替换验证失效。输入 100 个字符，比较前后索引对象是否保持相同 |
| 空闲刷新 | 目录监视改用事件唤醒及 400 毫秒合并。文件前台 2 秒、后台 15 秒检查，恢复前台立即请求复查。Git 分支优先响应仓库事件和窗口激活，前台另有 30 秒兜底 | 重复无变化或相同冲突时不调用界面通知。切换回前台后重新检查，保存前原有磁盘校验保持启用。监视器注册失败时保留原有定时扫描 |

## 2. 验证结果

[最终应用提交 4b5b333](https://github.com/willmove/markion/commit/4b5b333b047e5f511ece02a4157516b0efaafc4e)的[整轮验证](https://github.com/willmove/markion/actions/runs/49720293116)通过。[Linux 作业日志](https://github.com/willmove/markion/actions/runs/49720293116/job/153161968303)包含每项测试、重复运行和原生窗口脚本的输出。环境为 Ubuntu 24.04、项目指定的 Rust 1.100.1、带优化的 dev 构建、Openbox 与 Xvfb。分支验收专用工作流在记录结果后移除，仓库保留回归用例和原生脚本。

| 检查项 | 结果 |
| --- | --- |
| 格式、锁定依赖、原生二进制、MarkNice 工作区资源 | 通过。MarkNice 校验 29 个文件，共 6,796,656 字节 |
| Cargo 工作区套件 | **2,588 项通过，0 项失败，5 项忽略**。与基线相比新增 9 个通过项。忽略项与基线一致，涉及外部导出工具、远程图片和 GitHub 联网。原有的 markdown 依赖声明警告仍可见 |
| 重点回归 | 11 项连续 3 轮全部通过，包含启动时切换标签和 Issue 91 计数。重复执行的数量不计入上面的总数 |
| 原生窗口保存 | 键入后标题出现修改标记，Ctrl+S 后标记消失，磁盘文件与输入逐字节一致 |
| 原生窗口重载 | 外部写入已保存的文档，在编辑器全选并复制，通过 X11 剪贴板读到外部新内容 |
| 原生窗口文件树 | 启动后从外部创建第 635 个文件，筛选、滚轮滚动、点击末项，核对原生窗口标题包含 `note-0635.md` |

- [基线工作区测试](https://github.com/willmove/markion/actions/runs/49715071183)在原应用代码上通过 2,579 项、失败 0 项、忽略 5 项。基线没有执行本阶段的原生脚本。
- 本机 Ubuntu 24.04 使用 Rust 1.100.1 单独编译了当前源文件中的扫描、投影、行号映射、保存状态和翻译函数。4 个独立用例均通过。以基线的 `openspec/` 为根，扫描到 3,189 个文件及目录条目，筛选 `spec.md` 得到 635 个不重复且真实存在的路径，最后一项为 `specs/workspace/spec.md`。另测 15,000 项模拟目录的全部匹配、末项单独匹配和空结果。这 4 项独立检查不计入 Cargo 的测试数。

### 首轮失败与修复

[首个候选](https://github.com/willmove/markion/actions/runs/49716462945/job/153149273279)和[补充交互测试后的候选](https://github.com/willmove/markion/actions/runs/49717813585/job/153153746306)均通过原生键入、保存、外部重载和打开第 635 项。两次工作区测试都出现了文件监听线程唤醒 GPUI 单线程测试调度器的错误，测试进程中止。未将这些运行记为通过。

[修复提交](https://github.com/willmove/markion/commit/4aa05a207b41dc881a9761462012ff52042608ce)保留真实文件监听。只在 GPUI 的确定性测试调度器下，用虚拟时钟取走合并的事件，系统回调不再持有模拟调度器的唤醒句柄。实际应用仍由事件唤醒。原生脚本也加强为先创建 634 个文件，程序启动后再从外部创建末项，必须在界面里滚动并打开新增文件。

[第三次验证](https://github.com/willmove/markion/actions/runs/49719041387/job/153157826534)不再发生跨线程中止，原生窗口通过了启动后新增文件的检查。工作区测试有 2,587 项通过，1 项失败，5 项忽略。既有 Issue 91 用例在清空折叠集合时仍读到旧的可见文件数。原测试保留不变。[后续修正](https://github.com/willmove/markion/commit/4b5b333b047e5f511ece02a4157516b0efaafc4e)把折叠目录数量加入缓存有效性检查，保留了同数量替换、重命名、移动和重新扫描时的主动失效逻辑。

### 文件树单次计算成本

下表记录基线和 `4b5b333` 在同一台机器上单次重新计算的耗时，单位为毫秒。每格依次为 P50 和 P95。机器为 Ubuntu 24.04 x86_64、Intel Xeon Platinum。使用 Rust 1.100.1 和 `rustc -O --test`，先加载目录，再交替调用两个版本的过滤与宽度计算函数，预热 20 轮后采集 301 轮。使用 `std::hint::black_box` 保留结果，每轮核对两版匹配总数一致。没有计入文件系统扫描、窗口绘制、按键派发和布局。

| 目录与筛选条件 | 基线，保留前 300 条 | 第一阶段，重建全部匹配项的索引 |
| --- | ---: | ---: |
| 基线规范目录 3,189 条，查找 `spec.md` | 0.808 / 0.867 | 0.735 / 0.773 |
| 模拟目录 15,000 条，未输入查询词 | 0.086 / 0.117 | 0.339 / 0.410 |
| 同一模拟目录，查询 `文字-`，全部匹配 | 0.743 / 0.790 | 1.020 / 1.111 |
| 同一模拟目录，查询 `14999`，仅一项匹配 | 3.065 / 3.319 | 2.965 / 3.366 |

基线使用 `filtered_visible_file_tree_entries(..., 300)` 和 `file_tree_content_width`。新版本使用 `TreeProjection::build`，只保留索引。模拟目录为同级的 `项目文字-0.md` 至 `项目文字-14999.md`。全部匹配时，新版本计算所有文件名的宽度，单次成本较高。连续正文输入时，只有目录内容、展开状态或查询变化才需重新筛选。缓存复用由独立的 100 次编辑断言验证，表中没有把命中时间写成零。若真实大目录输入查询时仍有停顿，可以进一步测量每次查询重复计算文件名宽度的占比。

### 规范工具版本

[本阶段 11 项任务](../../openspec/changes/archive/2026-12-16-streamline-workspace-phase-one/tasks.md)已完成，使用 OpenSpec 归档后同步 3 条需求，覆盖 [chrome-platform](../../openspec/specs/chrome-platform/spec.md) 和 [workspace](../../openspec/specs/workspace/spec.md)。归档后再次严格校验 36 份稳定规范，全部通过。

[仓库锁定的 OpenSpec 1.13.0 任务](https://github.com/willmove/markion/actions/runs/49720293116/job/153161968011)在归档前对 `4b5b333` 全量严格校验，131 项通过，0 项失败。本机 1.13.1 校验本阶段变更和 36 份稳定规范均通过，全量检查时有一项既有问题。原主干和本分支的旧提案 `rich-image-snapshot-export` 都使用了未识别的 `CHANGED Requirements` 标题，且与现有默认导出后端和快照场景有差异。升级工具前宜单独对齐该提案。本阶段没有更改它或导出逻辑。

## 3. 复现方式

在仓库根目录使用项目锁定的工具链及完整依赖。全量校验使用与质量工作流相同的 OpenSpec 1.13.0。原生脚本需要 Linux、Xvfb、xauth、Openbox、xdotool、xclip、可用的图形驱动和字体。脚本仅允许在 xvfb-run 的隔离会话里执行，使用临时 HOME、XDG 配置和 635 个样例文件。它通过系统键鼠事件操作当前构建，核对窗口标题、落盘字节、外部修改后的剪贴板内容和最后打开的文件名。

```bash
cargo fmt --all --check
cargo test --workspace --locked --no-fail-fast
cargo build --locked --bin markion
cargo run --locked -p wechat-workspace --bin verify-bundle -- assets/marknice-workspace
xvfb-run -a -s '-screen 0 1440x900x24' bash scripts/smoke-lightweight-workspace.sh
openspec validate --all --strict --no-interactive
```

复核原始 635 个同名文件时，请使用基线提交的 `openspec/` 目录。后续新增或归档的规范会改变数字。独立于真实仓库的 635 条夹具由[原生窗口脚本](../../scripts/smoke-lightweight-workspace.sh)和[文件树测试](../../src/app/tree_projection.rs)生成。

对启动时的文件变更与交互行为，可在工作区测试完成后再运行下面的定向回归。

```bash
cargo test --locked --bin markion -- \
  app::mutation_tests::startup_open_binds_to_the_occupied_slot_generation \
  app::tests::issue_91_file_tree_summary_counts_only_visible_files \
  app::application::refresh_tests app::tree_projection::tests app::status_bar::tests
```

## 4. 验证边界

本地工作环境没有锁定的 `gpui_platform` 包，无法从 crates.io 补齐，也无法连接宿主 X11。既有的旧桌面程序不作为本次交付的验收依据。Linux 虚拟显示上的原生程序可以覆盖系统事件和读写链路，尚需在物理桌面检查中文输入法候选窗、触控板、高分屏缩放、屏幕阅读器，以及 Windows、macOS 的原生行为。本次没有同机帧耗时、功耗、内存或安装包体积的前后对照，不据此推断速度提升百分比。
