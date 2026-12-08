# 依赖准入设计

## Context

ADR-013 的选型 spike 使用提交 `cdfdf26483fa56f4f7d9d85e7c4c3924133b458b`。本次验证候选为 GitHub 标记 Latest 的稳定版 `v0.12.1`。该标签的 LICENSE 为 MIT。发布说明记录了五项已披露问题在此版本中的修复，Windows 可执行文件的发布记录不能证明 C 库可链接。

- [稳定版发布与安全说明](https://github.com/DeusData/codebase-memory-mcp/releases/tag/v0.12.1)
- [固定版本许可证](https://github.com/DeusData/codebase-memory-mcp/blob/v0.12.1/LICENSE)
- [上游公告](https://github.com/DeusData/codebase-memory-mcp/security/advisories)

## Goals / Non-Goals

- 验证固定发行版的来源、许可边界、Windows 构建和 C API 可用性。
- 在独立临时目录执行验证，结果以证据和 ADR 准入结论交付。后续接入单独评审。

## Decisions

- 以完整提交校验检出的上游源码及构建输入。对照 spike 版本检查 C API、编译条件、资源所有权和构建依赖。用原生 C 测试程序和小型合成 Rust 文件验证提取、调用关系、错误返回及清理。记录实际工具链、命令、链接产物、体积和结果。
- 构建依赖获取与运行期分别记录。用断网条件验证 C API 冒烟，并检查拟链接目标是否包含 MCP 服务、自动更新或无关索引组件。核对每项实际参与构建和分发组件的许可证及安全公告适用性。
- 只有来源、许可证、本地运行边界、Windows 构建和符号及调用边证据均满足时才记录准入通过。出现阻塞则提交暂缓结论及实测证据，版本或集成路径变更交人工审阅。

## Risks / Trade-offs

- 本轮以暂缓准入结项。ADR-016 已改定 Phase 1 Rust 路线，当前证据归档供后续复核。取得符合许可边界的 Windows 原生库后，另行评审并执行离线 C API 冒烟。

- 稳定标签与历史 spike 提交可能存在 API 差异。以标签实际头文件、构建目标和原生验证结果为准。
- 单文件冒烟只覆盖最小调用关系。结构查询接入后再按 ADR-008 验收 15 条结构题，其中 7 条调用边单列。
