# serde_json 直接运行时依赖设计

## Context

既有锁文件包含 `serde_json 1.0.157`，Tree-sitter 准入曾核查其构建用途。Windows x64 的 `cargo tree` 也确认现有 CLI 已经通过存储栈间接引入它，这次增加的是摄取 crate 的直接依赖边。锁文件记录的特性相关条目不足以判定新增依赖边下实际链接的组件。

## Goals / Non-Goals

在 Rust 1.94、Windows x64 MSVC 上验证摄取 crate 的直接运行时依赖和可复现构建。Cargo 进程调用、模块发现和 CLI 变更由薄索引接入承担。

## Decisions

- 固定现有稳定版 `1.0.157`，使用 `serde_json::Value` 读取 JSON，避免在本次准入中追加派生宏或顺序保留特性。相比自写解析器，复用成熟实现可直接处理 JSON 转义和 Unicode 路径。
- 比较加入依赖前后的 Windows 目标普通依赖、构建依赖及反向特性树，分别记录摄取 crate 和 workspace 的实际解析结果。按构建与运行时用途记录许可证，采用仓库默认许可红线。
- 以上游近期发布和安全修复作为选版依据。已核对的公告包括 [0649](https://rustsec.org/advisories/RUSTSEC-2026-0649)、[0650](https://rustsec.org/advisories/RUSTSEC-2026-0650) 和 [0659](https://rustsec.org/advisories/RUSTSEC-2026-0659)。实施前复核 [上游发布](https://github.com/serde-rs/json/releases/tag/v1.0.157) 和公告的适用版本。

## Risks / Trade-offs

- 构建脚本与其他 workspace 成员可能启用额外特性。若新增运行时依赖边带入不满足仓库许可范围的组件，将实际特性来源和闭包带回评审。
- 此变更无数据迁移。若准入失败，撤回本次直接依赖、对应锁文件差异与验证测试。
