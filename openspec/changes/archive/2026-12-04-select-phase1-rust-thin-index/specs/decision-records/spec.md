## ADDED Requirements

### Requirement: Phase 1 Rust 结构索引路线

项目 SHALL 以单独编号 ADR 记录 Phase 1 Rust 结构索引采用自研薄索引，并明确该决策替代 ADR-013 的 Phase 1 Rust 路线。该记录 SHALL 引用原选型、暂缓准入和薄索引实验的证据。

#### Scenario: 追溯阶段性选型

- **WHEN** 维护者查看 Phase 1 Rust 的现行索引来源
- **THEN** ADR 索引和 ADR-013 的适用范围说明均指向新决策，原验证记录可追溯

### Requirement: Rust 结构索引生产验收边界

新 ADR SHALL 规定生产依赖先通过独立准入。确定调用边必须可追溯到调用方、调用位置、目标定义和解析依据。证据不足的调用必须保留为未解析引用。

#### Scenario: 评审生产接入

- **WHEN** 维护者检查 Phase 1 Rust 结构索引的交付条件
- **THEN** ADR 要求通过正常入口复跑三类固定题库，单列 7 条调用边结果，并验证既有 30 条文本案例无回退
