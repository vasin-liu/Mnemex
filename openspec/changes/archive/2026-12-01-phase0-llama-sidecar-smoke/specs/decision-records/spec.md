# 决策记录增量

## MODIFIED Requirements

### Requirement: 批次一 ADR 覆盖面

项目 SHALL 在 `docs/adr/` 下维护批次一 ADR：编号 ADR-001 至 ADR-012，覆盖 v3/v3.1 定稿的十二项决策（向量库、双库一致性、embedding 选型与许可证、摘要运行时与 L2 档位、Kuzu 移除、MCP dual-era、评测集门禁、借力 vs 自研、L1.5 决策层、Agent 工件读写分离、扫描页策略）；GPUI 评估以观察记录单独存档，不占 ADR 编号。ADR-013 和 ADR-014 是后续决策，保留各自的编号和索引条目。

#### Scenario: 文件齐全

- **WHEN** 列出 `docs/adr/` 目录并与 `docs/adr/README.md` 索引对照
- **THEN** 批次一 12 份 ADR、ADR-013、ADR-014 及 GPUI 观察记录均存在，索引条目与这些文件一一对应

#### Scenario: 主题映射

- **WHEN** 按编号检查 ADR-001 至 ADR-012 的主题
- **THEN** 与 design.md 第 3 节的编号映射表逐条一致，无缺项

## ADDED Requirements

### Requirement: Windows sidecar 进程纳管登记

ADR-014 SHALL 记录 Windows sidecar 创建时纳管和关闭 Job 句柄时回收进程树的决策，并限定 Win32 FFI 的使用范围。

#### Scenario: 纳管与实现边界

- **WHEN** 审阅 ADR-014
- **THEN** 记录指明创建时纳管、独占不可继承的 Job 句柄及专用 FFI 模块，并引用 ADR-004 和 v3.1 §三、§十
