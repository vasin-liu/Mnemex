# ADR-014：Windows sidecar 进程纳管

## 状态

Accepted

## 背景

ADR-004 将进程清理列入 Phase 0 退出条件。宿主可能在子进程启动期间被强制终止，操作系统需要从创建时起拥有足够信息来回收子进程。

## 决策

- Windows 冒烟宿主创建匿名 Job Object，配置 `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`。Job 句柄由宿主独占且不可继承。
- 用 `CreateProcessW` 和 `PROC_THREAD_ATTRIBUTE_JOB_LIST` 在创建时纳管。平台不支持或宿主所在 Job 拒绝嵌套时，启动失败并返回系统错误。
- Win32 声明、原始句柄与 `unsafe` 限于专用 Windows FFI 模块。模块向调用方提供拥有句柄的安全接口，负责初始化、释放并传播错误。调用系统 API，无新增第三方依赖。

## 备选方案

- 启动后调用 `AssignProcessToJobObject`。宿主在两次调用之间终止会留下未纳管进程，即使子进程以挂起状态创建。

## 后果

该冒烟入口要求支持创建时纳管的 Windows 版本。验收覆盖启动期间和就绪之后的宿主强制退出，同时验证端口冲突时原监听者继续运行。

## 引用

- ADR-004 与 v3.1 §三、§十。
- [Microsoft 进程创建属性](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute)
- [Microsoft Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)
