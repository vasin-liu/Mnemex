# Tree-sitter Rust 解析器准入验证

**通过 Windows x64 个人本地技术验证。** 首轮因许可门槛暂缓。用户确认个人本地使用的许可处理方式后，固定候选在 Rust 1.94.0 MSVC 上通过两项合成测试及全部 15 条结构题。生产接入仍需单独评审，公开分发前须复核实际制品及上游许可义务。

## 固定来源与依赖闭包

2026-12-08 查询 crates.io，`tree-sitter 0.27.2` 和 `tree-sitter-rust 0.24.2` 是各自最新且未撤回的稳定版，均标注 MIT。前者发布于 2026-11-07，上一稳定版发布于 2026-10-08。后者发布于 2026-03-27，上一稳定版发布于 2026-03-19。[运行库发布记录](https://docs.rs/crate/tree-sitter/0.27.2) · [语法包发布记录](https://docs.rs/crate/tree-sitter-rust/0.24.2)

用 Rust 1.94.0 为 `x86_64-pc-windows-msvc` 解析独立 Cargo 项目。表中只列该目标启用的普通及构建依赖。普通依赖是拟链接或分发的候选范围，尚无最终制品清单。

| 范围 | 解析版本 | Cargo 许可证 |
| --- | --- | --- |
| 普通 | tree-sitter 0.27.2、tree-sitter-rust 0.24.2、tree-sitter-language 0.1.9 | MIT |
| 普通 | regex 1.13.2、regex-automata 0.4.19、regex-syntax 0.8.12、streaming-iterator 0.1.9 | MIT OR Apache-2.0 |
| 普通，memchr 同时用于构建 | aho-corasick 1.1.5、memchr 2.8.4 | Unlicense OR MIT，可选 MIT |
| 构建 | cc 1.13.0、find-msvc-tools 0.1.17、shlex 2.0.1、serde_json 1.0.157、serde_core 1.0.229、itoa 1.0.19、hashbrown 0.17.2 | MIT OR Apache-2.0 |
| 构建 | equivalent 1.0.3、indexmap 2.14.2 | Apache-2.0 OR MIT |
| 构建 | zmij 1.0.23 | MIT |
| 构建 | foldhash 0.2.0 | Zlib |

在 RustSec 快照 `b5747e8b3a855e37e7667a550df07110e553de13` 中，按上述组件核对目录和公告修复版本。检出的 regex、hashbrown、shlex 和 serde_json 公告所列修复版本已覆盖候选闭包中的对应版本。该检查只覆盖指定快照。[RustSec 公告快照](https://github.com/RustSec/advisory-db/tree/b5747e8b3a855e37e7667a550df07110e553de13)

## 许可阻塞与替代组合

- 运行库固定启用 `regex/unicode`，实际解析到 `regex-syntax` 的 Unicode 表特性。其发布包另附 `src/unicode_tables/LICENSE-UNICODE`。
- 运行库的原生构建脚本编译 `src/lib.c`，经 `lexer.c` 和 `unicode.h` 包含 ICU 的 UTF-8 与 UTF-16 头文件。相关许可见发布包 `src/unicode/LICENSE`。
- 运行库构建依赖启用 `serde_json/preserve_order` 并引入 Zlib 许可的 `foldhash 0.2.0`。这项阻塞来自构建闭包。
- 分别检查关闭默认特性并开启 `std`、以及关闭默认特性且关闭 `std` 两种组合。二者都保留 `regex/unicode` 和 `foldhash`。独立 C 运行库也仍需审查 ICU 头文件路径，再评估是否值得维护另一个构建目标。

语言 ABI 静态核对显示，运行库头文件接受 13 至 15，Rust 语法生成的 `parser.c` 声明 ABI 15。两项发布包均通过 cc 构建原生代码。本次 Rust 1.94.0 x64 MSVC 实测编译、链接及加载语法成功。

## 复现依赖解析

在临时 Cargo 项目声明如下依赖。将 [本次解析锁文件](windows-x64.Cargo.lock) 复制为临时项目的 `Cargo.lock`，使用 `--locked` 复核许可清单。运行第二组对照时移除 features 中的 std。

```toml
[dependencies]
tree-sitter = { version = "=0.27.2", default-features = false, features = ["std"] }
tree-sitter-rust = "=0.24.2"
```

```powershell
cargo +1.94.0 tree --locked --target x86_64-pc-windows-msvc -e normal,build --prefix none --format '{p}|{l}'
cargo +1.94.0 tree --locked --target x86_64-pc-windows-msvc -e features,no-dev -i regex-syntax
cargo +1.94.0 tree --locked --target x86_64-pc-windows-msvc -e normal,build -i foldhash
```

## Windows 结构验证

探针位于 `experiment/`。测试最初因索引入口未实现而失败，补齐 Tree-sitter 前端后，两项合成测试均通过。前端提供定义、导入和调用节点，作用域及显式导入判据沿用归档的薄索引实验。位置为从 1 起算的行号与 UTF-8 字节列。

```powershell
$env:RUSTUP_TOOLCHAIN = '1.94.0'
$probe = 'openspec/changes/archive/2026-12-08-verify-tree-sitter-rust-parser/experiment'
cargo test --locked --offline --manifest-path "$probe/Cargo.toml"
pwsh -NoProfile -File "$probe/Measure-Structure.ps1" -Report (Join-Path $env:TEMP 'mnemex-tree-sitter-structure.json')
```

使用固定资料提交 `a94839eb0a2950c6ba99d4ea74c6a8c980c63cd7` 和题库 SHA-256 `C34B2F4A2299E9A7A99A42A4B674A2AD397408D72398C64AFCA0FBB374B45559`。核对 6 个模块、44,208 字节。一次观测耗时 160.58 ms，含探针启动与输出，编译及快照解包时间另计。

符号题 `structure-01` 至 `structure-08` 全部通过，位置与此前 Rust 薄索引实验一致。调用边结果如下。

| 用例 | 目标 | main.rs 行列 | 结果 |
| --- | --- | --- | --- |
| structure-09 | mnemex_cli::print_help | 26:13、43:13 | 通过 |
| structure-10 | mnemex_cli::index | 33:26 | 通过 |
| structure-11 | mnemex_cli::parse_index | 50:27 | 通过 |
| structure-12 | mnemex_ingest::scan::scan_text | 57:28 | 通过 |
| structure-13 | mnemex_ingest::git_bind::bind_text_commits | 64:23 | 通过 |
| structure-14 | mnemex_cli::sync_sections | 75:23 | 通过 |
| structure-15 | mnemex_ingest::reconcile::plan_text_sync | 120:20 | 通过 |

样本内 7 条调用边覆盖 8 个位置，失败、未解析和误连均为 0。合成测试中的形参遮蔽和跨 crate 重名保持未解析。该结论限于显式模块清单与固定样本。自动模块发现、宏展开、实际 Cargo 配置求值和完整名字及类型解析仍是生产接入限制。生产 CLI 的结构查询尚待接入。
