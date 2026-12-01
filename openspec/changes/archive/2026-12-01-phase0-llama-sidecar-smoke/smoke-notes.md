# Windows sidecar 冒烟记录

## 运行方式

准备本地 llama-server 和支持聊天模板的 GGUF。使用空闲的 IPv4 回环端口，运行：

```powershell
cargo run -p mnemex-cli --bin sidecar-smoke -- 'D:\path\llama-server.exe' 'D:\path\model.gguf' 8172
```

端到端测试从 `MNEMEX_LLAMA_SERVER` 和 `MNEMEX_LLAMA_MODEL` 读取本地文件路径：

```powershell
cargo test -p mnemex-cli --test sidecar_smoke generates_with_real_llama_server -- --ignored
```

## 已验证

- Windows 参数校验、监听归属判定、子进程创建失败、Job 关闭后的子进程回收，以及启动期和已监听时强制终止宿主后的进程退出。
- 真实回环端口被占用时，冒烟入口报错且原监听者仍可连接。
- 启动等待期间出现其他监听者时报告冲突，未出现监听时返回超时。两个场景均用真实 Windows 子进程验证。
- 真实推理使用 Windows x64 CPU 版 llama.cpp b11865（提交 `9a0fde996`）与 axteam 的 Qwen3.5-0.8B Q4_K_M GGUF。安装前后均核验下载物 SHA-256。测试机为 Intel Core i7-1165G7，内存约 31.7 GiB。
- 启动参数为 `--host 127.0.0.1 --ctx-size 1024 --reasoning off`，使用空闲端口，生成上限 32 token。响应为 `hello`，进程退出码为 0，随后同一端口可重新绑定。
- 对同一真实服务传入一个非 GGUF 的本地文件，启动返回退出码 1，冒烟入口报告子进程错误，随后同一端口可重新绑定。

## 待实测

- 设备矩阵另行记录互斥调度下的 tok/s、L1.5 每 chunk 延迟和峰值内存。
