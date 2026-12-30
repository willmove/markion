# Markion 轻量化与写作体验改进建议

[第七阶段验收](verification/continuous-writing-phase7.md) · [实机界面对照](verification/continuous-writing-phase7/compare.html) · [持续写作与资源测量](verification/continuous-writing-phase7/performance.md) · [第八阶段交接](lightweight-workspace-phase8-handoff.md)

[第六阶段验收](verification/experience-phase6.md) · [原生输入与窗口实测](verification/experience-phase6/performance.md) · [下一阶段交接](lightweight-workspace-phase7-handoff.md)

**2026 年 12 月 16 日 · 产品与工程评估 · 基线 c6d2fbb**

**双击一篇 Markdown 就能安心写，打开一个文件夹就能快速找，交稿时原文、图片与格式都有交代。**

项目已经有能支撑这条路线的可视化编辑、标准 Markdown 源文件、分栏校对、图表、Word 和 MarkNice。近期最值得投入的是保存反馈、中文排版、大目录导航和输入响应。暂缓另做 Lite 发行版、引入第二套文档格式或开发通用插件市场。

本报告依据 [Markion 主干 c6d2fbb](https://github.com/willmove/markion/commit/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8)、OpenSpec、候选包清单、仓库验收记录及竞品公开资料。该主干对应 v0.7.6 候选阶段，应用代码与 030af93 相同。公开的 [v0.7.5 发行说明](https://github.com/willmove/markion/releases/tag/v0.7.5) 与候选验收分开看。初次调研环境无法连接原生显示服务，没有新截图、实际用户访谈或同机竞品跑分。下面的提案、成本和验收目标均为建议。

实施以第 6 节为准。前五节记录改造前的现状、备选方案和测量方法。各阶段实测见[第一阶段](verification/lightweight-workspace-phase1.md)和[第二阶段](verification/comfortable-writing-phase2.md)。

## 1. 产品决策与顺序

| 顺序 | 用户能感受到的变化 | 建议投入 | 依据 |
| --- | --- | --- | --- |
| 先守住保存安全 | 明确区分未命名、本地保存和备份。冲突时两份内容都能找回 | 中，涉及原生窗口回归 | 公开版本有风险提醒，候选包已有专项复验 |
| 第一批 · 写作 | 首屏少两组无关操作，选中文字就能看长度，当前模式随时可辨 | 小至中 | 直接复用现有顶栏、状态栏和统计缓存 |
| 第一批 · 文件 | 看到第 301 项之后的文件，搜索同名文件时能看懂路径 | 中 | 本仓库打开 `openspec/` 即有可复现的密集同名案例 |
| 第一批 · 性能 | 单篇写作不用等大目录，文末输入和静置时少做重复工作 | 中，先测再改 | 源码能定位遍历与周期性任务，实际占比待测 |
| 第二批 · 找回上下文 | 从其他文件、章节、参考链接一键回到写作位置 | 中 | 已有大纲、最近工作区和标签位置恢复 |
| 第二批 · 交稿 | 发布前看见缺图、输出范围和快照版本 | 中 | 可复用现有原生导出和 MarkNice |
| 按数据决定 | 是否更换文本缓冲结构、拆出可选资源、改变默认字体 | 可能较大 | 需要同机测量或真实用户对照 |

成本只表示相对工作量。小项主要改文案和布局，中项涉及状态机、缓存或跨平台交互，大项可能改动持久化、打包或编辑核心。

### 眼下优先处理的用户信任问题

[Windows v0.7.5 官方警告](https://github.com/willmove/markion/releases/tag/v0.7.5) 指出，原文件被外部改动时，冲突窗口的「另存副本」可能重载磁盘内容并丢掉本地未保存编辑。仍在用这个版本的用户遇到冲突，应先取消，把编辑内容单独复制保存后再处理。当前候选代码已经处理这个问题。[Windows 便携版 D04](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/docs/verification/release-v0.7.6/030af93/results.csv) 记录了取消后撤销、延迟重做、副本内容与原件保留四项通过。[覆盖表](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/docs/verification/release-v0.7.6/030af93/coverage.csv) 仍把 D04 标为部分覆盖。

下一步先补多次外部修改、删除、自动保存、切换标签后迟到的检查结果。弹窗要写清操作的对象，例如「另存我的版本」「重新载入磁盘版本」「用我的版本覆盖原文件」。选择另存后应能直接定位副本。失败或取消都保留原文、撤销和重做。不要把这个修复和大范围改版挤在同一次发布中。

## 2. 五款编辑器，各取一项

| 产品 | 可核查的具体做法 | 对 Markion 的取舍 |
| --- | --- | --- |
| [ArcMD](https://github.com/Ciao1019/ArcMD) | 本地文件夹对应空间。常用文档可固定，收起侧栏后可临时呼出。命令栏支持拼音，阅读书签单独保存 | 给最近工作区加固定文档、项目色点和临时导航。正文保持稳定，先不做渐变纸张、四分屏或复杂空间管理 |
| [Quiet.md](https://github.com/s1dashu/quiet-md/blob/main/README.zh-CN.md) | 同用 Rust 和 GPUI，支持原地编辑 Markdown，另有 XML 富文档。[0.2.12](https://github.com/s1dashu/quiet-md/releases/tag/v0.2.12) 收紧菜单层级，窄窗按钮收进更多，可标记和回到阅读位置 | 复用现有文件夹、悬浮侧栏和标签状态，增加返回路径。普通 Markdown 保持唯一写作源 |
| [Typora](https://typora.io/) | 主画面直接写，点击[字数](https://support.typora.io/Word-Count/)展开详情，选区有自己的统计，对中文有专门规则 | 保留四种视图，默认只突出当前任务。中文作者先看到正文长度，技术指标仍可查 |
| [Obsidian](https://obsidian.md/help/plugins/command-palette) | 命令支持模糊匹配、最近使用和固定。[快速切换](https://obsidian.md/help/plugins/quick-switcher)支持键盘查找文件 | 共用一套面板和已有动作注册表，明确区分命令、文件和章节，保留原有快捷键 |
| [iA Writer](https://ia.net/writer/support/basics/settings?platform=mac) | 对中日韩文字提供断行与间距设置，[专注模式](https://ia.net/writer/support/editor/focus-mode)支持句子或段落 | 优先改善中文行长、标点与字体回退。沿用现有段落聚焦和打字机滚动，另给隐藏界面一个明确入口 |

**最值得深入借鉴的是 Quiet 的工程方法。** 它公开了 15,000 篇笔记、174 个文件夹的测试。把每帧重新处理侧栏条目改为按条目版本复用后，在其中一轮「收件箱展开」采样中，侧栏渲染耗时从 0.67 降到 0.28 毫秒。这个数字只描述 Quiet 在该环境的一段工作。[测试方法与对照表](https://github.com/s1dashu/quiet-md/blob/main/docs/PERFORMANCE.md) 的价值在于给出了 Markion 可以复现的场景。

## 3. 从第一次打开到交稿

### 3.1 双击文件，只留够用的界面

目前已经默认采用紧凑界面，顶栏行高 34 个逻辑像素，窗口装饰另计。底栏高 28 个逻辑像素。单文件启动可自动让出文件树空间，显式布局选择优先。窗口变窄也会先缩侧栏，再把空间让给文档。[布局](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/layout.rs)和[紧凑顶栏](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/compact_chrome.rs)可以沿用。

目前[底栏](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/root_view.rs#L898)同时组织保存反馈、备份状态与操作、AI 入口、可选分支、字符数、词数和编辑时的行列。右侧统计区不收缩，左侧消息区会隐藏溢出内容。未配置同步时，界面仍有「尚未开启备份与同步」和「开启备份与同步」两个文本。[按钮实现](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/git_panel.rs#L1723)和[中文文案](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/i18n/git.rs#L195)均可核查。AI 入口存在和 AI 模型是否启用是两件事。

| 状态 | 建议常驻 | 展开后再看 |
| --- | --- | --- |
| 新建未命名 | 「未命名草稿」与「保存到…」，空白页仍直接输入 | 模板、导览、最近文件 |
| 普通写作 | 文件名显示一次，当前视图可切换，底部显示本地保存状态与正文长度 | 源码完整统计、路径、编码等详情 |
| 选中文字 | 在原统计位置显示「选中 126 字」 | 选区与全文精确统计、格式操作 |
| 源码与分栏 | 行列、文件状态、必要时的分支 | 更多统计和视图参数 |
| 已配置同步或 AI 正在运行 | 同步进度、可执行的一键同步，生成中可停止 | 历史、配置和诊断 |
| 冲突、只读、保存失败 | 明确说明哪个文件出了什么问题，保留「查看」「重试」等动作 | 技术细节和完整路径 |

一个容易被忽略的细节是，[新文档](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/lib.rs#L871)没有路径，初始修改标志为假，而[保存提示](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/root_view.rs#L233)只依据修改标志二选一。这使空白草稿也可能被标为「已保存」。应按路径、内容是否改动、落盘结果和恢复状态分别表达。只有确实写入恢复副本时才显示「草稿已备份到本机」。本地保存成功与远端同步成功分别展示。

设计上建议保留一排小工具，减少重复标题和竖线。主题强调色只标识焦点、选中项与主要动作。正文保持实色，半透明限制在辅助面板。单文档时弱化标签装饰，保留拖窗、双击空白处新建、关闭和未保存标识。小屏下先缩减低频功能，保存失败应可用键盘展开，不能依赖颜色或鼠标悬停。

现有 [chrome-platform 规范](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/openspec/specs/chrome-platform/spec.md#L632)要求持续展示字符、词数、编辑行列及可用分支。第一步可先收起未配置的服务入口、修正保存文案。若把统计折入详情，应先通过 OpenSpec 提案调整契约，保留完整显示选项和已配置工作区的一键同步。

### 3.2 写中文长文，让正文更稳定

[默认偏好](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/model.rs#L590)与[排版参数](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/mod.rs#L2529)显示，渲染正文起点为 14 px，基础段落行高 24 px、段距 12 px，常规可视化与阅读栏的最大宽度为 860 px。以全角字宽接近字号粗略估计，宽屏一行上限约 61 字，实际还受边距、字体与标点影响。已有字号、行距、段距、字体与自适应宽度设置。

建议保留现有参数，先对照试用一组「中文长文」预设。用户选择预设后仍能独立微调，既有配置保持原样。

| 观察项 | 现有基线 | 建议试验值 |
| --- | --- | --- |
| 正文与段落 | 14 px，基础行高 24 px，段后 12 px | 16 px，行高约 27 px，段后 10–12 px |
| 行长 | 最大宽度 860 px 或自适应 | 以 42–46 个全角字为目标，16 px 下约 672–736 px。窄窗随窗口收缩 |
| 混合内容 | 正文、表格、图表共享文档栏 | 正文保持行长，宽表格、代码和 Mermaid 块可单独横滚或展开 |
| 行内语法 | 「编辑时显示语法标记」默认关闭 | 标题、列表、引用与正文保持渲染。链接、行内公式等复杂内容仍有明确的局部编辑入口 |
| 样式边界 | 界面缩放和正文字号已分别配置 | 提供只调正文大小的快捷操作，与界面缩放清楚区分，不改变 Markdown 原文 |

**字数也要符合写作场景。** 以 `**你好，世界**` 为例，不含末尾换行。现有统计按源码计，包含 9 个字符和 1 个由空白分隔的词。可视化界面上读者只看到 5 个字符，其中 4 个是汉字。[统计实现](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/lib.rs#L5431)符合现行规范。建议明确区分「正文字符」「汉字」「源码字符」「空白分词」，选区优先显示相同口径的局部统计。正文字符可含标点，排除 Markdown 定界符和隐藏链接地址。表格、代码、公式、图片替代文字的规则应写入帮助并测试。正文统计复用现有渲染结果，在后台随版本更新，源码模式无需为统计触发一次完整解析。

**把专注和隐藏界面分开。** F7 已能减淡非当前段，F8 已能让光标居中。允许用户临时隐藏辅助面板，同时保持所有段落正常对比度。退出时恢复原有布局、滚动位置和焦点。查找、输入法候选、弹层和临时隐藏模式同时存在时，Esc 先处理最内层操作。

测试时请真实输入`采用**“实拍”**素材`、中英混排、长链接、带编号标题、表格内中文和行内公式。观察候选窗是否跟随、提交后能否一次撤销、点击链接标签是否改变行宽、切换中英文字体后下划线与基线是否稳定。选词和视口问题应纳入回归，例如 [#154](https://github.com/willmove/markion/issues/154) 与[候选版双击替换记录](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/docs/verification/release-v0.7.6/030af93/windows.md)。这些历史问题已有修复记录。

### 3.3 找文件，先解决第 301 项

本次对工作区做了只读统计。在该提交中，`openspec/` 有 **1,797 个 Markdown 文件**，其中 **635 个**文件名为 `spec.md`。在这个目录内筛选 `spec.md`，当前[文件树构建](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/root_view.rs#L4138)最多保留前 300 条，[过滤函数](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/root_view.rs#L4379)仍遍历所有条目以计算总数。按源码推算，余下 335 条需缩小筛选范围才能看到。这里的数量来自文件清点和逻辑推导，未在实窗中执行搜索。

1. 缓存匹配的条目序号。只在目录内容、查询、折叠状态或过滤选项改变时更新。在正文输入时不再重新筛选目录，只有当前文件标记等真正变化的行需要刷新。
2. 把「保留前 300 条」改成「所有结果可达，每帧只构建可见行与少量相邻行」。结果行突出文件名，重名时附上最短可辨别的父路径。
3. 在同一套快速面板里，默认检索已开标签、最近文件和工作区路径。`>` 查命令，`#` 查当前文档标题。空查询优先展示最近使用与固定项。标题跳转复用大纲。拼音首字母可作为中文文件名的可选匹配方式，先验证误匹配率。
4. 保留 `Ctrl/Cmd+F` 查本篇，`/` 插入内容，`Ctrl/Cmd+K` 插链接，`Ctrl/Cmd+Shift+P` 导出 PDF。`Ctrl/Cmd+P` 可作为快速面板候选，先核对各平台和用户自定义键位，冲突时保留用户选择。
5. 以后再考虑跨文件正文搜索。用户明确发起后给范围、结果片段、取消和进度。先验证是否值得做常驻索引。

[快捷键文档尾注](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/docs/keyboard-shortcuts.md#L165)仍把 Ctrl+P 列在直接切换视图的按键里，并称默认复用当前标签。当前[快捷键测试](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/tests.rs#L6266)明确没有该默认绑定，[偏好测试](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/storage/preferences.rs#L1904)显示默认复用窗口并新开标签。可以先对齐帮助、菜单与测试，避免用户把文档差异误认为功能故障。

### 3.4 阅读时能立刻回到刚才那一段

目前已有最近工作区切换、独立大纲和[非活动标签休眠后的视口恢复](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/openspec/specs/tab-memory-lifecycle/spec.md)。下一步优先处理跨位置的连续阅读。

- 从长文点进相对链接，跳至另一个文件，再执行「返回」，应回到原文件的原段及段内偏移。目录跳转和查找也可采用同一套返回逻辑，连续敲字不产生历史项。
- 在本地会话里保存可选阅读标记。优先按标题路径与邻近文本定位，内容变化太大时退回最近标题。只保留必要信息，允许关闭和清除，不将位置写入原文。
- 临时导航由快捷键或明确按钮打开，选择后自动退回正文。保留窄窗已有浮层，避免指针只是路过边缘就触发展开。正文不因临时浮层重新折行。
- 把最近工作区入口做得更易发现，可先加「固定」及路径说明。单文件用户无需看到工作区管理首页。

### 3.5 设置和交付，减少反复寻找

[首选项](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/root_view.rs#L7417)已有七个横向页签，宽度不足时可以滚动。先补一个跨页检索框。输入「字号」「行宽」「同步」「公式」直接展示路径、当前值和跳转动作。把常用写作选项放在前面，低频细节按组展开。沿用已有翻译键和控件，避免出现单独维护的第二套设置。

以写一篇带本地图片、Mermaid 和公式的公众号技术文章为例，建议将导出入口按读者去向组织，仍保留已有快捷键与完整格式清单。

| 交付目标 | 打开时先回答的问题 | 结果提示 |
| --- | --- | --- |
| 微信公众号 | 当前快照是否含未保存修改，有几张本地图片无法随复制带走 | 标明快照时间和未带走的图片，提供定位或返回原稿的路径 |
| Word | 目录、标题层级、公式可编辑性、图表和脚注如何保留 | 明确哪些内容会转为图片或降级，完成后可打开文件 |
| PDF | 纸张、分页、字体和宽表格是否合适 | 提供生成后的预览与所在目录 |
| 其他 | 复制 HTML、保存 HTML、LaTeX、图片各有什么结果 | 区分复制到剪贴板、写文件与打开浏览器 |

已有 [MarkNice 工作区](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/docs/marknice-workspace.md)会用内存快照打开本地浏览器，浏览器内的改动仅保留在当前会话，复制微信内容时已有本地图片提示。最有价值的改动是把限制提前到选择发布方式时，并列出具体图片。在支持明确的导回流程前，可保留「复制 MD」与「另存」，避免覆盖编辑器里更新的内容。不要自动上传本地图片。

交付检查沿用已有快捷键。Word 与 PDF 先检查当前稿件并允许返回问题行，成功后可打开或定位成品。MarkNice 在离开编辑器前列出受影响的图片，浏览器标明快照时间、未保存状态和会话边界。

## 4. 运行负担，先量出用户在等什么

第四阶段补充了[同机分布与原始记录](verification/delivery-performance-phase4/performance.md)。文末状态栏查询会复用已有逻辑行数缓存。首帧、正文绘制和输入回调分开记录，单个函数的提速不能替代端到端测量。

### 4.1 安装体积和手感要分别记录

按 [030af93 候选包清单](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/docs/verification/release-v0.7.6/030af93/candidate-packages.json) 的字节数换算，1 MiB 为 1,048,576 字节。

| 下载格式 | 压缩包大小 |
| --- | ---: |
| Windows x64 安装程序 | 22.82 MiB |
| Windows x64 便携 ZIP | 31.70 MiB |
| macOS Apple Silicon / Intel DMG | 28.14 / 29.72 MiB |
| Linux amd64 DEB / x86_64 RPM | 35.57 / 35.40 MiB |
| Linux x86_64 AppImage / Arch 包 | 55.51 / 33.53 MiB |

这些数字只反映下载量。不同打包方式包含的运行库和回退能力不同。先分解发行产物中的二进制、字库、图形依赖与离线资源，再按压缩后占比判断。现有 [Release 配置](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/Cargo.toml#L263)已经有 Thin LTO、单代码生成单元和剥离符号。若要试更激进的体积优化，同次测量启动、输入和导出。尤其要保留 Linux 低配置设备可启动的能力，以及 MarkNice 离线使用能力。

### 4.2 四条有明确代码依据的路径

| 路径 | 可以核实的现状 | 第一项试验 | 防止倒退 |
| --- | --- | --- | --- |
| 打开单篇 | [单文件入口](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/application.rs#L1088)会更新工作区。若新建父目录工作区，可触发[后台递归遍历](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/storage/file_tree.rs#L867)与目录监听，即使文件树没展开 | 只打开单文件且没有已配置的工作区需求时，先保留文件身份和所在目录，首次打开文件树、查找文件或使用工作区功能时再加载目录 | 当前文件的外部变更监测、相对链接与图片解析、恢复、已启用的备份不能中断。显式打开文件夹照常加载 |
| 输入与滚动 | 文件树展示行数有限，匹配计数依然遍历；[状态栏](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/status_bar.rs#L44)取行号时会[统计光标之前的换行符](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/text_util.rs#L34) | 先消除未变化的目录过滤和重复查询。长文行列先按文档版本与光标位置缓存，再视文末测量决定是否建立分段行索引 | 保持 UTF-8 边界、Unicode 列号、换行语义和撤销一致。缓存不应让一次输入又变为全文重算 |
| 静置与切后台 | [外部变更检查](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/application.rs#L1511)和[状态栏分支检查](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/status_bar.rs#L279)各有 2 秒定时循环。外部检查有空请求与在途保护。分支查找走文件系统，和[已按事件刷新的 Git 详情](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/git_panel.rs#L458)分开 | 对实际变更再通知界面。分支优先用相关事件和窗口激活刷新，监视不可用时低频兜底。记录每分钟唤醒和重绘次数 | 保留保存前核对、迟到结果检查与冲突保护。切回前台及时校验，不能把后台检测整体关掉 |
| 首次使用重功能 | [启动](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/bootstrap.rs#L513)会在线程中预热语法高亮，[AI 本地数据初始化](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/src/app/ai_panel.rs#L463)会清点恢复日志，历史记录仅在设置允许时读取 | 无代码的文章在首帧后空闲预热，开头有代码时提前预热。可选历史延后解码，保留必要恢复检查 | 测首次滚到代码块、首次找回会话的等待。不延迟未提交修改的恢复，不把后台任务移到敲字线程 |

[ArcMD 早期工程报告](https://github.com/Ciao1019/ArcMD/blob/main/docs/performance.md)还提供了一个有价值的取舍。它为文本位置做分段索引，输入法预编辑单独更新显示，避免写入撤销记录，长文页脚的索引工作等输入间隙再补。Markion 可以先试最后一项，把不需要逐键更新的统计从即时输入路径移走。

已有按版本共享的 Markdown 派生状态、语法高亮缓存、文本句柄、休眠标签和图像预算均值得保留。若只有文末明显变慢，再区分行号计算、文本移动、偏移更新、排版或帧调度各自占比。有证据指向文本复制后再评估 Rope 或分段缓冲结构。

### 4.3 为什么没有做速度排行榜

| 公开数据 | 测量边界 |
| --- | --- |
| [ArcMD](https://github.com/Ciao1019/ArcMD) 在 0.9.2 说明中列出正文输入的 CPU 场景构建 P95 0.159 ms | Apple M5，无窗口 CPU 场景构建，排除了系统派发与 GPU 呈现 |
| [Quiet](https://github.com/s1dashu/quiet-md/blob/main/docs/PERFORMANCE.md) 连续输入 P95 5.78 ms | Apple M5 Pro，约 100 万字符样本，首段末尾输入 100 次，逐次同步调用 `window.draw` |
| [Markion 历史实测](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/docs/performance.md) 的 1 MiB 局部编辑 P95 11.24 ms，另一轮输入回调至光标绘制 P95 33.14 ms | Windows，2026 年 11 月 11 日。前者只测模型，后者含界面工作但仍不含显示呈现 |
| [Markion 启动记录](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/docs/verification/writing-startup-windows-2026-12-01.md) 单文件首次编辑确认中位数约 444 ms | Windows，2026 年 12 月 1 日，开发构建、文件系统缓存已预热，22 字节文件，以标题变化确认输入 |

不同机器、不同输入位置、不同文件结构、不同计时终点，任何直接相除得到的倍数都会误导。v0.7.6 的 [P05](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/docs/verification/release-v0.7.6/030af93/coverage.csv) 记录了回调回放，仍需补同机连续输入与内存趋势。不能拿历史数值代表当前候选版。

## 5. 建议的验收方法

[第四阶段验收](verification/delivery-performance-phase4.md)附本机原生、模拟及待测范围，下一轮应继续使用相同夹具。条件变化后单独列出测量组。

选同一台设备、同一缩放比例、同一组真实文档，使用优化构建。冷启动、文件系统已预热的新进程、已运行实例复用分别统计。三款产品可比的任务用同一批外部输入和相同终点，编辑器内部计时仅用于自我对照。记录 P50、P95、最慢样本及输入结果，不把一次最快值作为结论。

| 任务 | 观察方法与建议目标 |
| --- | --- |
| 1. 打开并输入 | 比较空目录和 1.5 万篇目录中的同一小文件。先做 30 次首字符可靠性检查，目标零丢字。记录进程启动至接受输入、首帧可见以及后台任务结束的时间 |
| 2. 连续写作 | 用 100 KiB 和 1 MiB 中英混排稿在开头、中间、结尾输入、退格、选词和粘贴。加上中文输入法、公式、表格与图片。先争取同机文末延迟 P95 降低 20%，小稿不明显倒退，保存及一次撤销后逐字节核对 |
| 3. 文件树与快速跳转 | 打开 `openspec/`，筛选 `spec.md`。固定提交的 635 个目标均可到达，包括最后的 `specs/workspace/spec.md`。正文连续输入 100 字且目录未变时，目录过滤重算次数目标为 0 |
| 4. 窄窗与无障碍 | 测 800 和 1,280 逻辑像素宽，100%、125%、150% 界面缩放，中英文和长标签语言。保存冲突、当前视图和退出入口均可见或可直接访问。验证键盘焦点、读屏名称、对比度、减弱动效和候选窗位置 |
| 5. 内存与耗电 | 1、10、30 个标签分别预热，记录前台静置与后台各 5 分钟的 CPU、唤醒、重绘、常驻和私有内存。打开大图及 Mermaid 再关闭，重复三轮，区分有上限的缓存与持续增长。结合[内存诊断](https://github.com/willmove/markion/blob/c6d2fbbeed957c8b88eaa809fa623ae25e94efe8/docs/memory-retention.md)按来源检查 |
| 6. 从排版到交付 | 用同一篇带相对图片、表格、脚注和公式的稿件输出 Word、PDF 与微信内容。检查每项缺失是否提前可知，浏览器编辑是否被明确标为会话内容，导出失败后原稿是否完好 |
| 7. 真实用户验证 | 找中文长文作者和技术文档作者分别做原版与试验版交叉试用。观察首次找到文件的时间、误触、返回原段成功率、交稿遗漏，以及能否准确回答「现在保存到哪里了」 |

20% 是供立项讨论的目标。若分段计时表明某项开销很小，应降低其优先级。首字符可靠性、冲突数据安全、IME 和撤销正确性优先于性能分数。

**第一轮改动的验收目标**是让用户说清稿件保存到了哪里，文件树能找到全部匹配项，写作时目录过滤和无变化的后台检查不再触发重复工作。

## 6. 实施路线

每阶段单独建分支和 OpenSpec 变更。每次只改变一组可观察行为，按基线用相同文件、窗口和输入顺序复测。下表列出各阶段必须交付的结果。前文涉及的选区计数、输入缓冲区替换、启动调度、安装包拆分均为候选项，按测量结果另行立项。

| 阶段 | 用户目标 | 交付顺序 | 进入下一阶段前检查 |
| --- | --- | --- | --- |
| 一 · 轻量可靠 | 知道稿件是否落盘，目录再长也能找到文件 | 草稿、修改、已保存及冲突状态 → 简洁栏详情与可选工具 → 缓存文件列表及视口渲染 → 减少空闲检查 | 未命名稿不显示已保存，冲突保留两份内容，635 项的最后一项能打开，连续输入不重筛，无变化检查不请求重绘 |
| 二 · 舒适现代 | 长时间写中文时少受干扰 | 中英混排和字号行距预览 → 可一键退出的沉浸写作 → 偏好搜索及焦点、悬停、禁用态 | 800 和 1280 宽下检查中英文、125% 和 150% 缩放、深浅色。中文组字、撤销、光标定位正确，退出后还原布局，原稿字节不变 |
| 三 · 高效流畅 | 跨文档找回刚才的位置 | 统一命令入口与快捷键冲突检查 → 文件及标题快速切换 → 阅读位置和工作区收藏 | 重名结果有父路径，纯键盘可达，重启后恢复段落，失效路径可移除，万篇目录输入不中断 |
| 四 · 交付与性能 | 让同一份原稿可靠交付多个渠道 | Word、PDF 导出前检查 → 公众号预览与交接提示 → 三平台启动、内存、耗电和输入专项 | 同一夹具核验图片、公式、脚注、长表、缺失资源和失败恢复，按平台公布样本和分位数，确认取消或失败未改变原稿 |

第一阶段的 [OpenSpec 变更及任务](../openspec/changes/archive/2026-12-16-streamline-workspace-phase-one/proposal.md)已归档。不改变自动保存、恢复和同步策略，保持普通 Markdown、现有四种视图与原快捷键。目录缓存只保留一个当前投影。遇到遗漏行或定位错误时先回退渲染改动并保留复现夹具。若后台节流造成漏检，先恢复检查频率，保存前的磁盘身份校验始终启用。

### 第二阶段 · 舒适现代

`feat/comfortable-writing-phase2` 在第一阶段上集成主干至 `80e1a6f`。长文预设支持先试排再应用，旧配置继续使用原宽度。沉浸写作临时隐藏辅助面板，退出可还原原位置。偏好搜索支持八种界面语言和键盘定位。同步处理了系统面板粘贴、CRLF 行尾、查找计数及候选停顿期间的自动写入。详见[本阶段实测、截图与待验证范围](verification/comfortable-writing-phase2.md)。

已归档的 OpenSpec 变更包括[写作体验](../openspec/changes/archive/2026-12-16-improve-comfortable-writing/proposal.md)、[输入与查找](../openspec/changes/archive/2026-12-16-protect-writing-input-and-find/proposal.md)和[组字与自动保存](../openspec/changes/archive/2026-12-16-defer-autosave-during-composition/proposal.md)。仍需在真触控板、Retina 和其他平台复核。[Linux 跨进程预编辑错写](verification/release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md)继续单独跟踪。

### 第三阶段 · 高效流畅

`feat/efficient-navigation-phase3` 接续第二阶段 `acac88b`。快速打开共用一个面板，输入路径片段找文件，`#` 查当前标题，`>` 执行菜单命令、返回和管理阅读记录。原有自定义按键优先。收藏与阅读位置保存在本地会话，失效收藏可以移除。详见[第三阶段验证记录](verification/efficient-navigation-phase3.md)与[归档提案](../openspec/changes/archive/2026-12-16-enable-efficient-navigation/proposal.md)。

### 第四阶段 · 交付与性能

`feat/delivery-performance-phase4` 从第三阶段 `4294704` 接续，在独立分支集成主干至 `ac27f07`，随后接收 `8abecce` 的发布验证文档。交付验证覆盖同稿 Word、PDF、MarkNice 和只读目标重试。参见[结果、截图与命令](verification/delivery-performance-phase4.md)。本阶段未合入主干或发布。

### 第五阶段 · 跨平台验证与长文性能

`feat/native-validation-phase5` 接续 `386d23f`。在同一台 Apple Silicon 主机分开测量编辑、绘制、窗口显示和大图关闭后的占用。优化了版本内重复扫描、区段匹配和大图释放。参见[验收记录](verification/native-validation-phase5.md)及[性能对照](verification/native-validation-phase5/performance.md)。

### 建议的第六阶段 · 原生平台补验与输入尾延迟

按[第六阶段交接](lightweight-workspace-phase6-handoff.md)在 Windows 和 Linux 原生桌面复用相同输入。优先区分系统按键投递、文首视觉区段迁移和图形分配器长期驻留。独立安排冷缓存、整机功耗、读屏、减弱动效和经授权的作者试用。
