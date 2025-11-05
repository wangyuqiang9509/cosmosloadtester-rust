use crate::proto::loadtest_service_server::LoadtestService;
use crate::proto::{RunLoadtestRequest, RunLoadtestResponse, PerSecond, Percentile, Ranking};
use loadtest_core::config::{BroadcastTxMethod, Config, EndpointSelectMethod};
use loadtest_core::executor::execute_loadtest;
use std::time::Duration;
use tonic::{Request, Response, Status};
use tracing::{error, info};

/// Loadtest gRPC 服务器实现
#[derive(Debug, Default)]
pub struct LoadtestServer {}

impl LoadtestServer {
    pub fn new() -> Self {
        Self {}
    }
}

#[tonic::async_trait]
impl LoadtestService for LoadtestServer {
    async fn run_loadtest(
        &self,
        request: Request<RunLoadtestRequest>,
    ) -> Result<Response<RunLoadtestResponse>, Status> {
        let req = request.into_inner();
        info!("收到压测请求: client_factory={}", req.client_factory);

        // 转换 protobuf 请求为内部配置
        let config = match convert_request_to_config(req) {
            Ok(cfg) => cfg,
            Err(e) => {
                error!("配置转换失败: {}", e);
                return Err(Status::invalid_argument(format!("无效的配置: {}", e)));
            }
        };

        // 执行压测
        info!("开始执行压测...");
        let stats_list = match execute_loadtest(config).await {
            Ok(stats) => stats,
            Err(e) => {
                error!("执行压测失败: {}", e);
                return Err(Status::internal(format!("压测执行失败: {}", e)));
            }
        };

        // 转换统计结果为 protobuf 响应
        if stats_list.is_empty() {
            return Err(Status::internal("未生成统计信息"));
        }

        let stats = &stats_list[0];
        let response = convert_stats_to_response(stats);

        info!(
            "压测完成: total_txs={}, avg_tx_rate={:.2}",
            response.total_txs, response.avg_txs_per_second
        );

        Ok(Response::new(response))
    }
}

/// 将 protobuf 请求转换为内部配置
fn convert_request_to_config(req: RunLoadtestRequest) -> Result<Config, String> {
    // 转换广播方法
    let broadcast_tx_method = match req.broadcast_tx_method {
        1 => BroadcastTxMethod::Sync,
        2 => BroadcastTxMethod::Async,
        3 => BroadcastTxMethod::Commit,
        _ => BroadcastTxMethod::Sync,
    };

    // 转换端点选择方法
    let endpoint_select_method = match req.endpoint_select_method {
        1 => EndpointSelectMethod::Supplied,
        2 => EndpointSelectMethod::Discovered,
        3 => EndpointSelectMethod::Any,
        _ => EndpointSelectMethod::Supplied,
    };

    // 转换 Duration
    let duration = req
        .duration
        .map(|d| Duration::from_secs(d.seconds as u64))
        .unwrap_or(Duration::from_secs(60));

    let send_period = req
        .send_period
        .map(|d| Duration::from_secs(d.seconds as u64))
        .unwrap_or(Duration::from_secs(1));

    let peer_connect_timeout = req
        .peer_connect_timeout
        .map(|d| Duration::from_secs(d.seconds as u64))
        .unwrap_or(Duration::from_secs(180));

    // 创建配置
    let config = Config {
        client_factory: req.client_factory,
        connections: req.connection_count as usize,
        time: duration,
        send_period,
        rate: req.transactions_per_second as usize,
        size: req.transaction_size_bytes as usize,
        count: req.transaction_count as i64,
        broadcast_tx_method,
        endpoints: req.endpoints,
        endpoint_select_method,
        expect_peers: req.expect_peers_count as usize,
        max_endpoints: req.max_endpoint_count as usize,
        min_connectivity: req.min_peer_connectivity_count as usize,
        peer_connect_timeout,
        stats_output_file: req.stats_output_file_path,
        no_trap_interrupts: false,
    };

    Ok(config)
}

/// 将统计结果转换为 protobuf 响应
fn convert_stats_to_response(stats: &loadtest_core::stats::AggregateStats) -> RunLoadtestResponse {
    // 转换每秒统计
    let per_sec: Vec<PerSecond> = stats
        .per_second
        .iter()
        .map(|ps| PerSecond {
            sec: ps.sec as i64,
            qps: ps.qps,
            bytes_sent: ps.bytes_sent,
            latency_rankings: ps.latency_rankings.as_ref().map(convert_ranking),
            bytes_rankings: ps.bytes_rankings.as_ref().map(convert_ranking),
        })
        .collect();

    RunLoadtestResponse {
        total_txs: stats.total_txs as i64,
        total_time: Some(prost_types::Duration {
            seconds: stats.total_time.as_secs() as i64,
            nanos: stats.total_time.subsec_nanos() as i32,
        }),
        total_bytes: stats.total_bytes as i64,
        avg_txs_per_second: stats.avg_tx_rate,
        avg_bytes_per_second: stats.avg_data_rate,
        per_sec,
    }
}

/// 转换排名统计
fn convert_ranking(ranking: &loadtest_core::stats::Ranking) -> Ranking {
    Ranking {
        p50: ranking.p50.as_ref().map(convert_percentile),
        p75: ranking.p75.as_ref().map(convert_percentile),
        p90: ranking.p90.as_ref().map(convert_percentile),
        p95: ranking.p95.as_ref().map(convert_percentile),
        p99: ranking.p99.as_ref().map(convert_percentile),
    }
}

/// 转换百分位
fn convert_percentile(percentile: &loadtest_core::stats::Percentile) -> Percentile {
    Percentile {
        start_offset: Some(prost_types::Duration {
            seconds: percentile.start_offset.as_secs() as i64,
            nanos: percentile.start_offset.subsec_nanos() as i32,
        }),
        latency: percentile.latency.map(|d| prost_types::Duration {
            seconds: d.as_secs() as i64,
            nanos: d.subsec_nanos() as i32,
        }),
        bytes_sent: percentile.bytes_sent.map(|b| b as i64).unwrap_or(0),
        at_str: percentile.at_str.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_request_to_config() {
        let req = RunLoadtestRequest {
            client_factory: "test".to_string(),
            connection_count: 2,
            duration: Some(prost_types::Duration {
                seconds: 60,
                nanos: 0,
            }),
            send_period: Some(prost_types::Duration {
                seconds: 1,
                nanos: 0,
            }),
            transactions_per_second: 100,
            transaction_size_bytes: 250,
            transaction_count: 1000,
            broadcast_tx_method: 1,
            endpoints: vec!["ws://localhost:26657/websocket".to_string()],
            endpoint_select_method: 1,
            expect_peers_count: 0,
            max_endpoint_count: 0,
            min_peer_connectivity_count: 0,
            peer_connect_timeout: Some(prost_types::Duration {
                seconds: 180,
                nanos: 0,
            }),
            stats_output_file_path: String::new(),
        };

        let config = convert_request_to_config(req).unwrap();
        assert_eq!(config.client_factory, "test");
        assert_eq!(config.connections, 2);
        assert_eq!(config.rate, 100);
    }
}

