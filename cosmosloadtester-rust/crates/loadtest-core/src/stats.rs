use crate::error::Result;
use chrono::{DateTime, Utc};
use hdrhistogram::Histogram;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

/// 单个交易的统计信息
#[derive(Debug, Clone)]
pub struct TxStat {
    /// 发送时间
    pub sent_at: DateTime<Utc>,
    /// 接收响应时间
    pub received_at: DateTime<Utc>,
    /// 交易大小（字节）
    pub size: usize,
    /// 是否成功
    pub success: bool,
    /// 错误信息（如果失败）
    pub error: Option<String>,
}

impl TxStat {
    /// 计算延迟（毫秒）
    pub fn latency_ms(&self) -> i64 {
        (self.received_at - self.sent_at).num_milliseconds()
    }

    /// 计算延迟（Duration）
    pub fn latency(&self) -> Duration {
        let millis = self.latency_ms();
        Duration::from_millis(millis.max(0) as u64)
    }
}

/// 百分位数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Percentile {
    /// 相对于开始时间的偏移
    pub start_offset: Duration,
    /// 延迟（如果是延迟百分位）
    pub latency: Option<Duration>,
    /// 发送的字节数（如果是字节百分位）
    pub bytes_sent: Option<u64>,
    /// 人类可读的值字符串
    pub at_str: String,
}

/// 排名统计（包含各个百分位）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ranking {
    pub p50: Option<Percentile>,
    pub p75: Option<Percentile>,
    pub p90: Option<Percentile>,
    pub p95: Option<Percentile>,
    pub p99: Option<Percentile>,
}

/// 每秒统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerSecondStats {
    /// 秒数（从 0 开始）
    pub sec: u64,
    /// 每秒查询数（QPS）
    pub qps: f64,
    /// 发送的字节数
    pub bytes_sent: f64,
    /// 延迟排名
    pub latency_rankings: Option<Ranking>,
    /// 字节排名
    pub bytes_rankings: Option<Ranking>,
}

/// 聚合统计信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregateStats {
    /// 总交易数
    pub total_txs: u64,
    /// 总时间
    pub total_time: Duration,
    /// 总字节数
    pub total_bytes: u64,
    /// 平均 TPS
    pub avg_tx_rate: f64,
    /// 平均数据速率（字节/秒）
    pub avg_data_rate: f64,
    /// 成功的交易数
    pub successful_txs: u64,
    /// 失败的交易数
    pub failed_txs: u64,
    /// 每秒统计
    pub per_second: Vec<PerSecondStats>,
}

/// 统计收集器
pub struct StatsCollector {
    /// 开始时间
    start_time: DateTime<Utc>,
    /// 所有交易统计
    tx_stats: Arc<Mutex<Vec<TxStat>>>,
    /// 延迟直方图（微秒）
    latency_histogram: Arc<Mutex<Histogram<u64>>>,
}

impl StatsCollector {
    /// 创建新的统计收集器
    pub fn new() -> Self {
        Self {
            start_time: Utc::now(),
            tx_stats: Arc::new(Mutex::new(Vec::new())),
            // 创建直方图，范围 1us 到 60s，精度 3 位有效数字
            latency_histogram: Arc::new(Mutex::new(
                Histogram::<u64>::new_with_bounds(1, 60_000_000, 3)
                    .expect("创建直方图失败"),
            )),
        }
    }

    /// 记录交易统计
    pub fn record_tx(&self, stat: TxStat) {
        // 记录延迟到直方图
        let latency_us = stat.latency().as_micros() as u64;
        if let Err(e) = self.latency_histogram.lock().record(latency_us) {
            tracing::warn!("记录延迟到直方图失败: {}", e);
        }

        // 保存完整的统计信息
        self.tx_stats.lock().push(stat);
    }

    /// 计算聚合统计
    pub fn aggregate(&self) -> Result<AggregateStats> {
        let tx_stats = self.tx_stats.lock();
        let total_txs = tx_stats.len() as u64;

        if total_txs == 0 {
            return Ok(AggregateStats {
                total_txs: 0,
                total_time: Duration::from_secs(0),
                total_bytes: 0,
                avg_tx_rate: 0.0,
                avg_data_rate: 0.0,
                successful_txs: 0,
                failed_txs: 0,
                per_second: Vec::new(),
            });
        }

        // 计算总时间
        let end_time = tx_stats
            .iter()
            .map(|s| s.received_at)
            .max()
            .unwrap_or(Utc::now());
        let total_time_secs = (end_time - self.start_time).num_milliseconds() as f64 / 1000.0;
        let total_time = Duration::from_secs_f64(total_time_secs.max(0.001));

        // 计算总字节数
        let total_bytes: u64 = tx_stats.iter().map(|s| s.size as u64).sum();

        // 计算成功和失败的交易数
        let successful_txs = tx_stats.iter().filter(|s| s.success).count() as u64;
        let failed_txs = total_txs - successful_txs;

        // 计算平均速率
        let avg_tx_rate = total_txs as f64 / total_time_secs;
        let avg_data_rate = total_bytes as f64 / total_time_secs;

        // 计算每秒统计
        let per_second = self.calculate_per_second_stats(&tx_stats)?;

        Ok(AggregateStats {
            total_txs,
            total_time,
            total_bytes,
            avg_tx_rate,
            avg_data_rate,
            successful_txs,
            failed_txs,
            per_second,
        })
    }

    /// 计算每秒统计
    fn calculate_per_second_stats(&self, tx_stats: &[TxStat]) -> Result<Vec<PerSecondStats>> {
        if tx_stats.is_empty() {
            return Ok(Vec::new());
        }

        // 按秒分组
        let mut by_second: HashMap<u64, Vec<&TxStat>> = HashMap::new();

        for stat in tx_stats {
            let sec = ((stat.sent_at - self.start_time).num_milliseconds() / 1000) as u64;
            by_second.entry(sec).or_insert_with(Vec::new).push(stat);
        }

        // 计算每秒的统计
        let mut per_second: Vec<PerSecondStats> = by_second
            .into_iter()
            .map(|(sec, stats)| {
                let qps = stats.len() as f64;
                let bytes_sent: u64 = stats.iter().map(|s| s.size as u64).sum();

                // 计算延迟百分位
                let mut latencies: Vec<i64> = stats.iter().map(|s| s.latency_ms()).collect();
                latencies.sort_unstable();

                let latency_rankings = if !latencies.is_empty() {
                    Some(Ranking {
                        p50: Self::calculate_percentile(&latencies, 0.50, sec, true),
                        p75: Self::calculate_percentile(&latencies, 0.75, sec, true),
                        p90: Self::calculate_percentile(&latencies, 0.90, sec, true),
                        p95: Self::calculate_percentile(&latencies, 0.95, sec, true),
                        p99: Self::calculate_percentile(&latencies, 0.99, sec, true),
                    })
                } else {
                    None
                };

                // 计算字节百分位
                let mut sizes: Vec<u64> = stats.iter().map(|s| s.size as u64).collect();
                sizes.sort_unstable();

                let bytes_rankings = if !sizes.is_empty() {
                    Some(Ranking {
                        p50: Self::calculate_size_percentile(&sizes, 0.50, sec),
                        p75: Self::calculate_size_percentile(&sizes, 0.75, sec),
                        p90: Self::calculate_size_percentile(&sizes, 0.90, sec),
                        p95: Self::calculate_size_percentile(&sizes, 0.95, sec),
                        p99: Self::calculate_size_percentile(&sizes, 0.99, sec),
                    })
                } else {
                    None
                };

                PerSecondStats {
                    sec,
                    qps,
                    bytes_sent: bytes_sent as f64,
                    latency_rankings,
                    bytes_rankings,
                }
            })
            .collect();

        per_second.sort_by_key(|s| s.sec);
        Ok(per_second)
    }

    /// 计算延迟百分位
    fn calculate_percentile(
        sorted_latencies: &[i64],
        percentile: f64,
        sec: u64,
        is_latency: bool,
    ) -> Option<Percentile> {
        if sorted_latencies.is_empty() {
            return None;
        }

        let index = ((sorted_latencies.len() as f64 - 1.0) * percentile) as usize;
        let value = sorted_latencies[index];

        Some(Percentile {
            start_offset: Duration::from_secs(sec),
            latency: if is_latency {
                Some(Duration::from_millis(value.max(0) as u64))
            } else {
                None
            },
            bytes_sent: None,
            at_str: format!("{}ms @ {}s", value, sec),
        })
    }

    /// 计算大小百分位
    fn calculate_size_percentile(sorted_sizes: &[u64], percentile: f64, sec: u64) -> Option<Percentile> {
        if sorted_sizes.is_empty() {
            return None;
        }

        let index = ((sorted_sizes.len() as f64 - 1.0) * percentile) as usize;
        let value = sorted_sizes[index];

        Some(Percentile {
            start_offset: Duration::from_secs(sec),
            latency: None,
            bytes_sent: Some(value),
            at_str: format!("{} bytes @ {}s", value, sec),
        })
    }

    /// 导出为 CSV
    pub fn export_csv(&self, path: &str) -> Result<()> {
        let stats = self.aggregate()?;
        let mut writer = csv::Writer::from_path(path)?;

        // 写入表头
        writer.write_record(&["metric", "value"])?;

        // 写入聚合统计
        writer.write_record(&["total_time", &format!("{:.2}", stats.total_time.as_secs_f64())])?;
        writer.write_record(&["total_txs", &stats.total_txs.to_string()])?;
        writer.write_record(&["total_bytes", &stats.total_bytes.to_string()])?;
        writer.write_record(&["avg_tx_rate", &format!("{:.2}", stats.avg_tx_rate)])?;
        writer.write_record(&["avg_data_rate", &format!("{:.2}", stats.avg_data_rate)])?;
        writer.write_record(&["successful_txs", &stats.successful_txs.to_string()])?;
        writer.write_record(&["failed_txs", &stats.failed_txs.to_string()])?;

        writer.flush()?;
        Ok(())
    }
}

impl Default for StatsCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stats_collector() {
        let collector = StatsCollector::new();

        let stat = TxStat {
            sent_at: Utc::now(),
            received_at: Utc::now() + chrono::Duration::milliseconds(100),
            size: 250,
            success: true,
            error: None,
        };

        collector.record_tx(stat);

        let aggregate = collector.aggregate().unwrap();
        assert_eq!(aggregate.total_txs, 1);
        assert_eq!(aggregate.total_bytes, 250);
        assert_eq!(aggregate.successful_txs, 1);
        assert_eq!(aggregate.failed_txs, 0);
    }
}

