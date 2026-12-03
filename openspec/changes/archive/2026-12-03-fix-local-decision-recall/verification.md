# 决策召回修复验收

在 Windows 上用修改后的工作区构建 CLI。构建基于 `07b89e178c3f731d3aa3a2095cb9a7af6f9bf7ba`，包含本变更的未提交实现。被测二进制 SHA-256 为 `1095AB64E039E7B4177C0BBF00A643348996859365D3750FB388BF2F4C7A056B`。

评测资料使用 `a94839eb0a2950c6ba99d4ea74c6a8c980c63cd7`，题库 SHA-256 与 `eval/phase1/baseline.json` 一致。按 `eval/phase1/README.md` 执行完整题库和基线比对。

| 类别 | 通过 | 失败 | 阻塞 |
| --- | ---: | ---: | ---: |
| 决策召回 | 13 | 2 | 0 |
| 过时检测 | 13 | 2 | 0 |
| 结构查询 | 0 | 0 | 15 |

- `recall-10` 通过。CLI 显示“按技术术语匹配：DesignDecision”，ADR-010 的“决策”排在“备选方案”之前。
- `recall-15` 通过。直接查询 `DesignDecision` 时，ADR-010 的“决策”同样排在“备选方案”之前。
- 基线中已通过的 24 条全部继续通过。
- `recall-02`、`freshness-02` 仍缺少 ADR-002 的预期决策章节。`recall-06`、`freshness-06` 仍缺少 ADR-006 的预期决策章节。
- `structure-01` 至 `structure-15` 均因 ADR-013 的结构查询入口尚未接入而阻塞，其中 `structure-09` 至 `structure-15` 为调用边。

红测试在修改前观察到两类失败。修改后，workspace 构建、单元和集成测试通过，Clippy 无错误，OpenSpec 严格校验通过。
