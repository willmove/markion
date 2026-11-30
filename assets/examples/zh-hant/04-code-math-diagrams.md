# 程式碼、數學公式與圖表

試用語法醒目標示、公式與 Mermaid 流程圖。

[返回索引](README.md)

## 程式碼區塊

圍欄開頭的語言名稱會影響語法醒目標示。替換語言名稱並比較畫面。

```python
tasks = ["閱讀資料", "撰寫草稿", "檢查內容"]
for number, task in enumerate(tasks, start=1):
    print(f"{number}. {task}")
```

## 數學公式

行內的 $d/n$ 表示已完成工作占全部工作的比例。把下列公式的變數換成具體數值。

$$
p = \frac{d}{n} \times 100\%
$$

## Mermaid 流程圖

在撰寫草稿和判斷是否可分享之間，加入同事審閱的步驟。

```mermaid
flowchart TD
    A[蒐集資料] --> B[撰寫草稿]
    B --> C{可以分享了嗎}
    C -->|是| D[匯出]
    C -->|否| B
```

在預覽和匯出檔案中檢查程式碼、公式和圖表。
