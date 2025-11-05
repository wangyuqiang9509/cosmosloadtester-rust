# Cosmos Loadtest - Rust 实现

这是一个用 Rust 实现的 Cosmos/Tendermint 区块链压力测试工具，完全重新实现了 [cosmosloadtester](https://github.com/orijtech/cosmosloadtester) 的所有功能。

## 功能特性

- ✅ **完整的压测引擎** - 支持多连接并发发送交易
- ✅ **详细的统计分析** - 实时收集 QPS、延迟、百分位等指标
- ✅ **gRPC 服务器** - 提供 gRPC 和 gRPC-Web 接口
- ✅ **Web UI** - React 前端界面（复用原项目）
- ✅ **Cosmos SDK 集成** - 内置 Cosmos 交易生成器
- ✅ **可扩展架构** - 支持自定义客户端工厂

## 快速开始

### 前置要求

- Rust 1.70+ 
- Node.js 16+ (用于构建 UI)
- 一个运行中的 Tendermint/Cosmos 节点

### 构建

```bash
# 克隆或进入项目目录
cd cosmosloadtester-rust

# 构建所有组件（服务器 + UI）
make build

# 或者分别构建
make build-server  # 仅构建 Rust 服务器
make build-ui      # 仅构建 React UI
```

### 运行

```bash
# 运行服务器（默认端口 8080）
make run

# 或者指定端口
cargo run --bin loadtest-server -- --port 8080

# 生产模式运行
make run-release
```

服务器启动后，访问：
- **Web UI**: http://localhost:8080
- **gRPC 服务**: localhost:8080
- **健康检查**: http://localhost:8080/health

## 使用示例

### 对 aiw3chain 测试网进行压测

服务器内置了 aiw3chain 的客户端工厂配置，可以直接使用：

1. 启动服务器：
```bash
cargo run --bin loadtest-server -- --port 8080
```

2. 使用 Web UI 或 gRPC 客户端发送压测请求：

**Web UI 方式：**
- 打开浏览器访问 http://localhost:8080
- 填写压测参数：
  - Client Factory: `aiw3-client-factory`
  - Endpoints: `wss://devnet-rpc3.aiw3.io/websocket`
  - Connections: 10
  - Rate: 100 (TPS)
  - Duration: 60 (秒)
- 点击 "Run load testing" 开始压测

**命令行方式（使用 grpcurl）：**
```bash
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 10,
  "duration": {"seconds": 60},
  "send_period": {"seconds": 1},
  "transactions_per_second": 100,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 1,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"],
  "endpoint_select_method": 1
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

### aiw3chain 测试网端点

- **RPC**: https://devnet-rpc3.aiw3.io/
- **gRPC**: https://devnet-grpc3.aiw3.io/
- **API**: https://devnet-api3.aiw3.io/
- **Faucet**: https://devnet-faucet3.aiw3.io/
- **WebSocket**: wss://devnet-rpc3.aiw3.io/websocket

## 项目结构

```
cosmosloadtester-rust/
├── Cargo.toml              # Rust 工作空间配置
├── Makefile                # 构建脚本
├── README.md               # 本文件
├── proto/                  # Protocol Buffers 定义
│   └── orijtech/
│       └── cosmosloadtester/
│           └── v1/
│               └── loadtest_service.proto
├── crates/
│   ├── loadtest-core/      # 压测核心库
│   │   ├── src/
│   │   │   ├── config.rs   # 配置管理
│   │   │   ├── client.rs   # 客户端 trait
│   │   │   ├── executor.rs # 压测执行器
│   │   │   ├── stats.rs    # 统计收集
│   │   │   ├── transactor.rs # 事务发送器
│   │   │   └── websocket.rs  # WebSocket 连接
│   │   └── Cargo.toml
│   ├── cosmos-client/      # Cosmos SDK 客户端
│   │   ├── src/
│   │   │   └── lib.rs      # Cosmos 交易生成器
│   │   └── Cargo.toml
│   └── loadtest-server/    # gRPC 服务器
│       ├── src/
│       │   ├── main.rs     # 服务器入口
│       │   ├── server.rs   # gRPC 服务实现
│       │   └── proto.rs    # Protobuf 代码
│       ├── build.rs        # 构建脚本
│       └── Cargo.toml
└── ui/                     # React Web UI
    ├── src/
    ├── public/
    └── package.json
```

## 核心组件说明

### 1. 压测核心库 (loadtest-core)

提供压测的核心功能：

- **Config**: 压测配置管理
- **Client/ClientFactory**: 客户端接口和工厂模式
- **Executor**: 压测执行器，协调整个压测流程
- **Stats**: 统计收集和分析（QPS、延迟、百分位）
- **Transactor**: 事务发送器，管理发送速率和并发
- **WebSocket**: Tendermint WebSocket 连接管理

### 2. Cosmos 客户端 (cosmos-client)

实现 Cosmos SDK 交易生成：

- 支持生成标准 Cosmos 交易
- 内置 aiw3chain 配置
- 可扩展的消息类型支持

### 3. gRPC 服务器 (loadtest-server)

提供 gRPC 和 HTTP 服务：

- gRPC 服务（支持 gRPC-Web）
- HTTP 健康检查
- 客户端工厂注册和管理

## 可用的客户端工厂

服务器内置了以下客户端工厂：

- `aiw3-client-factory` - 专为 aiw3chain 配置
- `cosmos-client-factory` - 通用 Cosmos 客户端
- `default-cosmos-factory` - 默认 Cosmos 配置

## 开发

### 运行测试

```bash
make test
```

### 代码检查

```bash
make check
```

### 代码格式化

```bash
make fmt
```

### 生成 Protocol Buffers 代码

```bash
make proto
```

## 配置说明

### 压测参数

| 参数 | 说明 | 默认值 |
|------|------|--------|
| client_factory | 客户端工厂名称 | - |
| connections | 每个端点的连接数 | 1 |
| time | 压测持续时间（秒） | 60 |
| send_period | 发送批次周期（秒） | 1 |
| rate | 每秒每连接的交易数 | 100 |
| size | 交易大小（字节） | 250 |
| count | 最大交易数（-1 无限制） | -1 |
| broadcast_tx_method | 广播方法（async/sync/commit） | sync |
| endpoints | Tendermint WebSocket 端点列表 | - |

### 广播方法

- **async**: 异步广播，不等待任何确认（最快）
- **sync**: 同步广播，等待 CheckTx 完成
- **commit**: 提交广播，等待交易被包含在区块中（最慢）

## 性能优化建议

1. **连接数**: 根据目标节点的性能调整连接数，通常 10-50 个连接即可
2. **发送速率**: 从较低的 TPS 开始，逐步增加以找到节点的极限
3. **广播方法**: 使用 `async` 可以获得最高的 TPS，但无法确认交易状态
4. **交易大小**: 较小的交易可以获得更高的 TPS

## 故障排查

### 连接失败

- 检查端点 URL 是否正确（应该是 `ws://` 或 `wss://` 开头）
- 确认目标节点的 WebSocket 端点已启用
- 检查防火墙和网络连接

### 交易失败

- 查看日志中的错误信息
- 确认使用的客户端工厂与目标链兼容
- 检查交易大小是否符合链的要求

### 性能问题

- 减少连接数或发送速率
- 使用 `async` 广播方法
- 确保服务器有足够的资源（CPU、内存、网络带宽）

## 与 Go 版本的对比

| 特性 | Go 版本 | Rust 版本 |
|------|---------|-----------|
| 压测核心 | ✅ | ✅ |
| gRPC 服务 | ✅ | ✅ |
| gRPC-Web | ✅ | ✅ |
| Web UI | ✅ | ✅ |
| 统计分析 | ✅ | ✅ |
| 性能 | 优秀 | 优秀+ |
| 内存占用 | 中等 | 低 |
| 并发模型 | Goroutines | Tokio async |

## 许可证

Apache-2.0

## 贡献

欢迎提交 Issue 和 Pull Request！

## 相关链接

- [原 Go 版本](https://github.com/orijtech/cosmosloadtester)
- [Tendermint](https://tendermint.com/)
- [Cosmos SDK](https://cosmos.network/)
- [aiw3chain](https://aiw3.io/)

