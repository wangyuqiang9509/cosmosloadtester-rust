use crate::config::Config;
use crate::error::Result;
use std::sync::Arc;

/// 客户端 trait
/// 
/// 负责生成交易。每个连接到远程 Tendermint RPC 端点的连接都会创建一个客户端实例，
/// 每个客户端负责以线程安全的方式维护自己的状态。
/// 
/// 对应 Go 版本的 loadtest.Client
pub trait Client: Send + Sync {
    /// 生成交易
    /// 
    /// 必须返回构成 ABCI 应用交易的原始字节。
    /// 转换为 base64 将由压测包自动处理。
    /// 只有在想要完全失败整个压测操作时才返回错误。
    fn generate_tx(&mut self) -> Result<Vec<u8>>;
}

/// 客户端工厂 trait
/// 
/// 用于创建客户端实例。
/// 
/// 对应 Go 版本的 loadtest.ClientFactory
pub trait ClientFactory: Send + Sync {
    /// 验证配置是否与此客户端工厂兼容
    fn validate_config(&self, config: &Config) -> Result<()>;

    /// 创建新的客户端实例
    fn new_client(&self, config: &Config) -> Result<Box<dyn Client>>;
}

/// 客户端工厂注册表
/// 
/// 用于注册和查找客户端工厂
pub struct ClientFactoryRegistry {
    factories: parking_lot::RwLock<std::collections::HashMap<String, Arc<dyn ClientFactory>>>,
}

impl ClientFactoryRegistry {
    /// 创建新的注册表
    pub fn new() -> Self {
        Self {
            factories: parking_lot::RwLock::new(std::collections::HashMap::new()),
        }
    }

    /// 注册客户端工厂
    pub fn register(&self, name: impl Into<String>, factory: Arc<dyn ClientFactory>) {
        let name = name.into();
        tracing::info!("注册客户端工厂: {}", name);
        self.factories.write().insert(name, factory);
    }

    /// 获取客户端工厂
    pub fn get(&self, name: &str) -> Option<Arc<dyn ClientFactory>> {
        self.factories.read().get(name).cloned()
    }

    /// 列出所有已注册的工厂名称
    pub fn list(&self) -> Vec<String> {
        self.factories.read().keys().cloned().collect()
    }
}

impl Default for ClientFactoryRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 全局客户端工厂注册表
static GLOBAL_REGISTRY: once_cell::sync::Lazy<ClientFactoryRegistry> =
    once_cell::sync::Lazy::new(ClientFactoryRegistry::new);

/// 注册全局客户端工厂
pub fn register_client_factory(name: impl Into<String>, factory: Arc<dyn ClientFactory>) {
    GLOBAL_REGISTRY.register(name, factory);
}

/// 获取全局客户端工厂
pub fn get_client_factory(name: &str) -> Option<Arc<dyn ClientFactory>> {
    GLOBAL_REGISTRY.get(name)
}

/// 列出所有已注册的客户端工厂
pub fn list_client_factories() -> Vec<String> {
    GLOBAL_REGISTRY.list()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestClient;

    impl Client for TestClient {
        fn generate_tx(&mut self) -> Result<Vec<u8>> {
            Ok(vec![1, 2, 3, 4])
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

    #[test]
    fn test_client_factory_registry() {
        let registry = ClientFactoryRegistry::new();
        let factory = Arc::new(TestFactory);

        registry.register("test", factory.clone());

        let retrieved = registry.get("test");
        assert!(retrieved.is_some());

        let factories = registry.list();
        assert!(factories.contains(&"test".to_string()));
    }
}

