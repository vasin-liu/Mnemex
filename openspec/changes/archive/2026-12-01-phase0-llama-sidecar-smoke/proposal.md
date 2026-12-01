# Phase 0 llama.cpp sidecar 冒烟

## Why

ADR-004 和 v3.1 §三、§十将 sidecar 生命周期列为 Phase 0 退出条件。需要在 Windows 上用真实 llama-server 验证本地启动、冲突处理和退出清理。

## What Changes

- 提供可显式运行的本地冒烟入口，验证 loopback 就绪、最小推理请求、端口冲突及残留进程清理。
- 保存实际运行证据，并按 v3.1 §二、§十记录设备矩阵的待测项。

## Capabilities

### New Capabilities

- `local-inference-sidecar`：本地推理子进程的启动、就绪、失败处理与回收。

### Modified Capabilities

- `decision-records` 纳入 ADR-014，登记 Windows 进程纳管及 FFI 边界。

## Impact

覆盖 Windows 冒烟入口与测试。由操作者提供本地 llama-server 和 GGUF 路径，项目无新增构建依赖或分发依赖。设备矩阵重测、LanceDB 验收与生产推理集成各自保留独立范围。
