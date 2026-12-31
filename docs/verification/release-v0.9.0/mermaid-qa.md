---
title: "Markion 0.9.0 · 导出验收"
author: "QA"
---

# 编辑部的一天

导出前的标记为 **QA-090**。以下是合成样例，正文含中文、English 和组合字符 é。

## 宽图与回路

```mermaid
flowchart TD
  A[接收来稿] --> B{安排审校}
  B --> C[核对目录与正文标题]
  B --> D[检查参考文献与脚注]
  B --> E[确认印刷版页码顺序]
  B --> F[复查图表及中文标签]
  B --> G[检查封面和作者署名]
  C --> H[汇总校对结果]
  D --> H
  E --> H
  F --> H
  G --> H
  H -->|返工| B
  H --> I[出版]
```

## 图后正文

此处继续纵向排版。检查前一张图最右侧的节点、回路、“出版”文字和图题。

```mermaid
sequenceDiagram
  Alice->>Bob: Draft
  Bob-->>Alice: Approved
```

```mermaid
classDiagram
  class Article
  Article : +title
  Article : +review()
  Editor --> Article
```

```mermaid
stateDiagram-v2
  [*] --> Draft
  Draft --> Published
  Published --> [*]
```

```mermaid
erDiagram
  EDITOR ||--o{ ARTICLE : reviews
```

## 图片和源码

```mermaid
pie title Articles
  "Draft" : 40
  "Published" : 60
```

```mermaid-source
flowchart LR
  Sample --> Source
```

```rust
let issue = 90;
```

下面的无效输入应保留为代码，导出应继续。

```mermaid
not a diagram <&>
```

> ```mermaid
> flowchart LR
>   Start[开始] --> End[结束]
> ```

全文结束 **QA-090-END**。
