use crate::client::get_client_factory;
use crate::config::Config;
use crate::error::{Error, Result};
use crate::stats::{AggregateStats, StatsCollector};
use crate::transactor::{Transactor, TransactorManager};
use crate::websocket::WebSocketConnection;
use std::sync::Arc;
use tracing::{error, info};

/// 执行压力测试
/// 
/// 这是主要的入口函数，对应 Go 版本的 ExecuteStandaloneWithStats
pub async fn execute_loadtest(config: Config) -> Result<Vec<AggregateStats>> {
    info!("开始执行压力测试");
    info!("配置: {:?}", config);

    // 验证配置
    config.validate()?;

    // 获取客户端工厂
    let factory = get_client_factory(&config.client_factory).ok_or_else(|| {
        Error::Config(format!(
            "未找到客户端工厂: {}",
            config.client_factory
        ))
    })?;

    // 验证客户端工厂配置
    factory.validate_config(&config)?;

    // 创建统计收集器
    let stats = Arc::new(StatsCollector::new());

    // 创建事务发送器管理器
    let mut manager = TransactorManager::new();

    info!(
        "为每个端点创建 {} 个连接",
        config.connections
    );

    // 为每个端点创建多个连接
    for endpoint in &config.endpoints {
        info!("连接到端点: {}", endpoint);

        for conn_id in 0..config.connections {
            // 创建 WebSocket 连接
            let ws_conn = match WebSocketConnection::connect(endpoint).await {
                Ok(conn) => conn,
                Err(e) => {
                    error!(
                        "连接到端点 {} 的第 {} 个连接失败: {}",
                        endpoint,
                        conn_id + 1,
                        e
                    );
                    return Err(e);
                }
            };

            // 创建客户端
            let client = factory.new_client(&config)?;

            // 创建事务发送器
            let transactor = Transactor::new(
                config.clone(),
                client,
                ws_conn,
                stats.clone(),
            );

            manager.add_transactor(transactor);
        }
    }

    info!(
        "已创建 {} 个事务发送器",
        config.endpoints.len() * config.connections
    );

    // 启动所有事务发送器
    manager.start();

    // 等待所有事务发送器完成
    manager.wait().await?;

    info!("压力测试完成，正在收集统计信息...");

    // 收集统计信息
    let aggregate_stats = stats.aggregate()?;

    info!(
        "统计信息: 总交易数={}, 成功={}, 失败={}, 平均TPS={:.2}",
        aggregate_stats.total_txs,
        aggregate_stats.successful_txs,
        aggregate_stats.failed_txs,
        aggregate_stats.avg_tx_rate
    );

    // 如果指定了输出文件，导出 CSV
    if !config.stats_output_file.is_empty() {
        info!("导出统计信息到: {}", config.stats_output_file);
        stats.export_csv(&config.stats_output_file)?;
    }

    // 返回统计信息（包装在 Vec 中以匹配 Go 版本的接口）
    Ok(vec![aggregate_stats])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::{Client, ClientFactory};
    use crate::config::BroadcastTxMethod;
    use std::time::Duration;

    struct TestClient;

    impl Client for TestClient {
        fn generate_tx(&mut self) -> Result<Vec<u8>> {
            Ok(vec![1, 2, 3, 4, 5])
        }
    }

    struct TestFactory;

    impl ClientFactory for TestFactory {
        fn validate_config(&self, _config: &Config) -> Result<()> {
            Ok(())
        }

        fn new_client(&self, _config: &Config) -> Result<Box<dyn Client>> {
            Ok(Box::new(TestClient))
        }
    }

    #[tokio::test]
    #[ignore] // 需要实际的 Tendermint 节点
    async fn test_execute_loadtest() {
        // 注册测试工厂
        crate::client::register_client_factory("test", Arc::new(TestFactory));

        let config = Config {
            client_factory: "test".to_string(),
            connections: 2,
            time: Duration::from_secs(5),
            send_period: Duration::from_secs(1),
            rate: 10,
            size: 250,
            count: 50,
            broadcast_tx_method: BroadcastTxMethod::Async,
            endpoints: vec!["ws://localhost:26657/websocket".to_string()],
            ..Default::default()
        };

        let result = execute_loadtest(config).await;
        assert!(result.is_ok());

        let stats = result.unwrap();
        assert_eq!(stats.len(), 1);
        assert!(stats[0].total_txs > 0);
    }
}

