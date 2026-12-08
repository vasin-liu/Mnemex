# codebase-memory-mcp v0.12.1 准入核查

## 本轮结论

暂缓准入，本轮核查结项。任务 2.2 的离线 C API 冒烟未执行。重新审查时须先提交符合许可范围的 Windows x64 原生库及链接清单，再用合成 Rust 样例验证符号、调用边、错误路径和资源释放。ADR-016 已选定 Phase 1 Rust 薄索引。

## 来源与维护

通过 Git 浅克隆检出稳定标签 `v0.12.1`，核对 HEAD 为 `a7158ac2f48ca646b4527341b76f930f2aeff87e`，提交日期 2026-10-16。远端有连续的 `v0.12.0` 和 `v0.12.1` 标签，默认分支查询返回不同提交。发布说明记录了对多平台分发的修复及五项 2026-11-17 披露问题的修复，公告编号为 CVE-2026-114494、114495、114496、114497 和 114499。该记录仅覆盖上游公开证据，提取器路径的运行验证仍待完成。

来源见 [稳定版发布说明](https://github.com/DeusData/codebase-memory-mcp/releases/tag/v0.12.1)、[安全公告](https://github.com/DeusData/codebase-memory-mcp/security/advisories) 和 [第三方清单](https://github.com/DeusData/codebase-memory-mcp/blob/v0.12.1/THIRD_PARTY.md)。

## 拟链接组件

| 上游构建范围 | 上游标注 | 核查结果 |
| --- | --- | --- |
| 主项目、Tree-sitter runtime、mimalloc、yyjson | MIT | 单项许可证符合默认范围 |
| Nomic 嵌入数据 | Apache-2.0 | 上游整机目标包含，结构提取无需该组件 |
| TRE、LZ4 | BSD-2-Clause | 整机目标包含，超出默认范围 |
| Zstandard | BSD-3-Clause 或 GPLv2，上游选 BSD | 整机目标包含，超出默认范围 |
| SQLite | Public Domain | 整机目标包含，超出本次默认范围 |
| simplecpp | 0BSD | C 预处理单元直接包含实现，超出默认范围 |
| Adobe Glyph List、Unicode 字符数据 | BSD-3-Clause、Unicode License v3 | PDF 提取路径包含，超出默认范围 |

`Makefile.cbm` 的 `cbm` 目标链接可执行文件，源清单包括 MCP、守护进程、UI、语义向量和存储。该文件未提供独立提取器库目标。即使从整机目标缩到 `EXTRACTION_SRCS`，`cbm.c` 仍引用 `cbm_pdf_extract_document`，预处理对象也直接包含 simplecpp。只向 API 传入 Rust 语言枚举不足以隔离这些链接依赖。

## Windows 构建证据

在临时源码目录加载 VS 2022 的 `vcvars64.bat`，使用 MSVC x64 工具集 `14.44.35207` 执行对象编译探测。

```text
cl /nologo /std:c11 /utf-8 /c /Iinternal/cbm /Isrc /Iinternal/cbm/vendored/ts_runtime/include /Ivendored/mimalloc/include /Ivendored/sqlite3 internal/cbm/cbm.c
```

退出码 2。编译器在 `src/foundation/arena.h:80` 报 C2061/C2059，涉及 GNU `__attribute__`，并在 `vcruntime_c11_stdatomic.h:12` 报 C1189，提示 C 原子支持未启用。该探测只验证现有 MSVC 路径。上游 Windows 整机 CI 使用 MSYS2 CLANG64，与本探测的工具链不同。本次无原生库产物、最终链接清单或体积数据。

## C API 核对

固定标签的头文件声明 `cbm_extract_file` 和 `cbm_free_result`。定义记录含名称、限定名、相对路径和行范围。调用记录含调用方限定名、原始被调用名称及调用位置，原始名称仍需结合解析证据才能映射为确定调用边。文档要求调用方释放结果，且输入缓冲区在调用期间有效。该部分来自头文件静态核查，Windows 上的合成 Rust 提取、错误路径、资源释放及离线运行均未完成。
