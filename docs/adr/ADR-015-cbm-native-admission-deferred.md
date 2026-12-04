# ADR-015：暂缓 codebase-memory-mcp 原生依赖准入

## 状态

Accepted

## 背景

ADR-013 选定 codebase-memory-mcp 作为结构索引来源。本次核查稳定版 `v0.12.1`，提交 `a7158ac2f48ca646b4527341b76f930f2aeff87e`，主项目为 MIT。Windows 整机目标与原生提取器的链接边界存在差异。

## 决策

- 暂缓引入该版本。现有上游构建目标包含默认许可证范围以外的组件，且本地 MSVC 探测未产出可链接的原生提取器。
- 重新评审时，提交明确的原生提取器源文件和链接清单、组件许可证以及 Windows 同 ABI 构建与离线 C API 实测。任何版本或集成路径变更都需先评审。

## 后果

- ADR-013 保留为选型依据。结构查询入口和相关 15 条回归案例等待原生准入证据。
- 准入证据归入 OpenSpec `admit-codebase-memory-mcp` 的 `verification.md`。
