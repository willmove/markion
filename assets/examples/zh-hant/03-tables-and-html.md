# 表格與 HTML

調整欄位對齊，練習 HTML 表格的儲存格合併。

[返回索引](README.md)

## Markdown 表格

| 工作 | 負責人 | 預估時數 |
| :--- | :---: | ---: |
| 蒐集資料 | 小林 | 2 |
| 檢查草稿 | 小周 | 4 |
| [核對里程碑](13-project-plan.md) | 小陳 | 1 |

分隔列中的 `:---`、`:---:`、`---:` 分別代表靠左、置中和靠右。在視覺化編輯中新增「狀態」欄，再試著復原。

## 合併的儲存格

切換到原始碼修改 `rowspan` 和 `colspan`，在預覽中檢查欄位位置。

<table>
<tr><th rowspan="2">階段</th><th colspan="2">交付項目</th></tr>
<tr><th>文件</th><th>檢查</th></tr>
<tr><td>準備</td><td>專案計畫</td><td>已審閱</td></tr>
</table>

<div>
<p><strong>粗體</strong>、<em>斜體</em>、<u>底線</u>與<s>刪除線</s>。</p>
<p align="center"><img src="../images/markion.png" alt="隨附的 Markion 標誌" width="96" height="96"></p>
</div>

按相同比例修改寬度和高度，觀察圖片在預覽中的變化。
