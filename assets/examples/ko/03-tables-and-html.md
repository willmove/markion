# 표와 HTML

열을 정렬하고 HTML 표의 셀을 병합해 봅니다.

[목록으로 돌아가기](README.md)

## Markdown 표

| 작업 | 담당자 | 예상 시간 |
| :--- | :---: | ---: |
| 자료 모으기 | 지민 | 2 |
| 초안 검토 | 서연 | 4 |
| [일정 확인](13-project-plan.md) | 민수 | 1 |

구분 행의 `:---`, `:---:`, `---:`는 왼쪽, 가운데, 오른쪽 정렬입니다. 시각적 편집에서 ‘상태’ 열을 추가하고 실행 취소해 보세요.

## 병합된 셀

소스로 전환하여 `rowspan`과 `colspan`을 바꾼 뒤 미리보기의 셀 배치를 확인하세요.

<table>
<tr><th rowspan="2">단계</th><th colspan="2">결과물</th></tr>
<tr><th>문서</th><th>검토</th></tr>
<tr><td>준비</td><td>계획서</td><td>검토 완료</td></tr>
</table>

<div>
<p><strong>굵게</strong>, <em>기울임</em>, <u>밑줄</u>, <s>취소선</s>.</p>
<p align="center"><img src="../images/markion.png" alt="함께 제공되는 Markion 로고" width="96" height="96"></p>
</div>

가로와 세로를 같은 비율로 바꾸면 그림이 찌그러지지 않습니다.
