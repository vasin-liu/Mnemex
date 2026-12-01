# local-inference-sidecar Specification

## Purpose
为 Windows 本地推理提供可验证的进程生命周期，确保冒烟调用仅经回环连接，并安全处理启动失败、端口冲突与进程退出。

## Requirements

### Requirement: 本地启动与就绪

冒烟入口 SHALL 使用显式提供的本地 llama-server 和 GGUF，只监听并访问 IPv4 loopback，在限定时间内确认自有进程就绪并取得一次非空生成结果。

#### Scenario: 真实服务启动

- **WHEN** 操作者提供可用的程序和模型且端口空闲
- **THEN** 冒烟入口通过回环连接完成一次有显式输出预算的生成请求

#### Scenario: 输入无效

- **WHEN** 本地程序或模型不可用
- **THEN** 冒烟入口以明确错误结束

### Requirement: 端口冲突与进程回收

冒烟入口 SHALL 在端口冲突时报告失败并保留原监听者，在正常结束、启动失败、超时或宿主异常退出后回收本次拥有的进程树。

#### Scenario: 端口被占用

- **WHEN** 目标端口在启动前或绑定时被其他进程占用
- **THEN** 冒烟入口报告端口冲突，原监听者继续运行

#### Scenario: 自有进程回收

- **WHEN** 冒烟完成、启动失败、等待超时或宿主被强制终止
- **THEN** 本次拥有的进程树退出，若其已绑定端口则释放该端口
