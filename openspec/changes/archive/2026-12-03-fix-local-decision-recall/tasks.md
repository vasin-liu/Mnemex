# 实施任务

## 1. 复现并修复候选与排序

- [x] 1.1 先编写会失败的 CLI 集成测试，用真实 SQLite 和临时 Git 仓库复现两条路径：历史记录独占完整问句的字面命中，以及同一已接受 ADR 的备选方案排在正式决策之前。断言补查提示、正式决策排名和章节唯一性。
- [x] 1.2 以单元测试覆盖补查触发、合并去重、跨文档的相对顺序和截断前的章节重排，再修改候选收集与排序。运行 CLI 集成测试，核对来源核验、显式替代及空结果行为。

## 2. 固定题库验收

- [x] 2.1 使用与已归档基线相同的题库和资料提交复跑完整评测。确认 `recall-10` 和 `recall-15` 通过、基线 24 条已通过案例仍全部通过，逐题记录其余失败和结构阻塞。
- [x] 2.2 运行 `cargo build --workspace`、`cargo test --workspace`、`cargo clippy --workspace` 与 `openspec validate --all --strict`。每项验收前运行 `openspec validate fix-local-decision-recall --strict`。
