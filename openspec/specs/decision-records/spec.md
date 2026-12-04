# decision-records Specification

## Purpose
约束架构决策记录的覆盖面、六段结构与基线关系：批次一 ADR-001 至 ADR-012（加 GPUI 观察记录）仍只转写 v3/v3.1 已定稿结论，不引入新决策，不出现评审已否决的表述；ADR-013 是索引来源结论，允许新决策。引用必须指向基线文档的具体小节或对应 spike 记录。

## Requirements

### Requirement: 批次一 ADR 覆盖面

项目 SHALL 在 `docs/adr/` 下维护批次一 ADR：编号 ADR-001 至 ADR-012，覆盖 v3/v3.1 定稿的十二项决策（向量库、双库一致性、embedding 选型与许可证、摘要运行时与 L2 档位、Kuzu 移除、MCP dual-era、评测集门禁、借力 vs 自研、L1.5 决策层、Agent 工件读写分离、扫描页策略）；GPUI 评估以观察记录单独存档，不占 ADR 编号。ADR-013 和 ADR-014 是后续决策，保留各自的编号和索引条目。

#### Scenario: 文件齐全

- **WHEN** 列出 `docs/adr/` 目录并与 `docs/adr/README.md` 索引对照
- **THEN** 批次一 12 份 ADR、ADR-013、ADR-014 及 GPUI 观察记录均存在，索引条目与这些文件一一对应

#### Scenario: 主题映射

- **WHEN** 按编号检查 ADR-001 至 ADR-012 的主题
- **THEN** 与 design.md 第 3 节的编号映射表逐条一致，无缺项

### Requirement: ADR 结构完整性

每份 ADR SHALL 含六个部分：状态（Proposed/Accepted/Superseded）、背景、决策、备选方案、后果、引用；引用 SHALL 指向基线文档的具体小节而非泛指。

#### Scenario: 六段齐全

- **WHEN** 逐份检查 `docs/adr/ADR-*.md`
- **THEN** 六个部分全部存在，且"引用"指向 v3/v3.1 的具体章节号或小节名

#### Scenario: 状态标记

- **WHEN** 检查本批次 ADR 的状态字段
- **THEN** 全部为 Accepted（基线已定稿）；后续被替代时标 Superseded 并指向替代 ADR

### Requirement: ADR 与基线一致

批次一 ADR（ADR-001 至 ADR-012）的内容 SHALL 是 v3/v3.1 已定稿结论的忠实转写，不引入新决策、不修改已评审语义；与基线冲突处以基线为准。ADR-013 不在本条范围内。

#### Scenario: 无新决策

- **WHEN** 审阅 ADR-001 至 ADR-012 的「决策」部分
- **THEN** 每一条都能在引用的基线小节中找到对应表述，无凭空新增的技术决策

#### Scenario: 评审语义保持

- **WHEN** 对照 v3/v3.1 交叉评审回填记录检查易漂移点（如 freshness 确定性、denylist 语义、L1.5 相位、出云无撤销）
- **THEN** ADR 表述与回填后的定稿语义一致，不出现初稿中已被评审否决的表述

### Requirement: 索引来源只选一条

ADR-013 的决策 SHALL 只选定一个索引来源：自研薄索引，或包装一个具名的外部索引器。被包装索引器的许可证 SHALL 是 Apache-2.0 或 MIT。

#### Scenario: 选定自研

- **WHEN** ADR-013 的决策选定自研薄索引
- **THEN** 决策写出自研这一条，且没有同时把某个外部索引器写成索引来源

#### Scenario: 选定包装

- **WHEN** ADR-013 的决策选定包装
- **THEN** 决策点名恰好一个外部索引器，并写明其许可证是 Apache-2.0 或 MIT

### Requirement: 映射记录支撑结论

ADR-013 SHALL 引用一份 spike 记录。该记录对每个进入映射的候选 SHALL 写下仓库、SPDX 标识和提交或发布日期，并写下映射是否成立。

#### Scenario: 进入映射的候选都有记录

- **WHEN** 阅读 ADR-013 所引用的 spike 记录
- **THEN** 每个进入映射的候选都有仓库、SPDX 标识、提交或发布日期，以及映射是否成立

#### Scenario: 映射成立的含义

- **WHEN** spike 记录把某个候选的映射写成成立
- **THEN** 该候选的符号种类、内容哈希与提交、正文和整数边都能落到现有知识对象上，且 SQLite 仍是唯一事实来源

#### Scenario: 许可证不符则不进入映射

- **WHEN** 某候选的 SPDX 标识既不是 Apache-2.0 也不是 MIT
- **THEN** spike 记录标明它未进入映射，且 ADR-013 不选定它

### Requirement: 调用边精度不作为裁决

ADR-013 所引用的 spike 记录 SHALL 标明每个进入映射的候选，其调用边是名字匹配还是类型解析。ADR-013 的决策 SHALL NOT 以调用边精度作为选定索引来源的理由。

#### Scenario: 精度差异不决定选型

- **WHEN** spike 记录里一个候选是类型解析、另一个是名字匹配
- **THEN** ADR-013 的决策不把调用边精度写成选定某条臂的理由

### Requirement: 结论不替换已定存储

ADR-013 SHALL NOT 替换向量库首选，也 SHALL NOT 替换 SQLite 边表。ADR-009 SHALL 保持 Accepted。若仍需替换存储或边表，SHALL 另写一份编号 ADR，且该替换不因 ADR-013 生效。

#### Scenario: 决策门仍在

- **WHEN** 阅读 ADR-009 与 ADR-013
- **THEN** ADR-009 的状态仍是 Accepted，且 ADR-013 的引用指向 ADR-009

#### Scenario: 存储与边表不变

- **WHEN** 阅读 ADR-013 的决策
- **THEN** 决策没有把别的向量库或别的图存储写成新的事实来源

### Requirement: Windows sidecar 进程纳管登记

ADR-014 SHALL 记录 Windows sidecar 创建时纳管和关闭 Job 句柄时回收进程树的决策，并限定 Win32 FFI 的使用范围。

#### Scenario: 纳管与实现边界

- **WHEN** 审阅 ADR-014
- **THEN** 记录指明创建时纳管、独占不可继承的 Job 句柄及专用 FFI 模块，并引用 ADR-004 和 v3.1 §三、§十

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
