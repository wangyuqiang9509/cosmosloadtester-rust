#!/bin/bash
# aiw3chain 测试脚本

set -e

echo "========================================="
echo "aiw3chain 压力测试脚本"
echo "========================================="
echo ""

# 检查服务器是否运行
if ! curl -s http://localhost:8080/health > /dev/null 2>&1; then
    echo "错误: 服务器未运行"
    echo "请先启动服务器: cargo run --bin loadtest-server -- --port 8080"
    exit 1
fi

echo "✓ 服务器运行正常"
echo ""

# 测试 1: 基础连接测试
echo "测试 1: 基础连接测试 (5 连接, 10 TPS, 10 秒)"
echo "-------------------------------------------"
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
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest 2>&1 | head -20

echo ""
echo "✓ 测试 1 完成"
echo ""
sleep 2

# 测试 2: 中等负载测试
echo "测试 2: 中等负载测试 (10 连接, 50 TPS, 30 秒)"
echo "-------------------------------------------"
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 10,
  "duration": {"seconds": 30},
  "send_period": {"seconds": 1},
  "transactions_per_second": 50,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 1,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"],
  "endpoint_select_method": 1,
  "stats_output_file_path": "/tmp/aiw3chain-test2.csv"
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest 2>&1 | head -20

echo ""
echo "✓ 测试 2 完成"
echo "  统计文件: /tmp/aiw3chain-test2.csv"
echo ""
sleep 2

# 测试 3: 异步广播测试
echo "测试 3: 异步广播测试 (10 连接, 100 TPS, 30 秒)"
echo "-------------------------------------------"
grpcurl -plaintext -d '{
  "client_factory": "aiw3-client-factory",
  "connection_count": 10,
  "duration": {"seconds": 30},
  "send_period": {"seconds": 1},
  "transactions_per_second": 100,
  "transaction_size_bytes": 250,
  "transaction_count": -1,
  "broadcast_tx_method": 2,
  "endpoints": ["wss://devnet-rpc3.aiw3.io/websocket"],
  "endpoint_select_method": 1,
  "stats_output_file_path": "/tmp/aiw3chain-test3.csv"
}' localhost:8080 orijtech.cosmosloadtester.v1.LoadtestService/RunLoadtest 2>&1 | head -20

echo ""
echo "✓ 测试 3 完成"
echo "  统计文件: /tmp/aiw3chain-test3.csv"
echo ""

echo "========================================="
echo "所有测试完成!"
echo "========================================="
echo ""
echo "统计文件位置:"
echo "  - /tmp/aiw3chain-test2.csv"
echo "  - /tmp/aiw3chain-test3.csv"
echo ""
echo "查看统计文件:"
echo "  cat /tmp/aiw3chain-test2.csv"
echo ""

