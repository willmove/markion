# 表と HTML

Markdown の表を編集し、HTML のセル結合を試します。

[一覧に戻る](README.md)

## Markdown の表

| 作業 | 担当 | 予定時間 |
| :--- | :---: | ---: |
| 資料を集める | 佐藤 | 2 |
| 下書きを確認する | 鈴木 | 4 |
| [計画を更新する](13-project-plan.md) | 高橋 | 1 |

区切り行の `:---`、`:---:`、`---:` は左、中央、右揃えを指定します。ビジュアル編集で「状況」列を追加し、元に戻してみましょう。

## HTML の結合セル

ソースに切り替えて `rowspan` と `colspan` を編集し、プレビューで表の列を確認します。

<table>
<tr><th rowspan="2">段階</th><th colspan="2">成果物</th></tr>
<tr><th>文書</th><th>確認</th></tr>
<tr><td>準備</td><td>計画書</td><td>レビュー済み</td></tr>
</table>

<div>
<p><strong>太字</strong>、<em>斜体</em>、<u>下線</u>、<s>取り消し線</s>。</p>
<p align="center"><img src="../images/markion.png" alt="同梱の Markion ロゴ" width="96" height="96"></p>
</div>

画像の `width` と `height` を同じ比率で変えてください。
