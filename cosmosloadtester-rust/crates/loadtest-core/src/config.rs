use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// 广播交易的方法
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BroadcastTxMethod {
    /// 异步广播 - 不等待任何确认
    Async,
    /// 同步广播 - 等待 CheckTx 完成
    Sync,
    /// 提交广播 - 等待交易被包含在区块中
    Commit,
}

impl Default for BroadcastTxMethod {
    fn default() -> Self {
        Self::Sync
    }
}

impl std::fmt::Display for BroadcastTxMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Async => write!(f, "async"),
            Self::Sync => write!(f, "sync"),
            Self::Commit => write!(f, "commit"),
        }
    }
}

/// 端点选择方法
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EndpointSelectMethod {
    /// 仅使用提供的端点
    Supplied,
    /// 仅使用发现的端点（不包括提供的端点）
    Discovered,
    /// 使用提供的和发现的所有端点
    Any,
}

impl Default for EndpointSelectMethod {
    fn default() -> Self {
        Self::Supplied
    }
}

impl std::fmt::Display for EndpointSelectMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Supplied => write!(f, "supplied"),
            Self::Discovered => write!(f, "discovered"),
            Self::Any => write!(f, "any"),
        }
    }
}

/// 压测配置
/// 
/// 对应 Go 版本的 loadtest.Config
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// 客户端工厂的标识符，用于生成压测交易
    pub client_factory: String,

    /// 同时打开到每个端点的连接数
    pub connections: usize,

    /// 压测持续时间（秒）
    pub time: Duration,

    /// 发送交易批次的周期（秒）
    pub send_period: Duration,

    /// 每秒每个连接生成的交易数（TPS）
    pub rate: usize,

    /// 每个交易的大小（字节），必须大于 40
    pub size: usize,

    /// 发送的最大交易数，-1 表示无限制
    pub count: i64,

    /// 广播交易的方法
    pub broadcast_tx_method: BroadcastTxMethod,

    /// Tendermint WebSocket RPC 端点列表
    pub endpoints: Vec<String>,

    /// 端点选择方法
    pub endpoint_select_method: EndpointSelectMethod,

    /// 在等待工作线程连接之前，从指定端点爬取 P2P 网络时期望的最小对等节点数
    pub expect_peers: usize,

    /// 用于测试的最大端点数，0 表示无限制
    pub max_endpoints: usize,

    /// 开始压测前每个对等节点必须连接的最小对等节点数
    pub min_connectivity: usize,

    /// 如果 expect_peers > 0，等待所有必需对等节点连接的超时时间（秒）
    pub peer_connect_timeout: Duration,

    /// 存储压测聚合统计信息的文件路径（CSV 格式）
    pub stats_output_file: String,

    /// 是否捕获中断信号（用于优雅关闭）
    pub no_trap_interrupts: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            client_factory: String::new(),
            connections: 1,
            time: Duration::from_secs(60),
            send_period: Duration::from_secs(1),
            rate: 100,
            size: 250,
            count: -1,
            broadcast_tx_method: BroadcastTxMethod::default(),
            endpoints: Vec::new(),
            endpoint_select_method: EndpointSelectMethod::default(),
            expect_peers: 0,
            max_endpoints: 0,
            min_connectivity: 0,
            peer_connect_timeout: Duration::from_secs(180),
            stats_output_file: String::new(),
            no_trap_interrupts: false,
        }
    }
}

impl Config {
    /// 创建新的配置构建器
    pub fn builder() -> ConfigBuilder {
        ConfigBuilder::default()
    }

    /// 验证配置的有效性
    pub fn validate(&self) -> Result<()> {
        if self.client_factory.is_empty() {
            return Err(Error::Config("客户端工厂名称不能为空".to_string()));
        }

        if self.connections == 0 {
            return Err(Error::Config("连接数必须大于 0".to_string()));
        }

        if self.time.as_secs() == 0 && self.count <= 0 {
            return Err(Error::Config(
                "必须指定压测时间或交易数量".to_string(),
            ));
        }

        if self.size < 40 {
            return Err(Error::Config(
                "交易大小必须至少为 40 字节".to_string(),
            ));
        }

        if self.endpoints.is_empty() {
            return Err(Error::Config("必须至少指定一个端点".to_string()));
        }

        // 验证所有端点的 URL 格式
        for endpoint in &self.endpoints {
            url::Url::parse(endpoint).map_err(|e| {
                Error::Config(format!("无效的端点 URL '{}': {}", endpoint, e))
            })?;
        }

        Ok(())
    }
}

/// 配置构建器
#[derive(Debug, Default)]
pub struct ConfigBuilder {
    config: Config,
}

impl ConfigBuilder {
    pub fn client_factory(mut self, factory: impl Into<String>) -> Self {
        self.config.client_factory = factory.into();
        self
    }

    pub fn connections(mut self, connections: usize) -> Self {
        self.config.connections = connections;
        self
    }

    pub fn time(mut self, time: Duration) -> Self {
        self.config.time = time;
        self
    }

    pub fn send_period(mut self, send_period: Duration) -> Self {
        self.config.send_period = send_period;
        self
    }

    pub fn rate(mut self, rate: usize) -> Self {
        self.config.rate = rate;
        self
    }

    pub fn size(mut self, size: usize) -> Self {
        self.config.size = size;
        self
    }

    pub fn count(mut self, count: i64) -> Self {
        self.config.count = count;
        self
    }

    pub fn broadcast_tx_method(mut self, method: BroadcastTxMethod) -> Self {
        self.config.broadcast_tx_method = method;
        self
    }

    pub fn endpoints(mut self, endpoints: Vec<String>) -> Self {
        self.config.endpoints = endpoints;
        self
    }

    pub fn endpoint_select_method(mut self, method: EndpointSelectMethod) -> Self {
        self.config.endpoint_select_method = method;
        self
    }

    pub fn expect_peers(mut self, expect_peers: usize) -> Self {
        self.config.expect_peers = expect_peers;
        self
    }

    pub fn max_endpoints(mut self, max_endpoints: usize) -> Self {
        self.config.max_endpoints = max_endpoints;
        self
    }

    pub fn min_connectivity(mut self, min_connectivity: usize) -> Self {
        self.config.min_connectivity = min_connectivity;
        self
    }

    pub fn peer_connect_timeout(mut self, timeout: Duration) -> Self {
        self.config.peer_connect_timeout = timeout;
        self
    }

    pub fn stats_output_file(mut self, path: impl Into<String>) -> Self {
        self.config.stats_output_file = path.into();
        self
    }

    pub fn no_trap_interrupts(mut self, no_trap: bool) -> Self {
        self.config.no_trap_interrupts = no_trap;
        self
    }

    pub fn build(self) -> Result<Config> {
        self.config.validate()?;
        Ok(self.config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_validation() {
        let config = Config::builder()
            .client_factory("test-factory")
            .endpoints(vec!["ws://localhost:26657/websocket".to_string()])
            .build();

        assert!(config.is_ok());
    }

    #[test]
    fn test_config_validation_fails_without_factory() {
        let config = Config::builder()
            .endpoints(vec!["ws://localhost:26657/websocket".to_string()])
            .build();

        assert!(config.is_err());
    }

    #[test]
    fn test_config_validation_fails_without_endpoints() {
        let config = Config::builder().client_factory("test-factory").build();

        assert!(config.is_err());
    }
}

