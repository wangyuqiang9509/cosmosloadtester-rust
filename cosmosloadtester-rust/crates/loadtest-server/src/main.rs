use clap::Parser;
use cosmos_client::CosmosClientFactory;
use loadtest_core::client::register_client_factory;
use loadtest_server::proto::loadtest_service_server::LoadtestServiceServer;
use loadtest_server::LoadtestServer;
use std::net::SocketAddr;
use std::sync::Arc;
use tonic::transport::Server;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Cosmos Loadtest 服务器
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 服务器监听端口
    #[arg(short, long, default_value = "8080")]
    port: u16,

    /// 日志级别 (trace, debug, info, warn, error)
    #[arg(short, long, default_value = "info")]
    log_level: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 解析命令行参数
    let args = Args::parse();

    // 初始化日志
    let log_level = args.log_level.parse().unwrap_or(tracing::Level::INFO);
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("loadtest_server={}", log_level).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Cosmos Loadtest 服务器启动中...");

    // 注册客户端工厂
    register_client_factories();

    // 创建 gRPC 服务
    let loadtest_service = LoadtestServer::new();

    // 配置服务器地址
    let addr: SocketAddr = format!("0.0.0.0:{}", args.port).parse()?;

    info!("服务器监听地址: http://{}", addr);
    info!("gRPC 服务地址: http://{}", addr);
    info!("gRPC-Web 服务地址: http://{}", addr);

    info!("服务器启动成功!");
    info!("访问 http://{} 查看服务状态", addr);

    // 启动 gRPC 服务器（带 gRPC-Web 支持）
    // 注意：CORS 可以通过反向代理（如 nginx）来配置
    Server::builder()
        .accept_http1(true) // 支持 HTTP/1.1 (gRPC-Web 需要)
        .add_service(tonic_web::enable(LoadtestServiceServer::new(loadtest_service)))
        .serve(addr)
        .await?;

    Ok(())
}

/// 注册所有客户端工厂
fn register_client_factories() {
    info!("注册客户端工厂...");

    // 注册 Cosmos 客户端工厂（用于 aiw3chain）
    let cosmos_factory = Arc::new(CosmosClientFactory::for_aiw3chain());
    register_client_factory("cosmos-client-factory", cosmos_factory.clone());
    register_client_factory("aiw3-client-factory", cosmos_factory);

    // 注册默认的 Cosmos 客户端工厂
    let default_factory = Arc::new(CosmosClientFactory::with_defaults());
    register_client_factory("default-cosmos-factory", default_factory);

    info!("客户端工厂注册完成");
    info!("可用的客户端工厂:");
    for factory_name in loadtest_core::client::list_client_factories() {
        info!("  - {}", factory_name);
    }
}

// 以下是保留的工具函数，可以在需要时添加 HTTP 端点使用
// 
// /// 健康检查处理器
// async fn health_check() -> &'static str {
//     "OK"
// }
//
// /// 根路径处理器
// async fn root_handler() -> String {
//     format!(
//         "Cosmos Loadtest Server\n\n\
//         可用的客户端工厂:\n{}\n\n\
//         gRPC 端点: 使用 gRPC 客户端连接\n\
//         gRPC-Web 端点: 使用浏览器或 gRPC-Web 客户端连接\n",
//         loadtest_core::client::list_client_factories()
//             .iter()
//             .map(|f| format!("  - {}", f))
//             .collect::<Vec<_>>()
//             .join("\n")
//     )
// }
