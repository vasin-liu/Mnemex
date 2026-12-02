# Phase 1 回归评测基线

## Why

本地决策召回已在真实仓库上运行，但实测发现被否决的备选方案可排在正式决策之前。按照 ADR-008、v3 §4.5 和 v3.1 §六建立固定题库，让后续分块、排序和结构索引改动可逐题比较。

## What Changes

- 建立结构查询、决策召回、过时检测三类题库，每类至少 15 条，并从中选取冒烟子集。
- 在固定版本的真实仓库上用现有 CLI 跑通决策召回与过时检测，发布可复现的逐题基线报告。
- 为结构查询预先固定符号和调用边的预期证据。按 ADR-013 接入结构索引前，将缺少执行入口的条目标为阻塞。

## Capabilities

### New Capabilities

- `phase1-regression-evaluation` 约定回归评测的样本、执行和报告行为。

### Modified Capabilities

## Impact

新增仓库内评测题库、PowerShell 运行入口和基线报告。运行入口复用现有 `mnemex index` 和 `mnemex recall`，本里程碑的验收依据是评测可复现性及逐题证据。
