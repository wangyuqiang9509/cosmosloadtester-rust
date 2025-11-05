# 使用示例

本文档提供了各种使用场景的详细示例。

## 基础示例

### 1. 简单的压测

对本地 Tendermint 节点进行 60 秒的压测：

```bash
# 启动服务器
cargo run --bin loadtest-server -- --port 8080

# 使用 grpcurl 发送请求
grpcurl -plaintext -d '{
  "client_factory": "cosmos-client-factory",
  "connection_count": 5,
  "duration": {"seconds": 60},
  "send_period": {"seconds": 1},
  "transactions_per_second": 50,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 1,
  "endpoints": ["ws://localhost:26657/websocket"]
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

### 2. 高并发压测

使用 20 个连接，每秒 1000 个交易：

```bash
grpcurl -plaintext -d '{
  "client_factory": "cosmos-client-factory",
  "connection_count": 20,
  "duration": {"seconds": 120},
  "send_period": {"seconds": 1},
  "transactions_per_second": 1000,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 2,
  "endpoints": ["ws://localhost:26657/websocket"]
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

## aiw3chain 测试网示例

### 1. 基础压测

对 aiw3chain 测试网进行基础压测：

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

### 2. 极限压测

测试 aiw3chain 的极限性能：

```bash
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 50,
  "duration": {"seconds": 300},
  "send_period": {"seconds": 1},
  "transactions_per_second": 500,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 2,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"],
  "endpoint_select_method": 1,
  "stats_output_file_path": "/tmp/aiw3chain-loadtest.csv"
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

### 3. 多端点压测

同时对多个端点进行压测：

```bash
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 10,
  "duration": {"seconds": 120},
  "send_period": {"seconds": 1},
  "transactions_per_second": 200,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 1,
  "endpoints": [
    "wss://devnet-rpc3.aiw3.io/websocket"
  ],
  "endpoint_select_method": 1
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

## 不同广播方法的对比

### Async（异步）- 最快

```bash
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 10,
  "duration": {"seconds": 60},
  "send_period": {"seconds": 1},
  "transactions_per_second": 500,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 2,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"]
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

### Sync（同步）- 平衡

```bash
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 10,
  "duration": {"seconds": 60},
  "send_period": {"seconds": 1},
  "transactions_per_second": 200,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 1,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"]
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

### Commit（提交）- 最可靠

```bash
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 5,
  "duration": {"seconds": 60},
  "send_period": {"seconds": 1},
  "transactions_per_second": 50,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 3,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"]
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

## 使用 Web UI

1. 启动服务器：
```bash
cargo run --bin loadtest-server -- --port 8080
```

2. 打开浏览器访问 http://localhost:8080

3. 填写表单：
   - **Client Factory**: 选择 `aiw3-client-factory`
   - **Endpoints**: 输入 `wss://devnet-rpc3.aiw3.io/websocket`
   - **Connection Count**: 10
   - **Duration**: 60 秒
   - **Transactions Per Second**: 100
   - **Transaction Size**: 250 字节
   - **Broadcast Method**: Sync

4. 点击 "Run load testing" 按钮

5. 等待压测完成，查看结果图表

## 使用 Python 客户端

创建一个 Python 脚本来调用 gRPC 服务：

```python
import grpc
from google.protobuf import duration_pb2
# 需要先生成 Python 的 protobuf 代码
# from proto import loadtest_service_pb2, loadtest_service_pb2_grpc

def run_loadtest():
    channel = grpc.insecure_channel('localhost:8080')
    stub = loadtest_service_pb2_grpc.LoadtestServiceStub(channel)
    
    request = loadtest_service_pb2.RunLoadtestRequest(
        client_factory='aiw3-client-factory',
        connection_count=10,
        duration=duration_pb2.Duration(seconds=60),
        send_period=duration_pb2.Duration(seconds=1),
        transactions_per_second=100,
        transaction_size_bytes=250,
        transaction_count=-1,
        broadcast_tx_method=1,
        endpoints=['wss://devnet-rpc3.aiw3.io/websocket'],
        endpoint_select_method=1
    )
    
    response = stub.RunLoadtest(request)
    
    print(f"Total Transactions: {response.total_txs}")
    print(f"Total Time: {response.total_time.seconds}s")
    print(f"Average TPS: {response.avg_txs_per_second:.2f}")
    print(f"Average Bytes/s: {response.avg_bytes_per_second:.2f}")

if __name__ == '__main__':
    run_loadtest()
```

## 统计输出

### CSV 格式

指定 `stats_output_file_path` 参数可以将统计信息导出为 CSV 文件：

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
  "stats_output_file_path": "/tmp/loadtest-stats.csv"
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

CSV 文件包含以下字段：
- `total_time`: 总时间（秒）
- `total_txs`: 总交易数
- `total_bytes`: 总字节数
- `avg_tx_rate`: 平均 TPS
- `avg_data_rate`: 平均数据速率（字节/秒）
- `successful_txs`: 成功的交易数
- `failed_txs`: 失败的交易数

## 性能调优建议

### 1. 逐步增加负载

从低负载开始，逐步增加：

```bash
# 第一轮：低负载
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 5,
  "transactions_per_second": 50,
  ...
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest

# 第二轮：中等负载
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 10,
  "transactions_per_second": 100,
  ...
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest

# 第三轮：高负载
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 20,
  "transactions_per_second": 200,
  ...
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest
```

### 2. 监控目标节点

在压测期间，监控目标节点的：
- CPU 使用率
- 内存使用率
- 网络带宽
- 磁盘 I/O

### 3. 调整参数

根据监控结果调整参数：
- 如果节点 CPU 满载，减少 TPS
- 如果网络带宽饱和，减少连接数或交易大小
- 如果内存不足，减少并发连接数

## 故障排查

### 查看服务器日志

```bash
# 启动服务器时设置日志级别
cargo run --bin loadtest-server -- --port 8080 --log-level debug
```

### 测试连接

```bash
# 测试 WebSocket 连接
wscat -c wss://devnet-rpc3.aiw3.io/websocket

# 测试 HTTP 健康检查
curl http://localhost:8080/health
```

### 常见错误

1. **连接超时**
   - 检查端点 URL 是否正确
   - 确认防火墙设置
   - 尝试减少连接数

2. **交易失败率高**
   - 降低 TPS
   - 使用 sync 或 commit 广播方法
   - 检查交易格式是否正确

3. **服务器崩溃**
   - 减少并发连接数
   - 增加服务器资源
   - 检查是否有内存泄漏

## 更多资源

- [README.md](README.md) - 项目概述和快速开始
- [aiw3chain 文档](https://docs.aiw3.io/)
- [Tendermint 文档](https://docs.tendermint.com/)

