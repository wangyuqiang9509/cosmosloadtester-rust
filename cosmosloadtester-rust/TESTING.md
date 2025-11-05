# 测试指南

本文档说明如何测试 Rust 版本的 Cosmos Loadtest 工具。

## 前置条件

1. **安装 Rust**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. **安装 Node.js** (用于构建 UI)
```bash
# 使用 nvm 或直接下载
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash
nvm install 16
```

3. **安装 grpcurl** (用于测试 gRPC 接口)
```bash
# macOS
brew install grpcurl

# Linux
go install github.com/fullstorydev/grpcurl/cmd/grpcurl@latest
```

## 构建项目

### 1. 构建服务器

```bash
cd cosmosloadtester-rust
cargo build --release
```

如果遇到网络问题，可以配置国内镜像：

```bash
# 编辑 ~/.cargo/config.toml
mkdir -p ~/.cargo
cat > ~/.cargo/config.toml << EOF
[source.crates-io]
replace-with = 'ustc'

[source.ustc]
registry = "https://mirrors.ustc.edu.cn/crates.io-index"
EOF
```

### 2. 构建 UI（可选）

```bash
cd ui
npm install
npm run build
```

## 单元测试

运行所有单元测试：

```bash
cargo test
```

运行特定模块的测试：

```bash
# 测试配置模块
cargo test --package loadtest-core --lib config

# 测试客户端模块
cargo test --package loadtest-core --lib client

# 测试统计模块
cargo test --package loadtest-core --lib stats
```

## 集成测试

### 1. 启动服务器

```bash
cargo run --bin loadtest-server -- --port 8080 --log-level debug
```

### 2. 测试健康检查

```bash
curl http://localhost:8080/health
# 应该返回: OK
```

### 3. 测试根路径

```bash
curl http://localhost:8080/
# 应该返回服务器信息和可用的客户端工厂列表
```

### 4. 测试 gRPC 接口

使用 grpcurl 测试 gRPC 服务：

```bash
# 列出所有服务
grpcurl -plaintext localhost:8080 list

# 列出服务的方法
grpcurl -plaintext localhost:8080 list orijtech.cosmosloadtester.v1.LoadtestService

# 查看方法定义
grpcurl -plaintext localhost:8080 describe orijtech.cosmosloadtester.v1.LoadtestService.RunLoadtest
```

## aiw3chain 测试网测试

### 准备工作

1. 确认 aiw3chain 测试网可访问：

```bash
# 测试 RPC 端点
curl https://devnet-rpc3.aiw3.io/status

# 测试 WebSocket 端点（需要 wscat）
npm install -g wscat
wscat -c wss://devnet-rpc3.aiw3.io/websocket
```

### 运行测试脚本

项目包含了一个自动化测试脚本：

```bash
./test-aiw3chain.sh
```

该脚本会执行三个测试：
1. 基础连接测试（5 连接，10 TPS，10 秒）
2. 中等负载测试（10 连接，50 TPS，30 秒）
3. 异步广播测试（10 连接，100 TPS，30 秒）

### 手动测试

#### 测试 1: 基础功能

```bash
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 2,
  "duration": {"seconds": 10},
  "send_period": {"seconds": 1},
  "transactions_per_second": 10,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 1,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"]
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

**预期结果：**
- 成功连接到 aiw3chain 测试网
- 发送约 20 个交易（2 连接 × 10 TPS × 10 秒）
- 返回统计信息（total_txs, avg_txs_per_second 等）

#### 测试 2: 性能测试

```bash
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 10,
  "duration": {"seconds": 60},
  "send_period": {"seconds": 1},
  "transactions_per_second": 100,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 2,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"],
  "stats_output_file_path": "/tmp/aiw3chain-perf-test.csv"
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

**预期结果：**
- 发送约 60,000 个交易（10 连接 × 100 TPS × 60 秒）
- 平均 TPS 接近 1000
- 生成 CSV 统计文件

#### 测试 3: 极限测试

```bash
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 50,
  "duration": {"seconds": 120},
  "send_period": {"seconds": 1},
  "transactions_per_second": 500,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 2,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"]
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

**预期结果：**
- 测试 aiw3chain 的极限性能
- 观察失败率和延迟
- 确定最大 TPS

## Web UI 测试

### 1. 访问 UI

打开浏览器访问 http://localhost:8080

### 2. 填写表单

- Client Factory: `aiw3-client-factory`
- Endpoints: `wss://devnet-rpc3.aiw3.io/websocket`
- Connection Count: `10`
- Duration: `60`
- Transactions Per Second: `100`
- Transaction Size: `250`
- Broadcast Method: `Sync`

### 3. 运行测试

点击 "Run load testing" 按钮

### 4. 查看结果

- 查看总交易数
- 查看平均 TPS
- 查看延迟分布图表
- 查看 QPS 随时间变化图表

## 性能基准

在标准配置下（10 连接，100 TPS），预期性能：

| 指标 | 预期值 |
|------|--------|
| 平均 TPS | 900-1000 |
| P50 延迟 | < 100ms |
| P95 延迟 | < 500ms |
| P99 延迟 | < 1000ms |
| 成功率 | > 95% |

## 故障排查

### 编译错误

如果遇到编译错误：

1. 更新 Rust 工具链：
```bash
rustup update
```

2. 清理并重新构建：
```bash
cargo clean
cargo build
```

3. 检查依赖版本兼容性

### 运行时错误

#### 连接失败

```
Error: WebSocket(连接失败: ...)
```

**解决方案：**
- 检查端点 URL 是否正确
- 确认网络连接
- 尝试使用 `ws://` 而不是 `wss://`（如果是本地测试）

#### 交易失败率高

```
Warning: 交易失败: code=1, log=...
```

**解决方案：**
- 降低 TPS
- 使用 sync 或 commit 广播方法
- 检查交易格式

#### 内存不足

```
Error: memory allocation failed
```

**解决方案：**
- 减少连接数
- 减少并发交易数
- 增加系统内存

### 性能问题

如果实际 TPS 远低于配置值：

1. 检查网络延迟：
```bash
ping devnet-rpc3.aiw3.io
```

2. 检查服务器资源：
```bash
top
htop
```

3. 调整参数：
- 减少连接数
- 使用 async 广播方法
- 增加 send_period

## 持续集成

### GitHub Actions 配置示例

```yaml
name: CI

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - name: Run tests
        run: cargo test --all
      - name: Check formatting
        run: cargo fmt -- --check
      - name: Run clippy
        run: cargo clippy -- -D warnings
```

## 报告问题

如果发现问题，请提供以下信息：

1. 错误消息和堆栈跟踪
2. 使用的配置参数
3. 服务器日志（使用 `--log-level debug`）
4. 系统信息（OS、Rust 版本等）
5. 重现步骤

## 下一步

- 查看 [README.md](README.md) 了解项目概述
- 查看 [EXAMPLES.md](EXAMPLES.md) 了解更多使用示例
- 运行 `./test-aiw3chain.sh` 进行完整测试

