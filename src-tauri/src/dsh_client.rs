use serde_json::Value;
use std::time::Duration;
use url::Url;

/// DSH 同步 RPC 响应包装（Typert Gateway 统一 envelope）
#[derive(Debug, serde::Deserialize)]
pub struct RpcResponse<T> {
    pub ok: bool,
    pub value: Option<T>,
    pub error: Option<RpcError>,
}

#[derive(Debug, serde::Deserialize)]
pub struct RpcError {
    pub code: String,
    pub message: String,
    pub details: serde_json::Value,
}

/// 封装对 WSL 中 DSH Web 后端的 HTTP/RPC 客户端。
///
/// 认证流程（必须与 DSH Web 一致）：
/// 1. 首次访问带 `?token=` 的完整 URL，DSH 下发 Session Cookie。
/// 2. `reqwest` 开启 `cookie_store`，自动保存并后续附带 Cookie。
/// 3. 之后所有 `/api/<namespace>/<method>` 请求即可通过认证。
pub struct DshClient {
    pub http: reqwest::Client,
    pub base_url: String,
    pub token: Option<String>,
    pub ws_url: Option<String>,
}

impl DshClient {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .cookie_store(true) // 关键：自动保存 DSH 的 Set-Cookie，后续请求自动带上
            .timeout(Duration::from_secs(30))
            .build()
            .expect("reqwest client build");
        Self {
            http,
            base_url: String::new(),
            token: None,
            ws_url: None,
        }
    }

    /// 从 DSH 启动 URL 连接并完成首次认证。
    /// 示例：http://localhost:3080/?token=abc123def456
    pub async fn connect(&mut self, url: &str) -> Result<(), String> {
        let parsed = Url::parse(url).map_err(|e| format!("无效 URL: {}", e))?;

        let scheme = parsed.scheme();
        let host = parsed.host_str().unwrap_or("localhost");
        let port = parsed.port().unwrap_or(if scheme == "https" { 443 } else { 80 });

        self.base_url = format!("{}://{}:{}", scheme, host, port);

        // 提取 token
        self.token = parsed
            .query_pairs()
            .find(|(k, _)| k == "token")
            .map(|(_, v)| v.to_string());

        // WebSocket 地址（后续流式对话可用）
        let ws_scheme = if scheme == "https" { "wss" } else { "ws" };
        self.ws_url = Some(format!("{}://{}:{}/api/remote.mux", ws_scheme, host, port));

        // 关键：先访问一次带 token 的首页，触发 DSH 写入 Session Cookie
        let auth_url = match &self.token {
            Some(token) => format!("{}/?token={}", self.base_url, token),
            None => self.base_url.clone(),
        };

        let resp = self
            .http
            .get(&auth_url)
            .send()
            .await
            .map_err(|e| format!("首次认证失败: {}", e))?;

        // DSH 认证成功通常返回 302/303 重定向到 ./，也可能返回 200
        if !resp.status().is_success() && !resp.status().is_redirection() {
            return Err(format!("认证异常状态: {}", resp.status()));
        }

        Ok(())
    }

    /// Typert 同步 RPC：POST /api/<namespace>/<method>  body: { "args": {...} }
    pub async fn rpc(&self, namespace: &str, method: &str, args: Value) -> Result<Value, String> {
        let url = format!("{}/api/{}/{}", self.base_url, namespace, method);
        let mut req = self.http.post(&url).json(&serde_json::json!({ "args": args }));

        // 查询参数 token 作为备用认证（部分 DSH 版本支持）
        if let Some(token) = &self.token {
            req = req.query(&[("token", token)]);
        }

        let resp = req.send().await.map_err(|e| e.to_string())?;
        let body: RpcResponse<Value> = resp.json().await.map_err(|e| e.to_string())?;

        if !body.ok {
            return Err(
                body.error
                    .map(|e| e.message)
                    .unwrap_or_else(|| "RPC 返回 ok=false".to_string()),
            );
        }
        Ok(body.value.unwrap_or(Value::Null))
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }
    pub fn ws_url(&self) -> Option<&str> {
        self.ws_url.as_deref()
    }
}
