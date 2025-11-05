// Cosmos 客户端库
//
// 提供 Cosmos SDK 交易生成功能

use anyhow::Result;
use base64::Engine;
use loadtest_core::client::{Client, ClientFactory};
use loadtest_core::config::Config;
use serde::{Deserialize, Serialize};
use tracing::{debug, info};

/// Cosmos 客户端配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CosmosClientConfig {
    /// 链 ID
    pub chain_id: String,
    /// 账户地址前缀
    pub address_prefix: String,
    /// Gas 限制
    pub gas_limit: u64,
    /// 手续费金额
    pub fee_amount: u64,
    /// 手续费代币名称
    pub fee_denom: String,
    /// 备注信息
    pub memo: String,
}

impl Default for CosmosClientConfig {
    fn default() -> Self {
        Self {
            chain_id: "aiw3chain-devnet".to_string(),
            address_prefix: "cosmos".to_string(),
            gas_limit: 200000,
            fee_amount: 5000,
            fee_denom: "stake".to_string(),
            memo: "Load test transaction".to_string(),
        }
    }
}

/// Cosmos 客户端工厂
pub struct CosmosClientFactory {
    config: CosmosClientConfig,
}

impl CosmosClientFactory {
    /// 创建新的 Cosmos 客户端工厂
    pub fn new(config: CosmosClientConfig) -> Self {
        info!("创建 Cosmos 客户端工厂: chain_id={}", config.chain_id);
        Self { config }
    }

    /// 使用默认配置创建
    pub fn with_defaults() -> Self {
        Self::new(CosmosClientConfig::default())
    }

    /// 为 aiw3chain 创建配置
    pub fn for_aiw3chain() -> Self {
        let config = CosmosClientConfig {
            chain_id: "aiw3chain-devnet".to_string(),
            address_prefix: "aiw3".to_string(),
            gas_limit: 200000,
            fee_amount: 5000,
            fee_denom: "uaiw3".to_string(),
            memo: "aiw3chain load test".to_string(),
        };
        Self::new(config)
    }
}

impl ClientFactory for CosmosClientFactory {
    fn validate_config(&self, _config: &Config) -> loadtest_core::error::Result<()> {
        // 验证 Cosmos 客户端配置
        if self.config.chain_id.is_empty() {
            return Err(loadtest_core::error::Error::Config(
                "链 ID 不能为空".to_string(),
            ));
        }
        Ok(())
    }

    fn new_client(&self, _config: &Config) -> loadtest_core::error::Result<Box<dyn Client>> {
        Ok(Box::new(CosmosClient::new(self.config.clone())))
    }
}

/// Cosmos 客户端
/// 
/// 负责生成 Cosmos SDK 交易
pub struct CosmosClient {
    config: CosmosClientConfig,
    sequence: u64,
}

impl CosmosClient {
    /// 创建新的 Cosmos 客户端
    pub fn new(config: CosmosClientConfig) -> Self {
        debug!("创建 Cosmos 客户端实例");
        Self { config, sequence: 0 }
    }

    /// 生成一个简单的测试交易数据
    /// 
    /// 注意：这是一个简化的实现，用于压测
    /// 生成的是模拟的交易数据，而不是真正的 Cosmos SDK 交易
    #[allow(dead_code)]
    fn generate_empty_tx(&mut self) -> Result<Vec<u8>> {
        // 序列号递增
        self.sequence += 1;

        // 生成一个包含基本信息的JSON格式测试数据
        // 这用于负载测试，不需要是完全有效的Cosmos交易
        let tx_data = serde_json::json!({
            "type": "cosmos-load-test",
            "sequence": self.sequence,
            "chain_id": &self.config.chain_id,
            "memo": &self.config.memo,
            "fee": {
                "amount": self.config.fee_amount.to_string(),
                "denom": &self.config.fee_denom,
                "gas": self.config.gas_limit,
            },
            "timestamp": chrono::Utc::now().timestamp(),
        });

        let tx_bytes = serde_json::to_vec(&tx_data)?;
        Ok(tx_bytes)
    }

    /// 生成包含自定义数据的交易
    /// 
    /// 这个方法生成一个包含任意数据的交易，用于压测
    fn generate_data_tx(&mut self, data: &[u8]) -> Result<Vec<u8>> {
        // 序列号递增
        self.sequence += 1;

        // 生成包含自定义数据的JSON格式测试数据
        // 这用于负载测试，不需要是完全有效的Cosmos交易
        let tx_data = serde_json::json!({
            "type": "cosmos-load-test",
            "sequence": self.sequence,
            "chain_id": &self.config.chain_id,
            "memo": &self.config.memo,
            "data": base64::engine::general_purpose::STANDARD.encode(data),
            "fee": {
                "amount": self.config.fee_amount.to_string(),
                "denom": &self.config.fee_denom,
                "gas": self.config.gas_limit,
            },
            "timestamp": chrono::Utc::now().timestamp(),
        });

        let tx_bytes = serde_json::to_vec(&tx_data)?;
        Ok(tx_bytes)
    }
}

impl Client for CosmosClient {
    fn generate_tx(&mut self) -> loadtest_core::error::Result<Vec<u8>> {
        // 生成一个简单的数据交易
        // 使用当前序列号作为数据内容
        let data = format!("tx-{}", self.sequence);
        
        self.generate_data_tx(data.as_bytes())
            .map_err(|e| loadtest_core::error::Error::Client(format!("生成交易失败: {}", e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosmos_client_factory() {
        let factory = CosmosClientFactory::with_defaults();
        let config = Config::default();
        
        assert!(factory.validate_config(&config).is_ok());
    }

    #[test]
    fn test_cosmos_client_generate_tx() {
        let mut client = CosmosClient::new(CosmosClientConfig::default());
        
        let result = client.generate_tx();
        assert!(result.is_ok());
        
        let tx_bytes = result.unwrap();
        assert!(!tx_bytes.is_empty());
    }

    #[test]
    fn test_aiw3chain_factory() {
        let factory = CosmosClientFactory::for_aiw3chain();
        assert_eq!(factory.config.chain_id, "aiw3chain-devnet");
        assert_eq!(factory.config.address_prefix, "aiw3");
        assert_eq!(factory.config.fee_denom, "uaiw3");
    }
}
