# Phase 1 工程记忆回归评测

在仓库根目录用 PowerShell 7.2 或更新版本执行。先构建当前提交的 CLI，记录被测源码提交。题库会从自身记录的提交读取资料，评测用临时 Git 副本和独立 SQLite 索引。

```powershell
cargo build -p mnemex-cli
$revision = git rev-parse HEAD
$binary = 'target/debug/mnemex.exe'

./eval/phase1/Test-Corpus.ps1
./eval/phase1/Test-Results.ps1
./eval/phase1/Test-Run.ps1 -Binary $binary

$smokeReport = Join-Path $env:TEMP 'mnemex-phase1-smoke.json'
./eval/phase1/Run.ps1 -Binary $binary -BinaryRevision $revision -Smoke -Report $smokeReport

$report = Join-Path $env:TEMP 'mnemex-phase1-full.json'
./eval/phase1/Run.ps1 -Binary $binary -BinaryRevision $revision -Report $report
```

复跑时可用 `-Compare` 指向此前用同版题库生成的报告。`regressions` 提供从通过变为失败的案例及本次证据。报告同时记录题库哈希、资料提交、被测源码提交和二进制哈希。验证未提交的工作树时传入 `-WorkingTree`，此时 `-BinaryRevision` 记录工作树基于的提交。

报告逐题保留预期证据、实际输出和判定理由。结构题通过正式 `structure` 入口运行，按固定源码核对定义和调用位置。缺少该命令的历史二进制将结构题记为阻塞。调用边作为结构题的子集单列，冒烟运行只覆盖题库子集。

索引后可用以下命令直接查询。符号和调用方支持简单名称及完整限定名称。结果以 UTF-8 制表符分列，字段内的反斜杠、制表符和换行采用反斜杠转义。字节范围使用零基半开区间，行列从 1 开始。未解析引用保留调用位置，目标列为空。

```powershell
mnemex index --dir . --db index.sqlite
mnemex structure --dir . --db index.sqlite --symbol main
mnemex structure --dir . --db index.sqlite --caller index
```

## 首份基线

[首版逐题报告](baseline.json) 的资料版本和被测 CLI 源码版本均为 `a94839eb0a2950c6ba99d4ea74c6a8c980c63cd7`。首版题库可从提交 `11a9b09` 复核。当前题库修订了 `recall-02` 与 `freshness-02`，用 ADR-002 决策原文里的“哈希校验”作为查询。

| 类别 | 通过 | 失败 | 阻塞 |
| --- | ---: | ---: | ---: |
| 结构查询 | 0 | 0 | 15 |
| 其中调用边 | 0 | 0 | 7 |
| 决策召回 | 11 | 4 | 0 |
| 过时检测 | 13 | 2 | 0 |

`recall-10` 的完整问句命中历史实测记录，缺少 ADR-010 决策章节。`recall-15` 的技术术语查询命中两个预期章节，但备选方案排在正式决策前。两个失败的过时检测案例均缺少待核验的预期章节。
