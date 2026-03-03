# Docs Information Architecture Design (2026-03-04)

## Goal
将项目文档从“单文件大而全”升级为“主索引 + 分层专题”的可维护体系，同时兼顾对外叙事与对内执行。

## Chosen Approach
方案 B：
- `README.md` 作为入口与导航
- `ARCH.md` 作为当前架构入口
- `docs/product-os.md` 承载产品操作系统
- `docs/architecture-future.md` 承载未来架构蓝图
- `docs/roadmap.md` 承载里程碑路线
- `docs/kpi-and-experiments.md` 承载指标与实验体系

## Rationale
- 降低单文档认知负担
- 提高团队并行编辑效率
- 将“叙事层”和“执行层”解耦

## Risks
- 文档分散可能导致读者迷失
- 多文档之间的一致性维护成本上升

## Mitigation
- 通过 README 建立固定阅读路径
- 每个文档职责单一，避免交叉复制
