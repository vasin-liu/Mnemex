# 修复本地决策召回

## Why

Phase 1 基线发现 ADR-010 的完整问句只召回历史实测记录，而技术术语查询把被否决的备选方案排在正式决策之前。按照 v3 §4.5 和 ADR-008，用固定题库验证候选召回与同源章节排序。

## What Changes

- 混合语言问句只有历史材料匹配完整字面时，补查技术术语并合并候选。
- 同一已接受 ADR 的正式决策与备选方案均命中时，优先展示正式决策。
- 通过固定样本 `recall-10` 和 `recall-15` 验证修复，并逐题比对基线中的全部已通过案例。

## Capabilities

### New Capabilities

### Modified Capabilities

- `local-decision-recall` 补齐历史材料命中时的候选召回与同一 ADR 的章节排序要求。

## Impact

涉及 `mnemex-cli recall` 的候选收集、排序与回归测试。沿用现有 SQLite 查询与来源核验，并使用 Phase 1 评测入口。
