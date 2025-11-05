use crate::client::Client;
use crate::config::Config;
use crate::error::Result;
use crate::stats::{StatsCollector, TxStat};
use crate::websocket::WebSocketConnection;
use chrono::Utc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tokio::time::interval;
use tracing::{debug, error, info, warn};

/// 事务发送器
/// 
/// 负责以指定的速率发送交易到 Tendermint 节点
pub struct Transactor {
    /// 配置
    config: Config,
    /// 客户端（用于生成交易）
    client: Box<dyn Client>,
    /// WebSocket 连接
    ws_conn: WebSocketConnection,
    /// 统计收集器
    stats: Arc<StatsCollector>,
    /// 是否正在运行
    running: Arc<AtomicBool>,
    /// 已发送的交易数
    tx_count: Arc<AtomicU64>,
}

impl Transactor {
    /// 创建新的事务发送器
    pub fn new(
        config: Config,
        client: Box<dyn Client>,
        ws_conn: WebSocketConnection,
        stats: Arc<StatsCollector>,
    ) -> Self {
        Self {
            config,
            client,
            ws_conn,
            stats,
            running: Arc::new(AtomicBool::new(false)),
            tx_count: Arc::new(AtomicU64::new(0)),
        }
    }

    /// 开始发送交易
    pub async fn run(&mut self) -> Result<()> {
        self.running.store(true, Ordering::SeqCst);
        info!(
            "事务发送器启动: endpoint={}, rate={} tx/s",
            self.ws_conn.url(),
            self.config.rate
        );

        let start_time = std::time::Instant::now();
        let duration = self.config.time;
        let rate = self.config.rate;
        let send_period = self.config.send_period;
        let max_count = if self.config.count > 0 {
            Some(self.config.count as u64)
        } else {
            None
        };

        // 计算每个发送周期应该发送的交易数
        let txs_per_period = (rate as f64 * send_period.as_secs_f64()) as usize;
        let txs_per_period = txs_per_period.max(1);

        debug!(
            "每 {} 秒发送 {} 个交易",
            send_period.as_secs_f64(),
            txs_per_period
        );

        // 创建定时器
        let mut ticker = interval(send_period);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            // 检查是否应该停止
            if !self.running.load(Ordering::SeqCst) {
                info!("事务发送器收到停止信号");
                break;
            }

            // 检查是否超时
            if start_time.elapsed() >= duration {
                info!("事务发送器达到时间限制");
                break;
            }

            // 检查是否达到交易数量限制
            if let Some(max) = max_count {
                if self.tx_count.load(Ordering::SeqCst) >= max {
                    info!("事务发送器达到交易数量限制");
                    break;
                }
            }

            // 等待下一个发送周期
            ticker.tick().await;

            // 发送一批交易
            for _ in 0..txs_per_period {
                // 再次检查限制
                if let Some(max) = max_count {
                    if self.tx_count.load(Ordering::SeqCst) >= max {
                        break;
                    }
                }

                if let Err(e) = self.send_tx().await {
                    error!("发送交易失败: {}", e);
                }
            }
        }

        info!(
            "事务发送器完成: 共发送 {} 个交易",
            self.tx_count.load(Ordering::SeqCst)
        );
        Ok(())
    }

    /// 发送单个交易
    async fn send_tx(&mut self) -> Result<()> {
        // 生成交易
        let tx_bytes = self.client.generate_tx()?;

        // 确保交易大小符合要求
        let tx_bytes = if tx_bytes.len() < self.config.size {
            // 填充到指定大小
            let mut padded = tx_bytes;
            padded.resize(self.config.size, 0);
            padded
        } else {
            tx_bytes
        };

        let sent_at = Utc::now();

        // 广播交易
        let result = self
            .ws_conn
            .broadcast_tx(&tx_bytes, self.config.broadcast_tx_method)
            .await;

        let received_at = Utc::now();

        // 记录统计
        let stat = match result {
            Ok(response) => {
                let success = response.code == 0;
                if !success {
                    debug!("交易失败: code={}, log={}", response.code, response.log);
                }

                TxStat {
                    sent_at,
                    received_at,
                    size: tx_bytes.len(),
                    success,
                    error: if success {
                        None
                    } else {
                        Some(response.log)
                    },
                }
            }
            Err(e) => {
                warn!("广播交易出错: {}", e);
                TxStat {
                    sent_at,
                    received_at,
                    size: tx_bytes.len(),
                    success: false,
                    error: Some(e.to_string()),
                }
            }
        };

        self.stats.record_tx(stat);
        self.tx_count.fetch_add(1, Ordering::SeqCst);

        Ok(())
    }

    /// 停止发送交易
    pub fn stop(&self) {
        info!("停止事务发送器");
        self.running.store(false, Ordering::SeqCst);
    }

    /// 获取已发送的交易数
    pub fn tx_count(&self) -> u64 {
        self.tx_count.load(Ordering::SeqCst)
    }
}

/// 事务发送器管理器
/// 
/// 管理多个并发的事务发送器
pub struct TransactorManager {
    transactors: Vec<tokio::task::JoinHandle<Result<()>>>,
    running: Arc<AtomicBool>,
}

impl TransactorManager {
    /// 创建新的管理器
    pub fn new() -> Self {
        Self {
            transactors: Vec::new(),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// 添加事务发送器
    pub fn add_transactor(&mut self, mut transactor: Transactor) {
        let handle = tokio::spawn(async move {
            transactor.run().await
        });
        self.transactors.push(handle);
    }

    /// 启动所有事务发送器
    pub fn start(&self) {
        self.running.store(true, Ordering::SeqCst);
    }

    /// 停止所有事务发送器
    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    /// 等待所有事务发送器完成
    pub async fn wait(self) -> Result<()> {
        info!("等待所有事务发送器完成...");
        
        for handle in self.transactors {
            if let Err(e) = handle.await {
                error!("事务发送器任务失败: {}", e);
            }
        }

        info!("所有事务发送器已完成");
        Ok(())
    }
}

impl Default for TransactorManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Client;

    struct DummyClient;

    impl Client for DummyClient {
        fn generate_tx(&mut self) -> Result<Vec<u8>> {
            Ok(vec![1, 2, 3, 4, 5])
        }
    }

    #[tokio::test]
    #[ignore] // 需要实际的 Tendermint 节点
    async fn test_transactor() {
        let config = Config {
            client_factory: "dummy".to_string(),
            connections: 1,
            time: Duration::from_secs(5),
            send_period: Duration::from_secs(1),
            rate: 10,
            size: 250,
            count: 50,
            broadcast_tx_method: BroadcastTxMethod::Async,
            endpoints: vec!["ws://localhost:26657/websocket".to_string()],
            ..Default::default()
        };

        let client = Box::new(DummyClient);
        let ws_conn = WebSocketConnection::connect(&config.endpoints[0])
            .await
            .unwrap();
        let stats = Arc::new(StatsCollector::new());

        let mut transactor = Transactor::new(config, client, ws_conn, stats);
        transactor.run().await.unwrap();
    }
}

