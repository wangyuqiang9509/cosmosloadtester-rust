use thiserror::Error;

/// 压测库的错误类型
#[derive(Error, Debug)]
pub enum Error {
    #[error("配置错误: {0}")]
    Config(String),

    #[error("WebSocket 错误: {0}")]
    WebSocket(String),

    #[error("RPC 错误: {0}")]
    Rpc(String),

    #[error("客户端错误: {0}")]
    Client(String),

    #[error("统计错误: {0}")]
    Stats(String),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON 错误: {0}")]
    Json(#[from] serde_json::Error),

    #[error("CSV 错误: {0}")]
    Csv(#[from] csv::Error),

    #[error("Tendermint RPC 错误: {0}")]
    TendermintRpc(#[from] tendermint_rpc::Error),

    #[error("URL 解析错误: {0}")]
    UrlParse(#[from] url::ParseError),

    #[error("其他错误: {0}")]
    Other(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

