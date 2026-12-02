# 文档发布任务

## 1. 发布产品路线

- [x] 1.1 将审阅通过的路线整理为 docs/product-roadmap.md。对照当前规范和 ADR 核对现状、三个样板任务、权限边界和相位门禁，确保候选渠道标为规划。
- [x] 1.2 更新根 README.md 的中文定位、现有能力和路线入口，从首页打开产品路线并检查相对链接。

## 2. 核对一致性

- [x] 2.1 核对项目工作指引中面向贡献者的产品简介及阶段描述，与 README 和已归档规范一致；保留既有工程约束。
- [x] 2.2 检查文档差异、运行 openspec validate clarify-personal-agent-roadmap --strict 与 openspec validate --all --strict，确认本次交付仅涉及文档。
