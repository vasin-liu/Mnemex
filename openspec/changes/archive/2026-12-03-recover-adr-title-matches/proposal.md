# 按 ADR 标题召回正式决策

## Why

固定快照中，`dual-era` 位于 ADR-006 标题，正文检索因此遗漏正式决策。`pending_vectors` 则未出现在 ADR-002，原题与预期出处不符。按 v3 §4.5 和 ADR-008 分别验证召回能力和题目依据。

## What Changes

- 将已接受 ADR 的标题匹配纳入正式决策候选，供召回和来源核验使用。
- 将 ADR-002 的两条题目改用原文中的“哈希校验”，保留原始基线和题目调整记录。

## Capabilities

### New Capabilities

### Modified Capabilities

- `local-decision-recall` 增加标题命中时召回正式决策的要求。

## Impact

涉及本地 SQLite 查询、CLI 候选收集和 Phase 1 题库。复用已入库的章节路径及来源核验。
