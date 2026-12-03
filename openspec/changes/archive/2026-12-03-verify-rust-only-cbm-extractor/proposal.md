# 验证仅支持 Rust 的原生提取器

## Why

ADR-015 暂缓准入。上游整机构建和通用提取器包含超出默认许可范围的组件，现有 MSVC 路径也未产出库。本次验证 Rust 提取所需的最小链接边界，依据 ADR-013、ADR-015 和 v3 §4.1、§4.4。

## What Changes

- 继续使用 `codebase-memory-mcp v0.12.1`，主项目为 MIT，固定提交 `a7158ac2f48ca646b4527341b76f930f2aeff87e`。
- 在临时目录核对 Rust 提取入口的源文件、最终链接对象和许可证，评估能否用独立构建目标隔离其他组件。
- 若许可边界成立，验证 Windows x64 ABI 和离线 C API。若裁剪需要长期维护分叉，记录证据并将路径选择交人工评审。

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

交付可复现的实验与结论。生产依赖、Rust FFI 和结构查询入口属于后续变更。
