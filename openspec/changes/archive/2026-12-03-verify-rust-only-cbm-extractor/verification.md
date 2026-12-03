# Rust 专用提取器验证

## 结论

在固定版 `v0.12.1`（`a7158ac2f48ca646b4527341b76f930f2aeff87e`）的构建文件和源码中，未发现可构建符合默认许可范围的 Rust 专用 C API 库的目标或开关。独立编译 Rust 语法成功。继续复用完整的 `cbm_extract_file` 需要维护上游源码裁剪，当前证据不足以重新提交依赖准入。ADR-015 的暂缓结论继续有效，原准入任务 2.2 仍阻塞。

## 链接边界

| 编译输入 | 固定版本证据 | 边界 |
| --- | --- | --- |
| `internal/cbm/grammar_rust.c` | 包含 Rust parser 和 scanner，语法及 Tree-sitter runtime 各有 MIT 许可证 | 语法编译单元可独立编译 |
| `internal/cbm/lang_specs.c` | Rust 登记引用 `tree_sitter_rust`，同一语言表登记其他语法 | 只修改 Makefile 的语法文件列表不足以切断其他语法引用 |
| `internal/cbm/cbm.c` | 同一提取函数引用 PDF 提取、Rust LSP 和 C 预处理 | Rust 参数只控制运行分支。PDF 字符数据含 BSD-3-Clause 和 Unicode License v3，预处理编译单元包含 0BSD 的 simplecpp |
| `internal/cbm/lsp_all.c` | 同一编译单元包含 Rust LSP 和 Go 标准库数据 | 上游清单标明 Go 标准库类型数据源为 BSD-3-Clause。移除其他语言需拆分编译输入及共享依赖 |
| `Makefile.cbm` 的 `cbm` 目标 | 链接生产源码全集 | 包含 MCP、存储、向量和 UI 等组件 |

复核时在临时源码目录执行以下 PowerShell 命令。

```powershell
git rev-parse HEAD
git grep -n -E 'CBM_LANG_RUST|cbm_pdf_extract_document|cbm_preprocess_with_map|tree_sitter_rust|simplecpp.cpp|go_stdlib_data' -- internal/cbm
git grep -n -E 'GRAMMAR_SRCS|EXTRACTION_SRCS|LSP_UNITY_DEPS|^cbm:' -- Makefile.cbm
```

许可证以固定提交的各组件 LICENSE 和 [第三方许可清单](https://github.com/DeusData/codebase-memory-mcp/blob/v0.12.1/THIRD_PARTY.md) 为依据。以上是源码和构建清单核查，尚无最终库链接映射。

## Windows 实测与阻塞

在 VS 2022 x64 开发环境，使用 MSVC 工具集 14.44.35207 从固定源码目录执行：

```powershell
cl /nologo /std:c11 /utf-8 /c /Iinternal/cbm/vendored/common /Focbm-rust-grammar.obj internal/cbm/grammar_rust.c
```

退出码为 0，语法对象大小 1,157,283 字节。此前同一工具集编译共享的 `cbm.c` 在 GNU `__attribute__` 和 C 原子支持处失败。语法对象尚未链接 Tree-sitter runtime 或提取入口，无法执行 Windows ABI、直接调用、错误路径、资源释放及离线冒烟。

## 待评审路径

- 上游 Rust 提取器路径需要可核查的独立目标，至少拆分公共提取入口、语法注册及多语言 LSP 编译单元，再验证最终链接清单与 ABI。
- Rust 薄索引可以把独立语法编译结果用作可行性证据。需要按 ADR-008 在同一结构题库验证定义位置及调用边精度，尤其区分未解析引用与确定调用边。
