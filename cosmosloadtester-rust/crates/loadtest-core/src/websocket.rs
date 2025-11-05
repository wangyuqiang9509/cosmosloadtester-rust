use crate::config::BroadcastTxMethod;
use crate::error::{Error, Result};
use base64::Engine;
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::net::TcpStream;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};
use tracing::{debug, error, info, warn};

/// WebSocket 连接管理器
pub struct WebSocketConnection {
    #[allow(dead_code)]
    url: String,
    ws_stream: WebSocketStream<MaybeTlsStream<TcpStream>>,
    request_id: Arc<AtomicU64>,
}

/// JSON-RPC 请求
#[derive(Debug, Serialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: u64,
    method: String,
    params: serde_json::Value,
}

/// JSON-RPC 响应
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: u64,
    #[serde(default)]
    result: Option<serde_json::Value>,
    #[serde(default)]
    error: Option<JsonRpcError>,
}

/// JSON-RPC 错误
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct JsonRpcError {
    code: i64,
    message: String,
    #[serde(default)]
    data: Option<serde_json::Value>,
}

/// 广播交易响应
#[derive(Debug, Deserialize)]
pub struct BroadcastTxResponse {
    pub code: u32,
    pub data: String,
    pub log: String,
    pub hash: String,
}

impl WebSocketConnection {
    /// 连接到 Tendermint WebSocket 端点
    pub async fn connect(url: impl Into<String>) -> Result<Self> {
        let url = url.into();
        info!("正在连接到 WebSocket: {}", url);

        let (ws_stream, _) = connect_async(&url)
            .await
            .map_err(|e| Error::WebSocket(format!("连接失败: {}", e)))?;

        info!("成功连接到 WebSocket: {}", url);

        Ok(Self {
            url,
            ws_stream,
            request_id: Arc::new(AtomicU64::new(1)),
        })
    }

    /// 获取下一个请求 ID
    fn next_request_id(&self) -> u64 {
        self.request_id.fetch_add(1, Ordering::SeqCst)
    }

    /// 广播交易
    pub async fn broadcast_tx(
        &mut self,
        tx_bytes: &[u8],
        method: BroadcastTxMethod,
    ) -> Result<BroadcastTxResponse> {
        // 将交易编码为 base64
        let tx_base64 = base64::engine::general_purpose::STANDARD.encode(tx_bytes);

        // 构建 JSON-RPC 请求
        let method_name = match method {
            BroadcastTxMethod::Async => "broadcast_tx_async",
            BroadcastTxMethod::Sync => "broadcast_tx_sync",
            BroadcastTxMethod::Commit => "broadcast_tx_commit",
        };

        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: self.next_request_id(),
            method: method_name.to_string(),
            params: json!({
                "tx": tx_base64,
            }),
        };

        // 发送请求
        let request_json = serde_json::to_string(&request)
            .map_err(|e| Error::WebSocket(format!("序列化请求失败: {}", e)))?;

        debug!("发送 WebSocket 消息: {}", method_name);

        self.ws_stream
            .send(tokio_tungstenite::tungstenite::Message::Text(
                request_json,
            ))
            .await
            .map_err(|e| Error::WebSocket(format!("发送消息失败: {}", e)))?;

        // 接收响应
        let response_msg = self
            .ws_stream
            .next()
            .await
            .ok_or_else(|| Error::WebSocket("连接已关闭".to_string()))?
            .map_err(|e| Error::WebSocket(format!("接收消息失败: {}", e)))?;

        let response_text = response_msg
            .to_text()
            .map_err(|e| Error::WebSocket(format!("解析消息文本失败: {}", e)))?;

        debug!("收到 WebSocket 响应");

        // 解析 JSON-RPC 响应
        let response: JsonRpcResponse = serde_json::from_str(response_text)
            .map_err(|e| Error::WebSocket(format!("解析响应失败: {}", e)))?;

        // 检查错误
        if let Some(error) = response.error {
            return Err(Error::Rpc(format!(
                "RPC 错误 {}: {}",
                error.code, error.message
            )));
        }

        // 解析结果
        let result = response
            .result
            .ok_or_else(|| Error::WebSocket("响应中缺少结果".to_string()))?;

        let tx_response: BroadcastTxResponse = serde_json::from_value(result)
            .map_err(|e| Error::WebSocket(format!("解析交易响应失败: {}", e)))?;

        // 检查交易是否成功
        if tx_response.code != 0 {
            warn!(
                "交易失败 (code: {}): {}",
                tx_response.code, tx_response.log
            );
        }

        Ok(tx_response)
    }

    /// 关闭连接
    pub async fn close(mut self) -> Result<()> {
        info!("关闭 WebSocket 连接: {}", self.url);
        self.ws_stream
            .close(None)
            .await
            .map_err(|e| Error::WebSocket(format!("关闭连接失败: {}", e)))?;
        Ok(())
    }

    /// 获取连接的 URL
    pub fn url(&self) -> &str {
        &self.url
    }
}

/// WebSocket 连接池
pub struct WebSocketPool {
    #[allow(dead_code)]
    url: String,
    size: usize,
    connections: parking_lot::Mutex<Vec<WebSocketConnection>>,
}

impl WebSocketPool {
    /// 创建新的连接池
    pub async fn new(url: impl Into<String>, size: usize) -> Result<Self> {
        let url = url.into();
        let mut connections = Vec::with_capacity(size);

        info!("创建 WebSocket 连接池，大小: {}", size);

        for i in 0..size {
            match WebSocketConnection::connect(&url).await {
                Ok(conn) => {
                    connections.push(conn);
                    debug!("连接池中的连接 {}/{} 已建立", i + 1, size);
                }
                Err(e) => {
                    error!("创建连接 {}/{} 失败: {}", i + 1, size, e);
                    return Err(e);
                }
            }
        }

        Ok(Self {
            url,
            size,
            connections: parking_lot::Mutex::new(connections),
        })
    }

    /// 从池中获取连接
    pub fn acquire(&self) -> Option<WebSocketConnection> {
        self.connections.lock().pop()
    }

    /// 将连接归还到池中
    pub fn release(&self, conn: WebSocketConnection) {
        self.connections.lock().push(conn);
    }

    /// 获取池的大小
    pub fn size(&self) -> usize {
        self.size
    }

    /// 获取当前可用的连接数
    pub fn available(&self) -> usize {
        self.connections.lock().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // 需要实际的 Tendermint 节点
    async fn test_websocket_connection() {
        let url = "ws://localhost:26657/websocket";
        let result = WebSocketConnection::connect(url).await;
        assert!(result.is_ok());
    }
}

