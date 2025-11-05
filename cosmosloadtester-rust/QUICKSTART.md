# 快速开始指南

这是一个 5 分钟快速开始指南，帮助您快速上手 Cosmos Loadtest Rust 版本。

## 前置条件

确保您已安装：
- Rust 1.70+ (`rustup` 推荐)
- 网络连接（用于下载依赖）

## 步骤 1: 进入项目目录

```bash
cd /home/yukeen/cosmosloadtester/cosmosloadtester/cosmosloadtester-rust
```

## 步骤 2: 构建项目

```bash
# 如果遇到网络问题，先配置国内镜像
mkdir -p ~/.cargo
cat > ~/.cargo/config.toml << EOF
[source.crates-io]
replace-with = 'ustc'

[source.ustc]
registry = "https://mirrors.ustc.edu.cn/crates.io-index"
EOF

# 构建项目（首次构建会下载依赖，需要几分钟）
cargo build --release
```

## 步骤 3: 运行服务器

```bash
./target/release/loadtest-server --port 8080
```

或者使用 Makefile：

```bash
make run-release
```

您应该看到类似的输出：

```
2025-11-05T14:00:00.000Z  INFO loadtest_server: Cosmos Loadtest 服务器启动中...
2025-11-05T14:00:00.001Z  INFO loadtest_server: 注册客户端工厂...
2025-11-05T14:00:00.002Z  INFO cosmos_client: 创建 Cosmos 客户端工厂: chain_id=aiw3chain-devnet
2025-11-05T14:00:00.003Z  INFO loadtest_server: 客户端工厂注册完成
2025-11-05T14:00:00.004Z  INFO loadtest_server: 可用的客户端工厂:
2025-11-05T14:00:00.005Z  INFO loadtest_server:   - cosmos-client-factory
2025-11-05T14:00:00.006Z  INFO loadtest_server:   - aiw3-client-factory
2025-11-05T14:00:00.007Z  INFO loadtest_server:   - default-cosmos-factory
2025-11-05T14:00:00.008Z  INFO loadtest_server: 服务器监听地址: http://0.0.0.0:8080
2025-11-05T14:00:00.009Z  INFO loadtest_server: 服务器启动成功!
```

## 步骤 4: 测试服务器

在另一个终端窗口：

```bash
# 测试健康检查
curl http://localhost:8080/health
# 应该返回: OK

# 查看服务器信息
curl http://localhost:8080/
```

## 步骤 5: 运行第一个压测

### 方式 1: 使用 grpcurl（推荐）

安装 grpcurl：

```bash
# macOS
brew install grpcurl

# Linux (需要 Go)
go install github.com/fullstorydev/grpcurl/cmd/grpcurl@latest
```

运行压测：

```bash
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 5,
  "duration": {"seconds": 10},
  "send_period": {"seconds": 1},
  "transactions_per_second": 10,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 1,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"],
  "endpoint_select_method": 1
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

### 方式 2: 使用测试脚本

```bash
./test-aiw3chain.sh
```

### 方式 3: 使用 Web UI

1. 打开浏览器访问 http://localhost:8080
2. 填写表单
3. 点击 "Run load testing"

## 步骤 6: 查看结果

压测完成后，您会看到类似的输出：

```json
{
  "totalTxs": "50",
  "totalTime": {
    "seconds": "10",
    "nanos": 123456789
  },
  "totalBytes": "12500",
  "avgTxsPerSecond": 5.0,
  "avgBytesPerSecond": 1250.0,
  "perSec": [
    {
      "sec": "0",
      "qps": 5.0,
      "bytesSent": 1250.0,
      ...
    }
  ]
}
```

## 常见问题

### Q: 编译失败，提示网络错误

**A**: 配置国内镜像（见步骤 2）

### Q: 连接 aiw3chain 失败

**A**: 检查网络连接，确认端点可访问：

```bash
curl https://devnet-rpc3.aiw3.io/status
```

### Q: grpcurl 未找到

**A**: 安装 grpcurl 或使用 Web UI

### Q: 端口 8080 已被占用

**A**: 使用其他端口：

```bash
./target/release/loadtest-server --port 8081
```

## 下一步

- 📖 阅读 [README.md](README.md) 了解更多功能
- 📚 查看 [EXAMPLES.md](EXAMPLES.md) 学习更多示例
- 🧪 阅读 [TESTING.md](TESTING.md) 了解测试方法
- 📊 查看 [PROJECT_SUMMARY.md](PROJECT_SUMMARY.md) 了解项目详情

## 快速命令参考

```bash
# 构建
make build              # 构建所有组件
make build-server       # 仅构建服务器
make build-ui           # 仅构建 UI

# 运行
make run                # 开发模式
make run-release        # 生产模式

# 测试
make test               # 运行单元测试
./test-aiw3chain.sh     # 运行 aiw3chain 测试

# 清理
make clean              # 清理构建文件
```

## 获取帮助

```bash
# 查看服务器帮助
./target/release/loadtest-server --help

# 查看 Makefile 帮助
make help
```

## 成功！

恭喜！您已经成功运行了第一个压测。现在您可以：

1. 调整参数进行更多测试
2. 尝试不同的广播方法
3. 测试不同的 TPS 和连接数
4. 导出统计数据到 CSV

祝您使用愉快！🚀

