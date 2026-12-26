//! 手动启动的本机只读 MCP。客户端退出、登出或换号时撤销本轮授权。

mod tools;

use std::net::Ipv4Addr;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use serde_json::json;
use subtle::ConstantTimeEq;
use tokio::net::TcpListener;
use tokio::sync::{Mutex, Semaphore};
use tokio_util::sync::CancellationToken;

use crate::error::TiebaError;
use crate::http::ApiClient;
use crate::session::Session;

#[derive(serde::Deserialize, specta::Type, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum McpConfigPart {
    Url,
    Authorization,
    Claude,
    Codex,
    Json,
}

/// 预览与实际复制共用模板，预览只含占位符。
#[derive(serde::Serialize, specta::Type)]
pub struct McpConnection {
    pub url: String,
    pub claude: String,
    pub codex: String,
    pub json: String,
}

fn render(part: McpConfigPart, url: &str, auth: &str) -> String {
    match part {
        McpConfigPart::Url => url.to_owned(),
        McpConfigPart::Authorization => auth.to_owned(),
        McpConfigPart::Claude => format!(
            r#"claude mcp add --transport http --scope user unitieba {url} --header "Authorization: {auth}""#
        ),
        McpConfigPart::Codex => format!(
            "[mcp_servers.unitieba]\nurl = \"{url}\"\nhttp_headers = {{ Authorization = \"{auth}\" }}"
        ),
        McpConfigPart::Json => format!(
            "{:#}",
            json!({
                "mcpServers": {
                    "unitieba": {
                        "type": "http",
                        "url": url,
                        "headers": { "Authorization": auth }
                    }
                }
            })
        ),
    }
}

#[derive(Default)]
pub(crate) struct Service(Mutex<Option<Running>>);

struct Running {
    endpoint: String,
    authorization: Arc<str>,
    shutdown: CancellationToken,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

fn check_login(session: &Session, uid: i64) -> Result<(), TiebaError> {
    if uid > 0
        && session.user.as_ref().is_some_and(|user| user.uid == uid)
        && session.creds.is_some()
    {
        Ok(())
    } else {
        Err(TiebaError::Unauthorized)
    }
}

impl Service {
    pub async fn connection(
        &self,
        session: &Session,
        uid: i64,
    ) -> Result<Option<McpConnection>, TiebaError> {
        check_login(session, uid)?;
        let current = self.0.lock().await;
        Ok(current
            .as_ref()
            .filter(|s| !s.shutdown.is_cancelled())
            .map(|server| {
                let preview = |part| render(part, &server.endpoint, "Bearer ••••••••");
                McpConnection {
                    url: server.endpoint.clone(),
                    claude: preview(McpConfigPart::Claude),
                    codex: preview(McpConfigPart::Codex),
                    json: preview(McpConfigPart::Json),
                }
            }))
    }

    pub async fn stop(&self) {
        self.0.lock().await.take();
    }

    pub async fn start(
        &self,
        client: &ApiClient,
        session: &Session,
        uid: i64,
    ) -> Result<(), TiebaError> {
        check_login(session, uid)?;
        let mut current = self.0.lock().await;
        if current
            .as_ref()
            .is_some_and(|server| !server.shutdown.is_cancelled())
        {
            return Ok(());
        }
        *current = Some(Running::bind(client.clone()).await.map_err(|_| {
            TiebaError::InvalidInput("无法启动本机 MCP 服务，请检查本机网络权限".into())
        })?);
        Ok(())
    }

    pub async fn config(
        &self,
        session: &Session,
        uid: i64,
        part: McpConfigPart,
    ) -> Result<String, TiebaError> {
        check_login(session, uid)?;
        let current = self.0.lock().await;
        let server = current
            .as_ref()
            .filter(|s| !s.shutdown.is_cancelled())
            .ok_or_else(|| TiebaError::InvalidInput("请先开启只读 MCP 服务".into()))?;
        Ok(render(part, &server.endpoint, &server.authorization))
    }
}

impl Running {
    async fn bind(client: ApiClient) -> std::io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let address = listener.local_addr()?;
        let shutdown = CancellationToken::new();
        let secret = URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>());
        let authorization: Arc<str> = format!("Bearer {secret}").into();
        let guard = Access {
            host: address.to_string(),
            authorization: authorization.clone(),
            shutdown: shutdown.clone(),
            permits: Semaphore::new(4),
        };
        let config = StreamableHttpServerConfig::default()
            .with_legacy_session_mode(false)
            .with_json_response(true)
            .with_max_request_body_bytes(16 * 1024)
            .with_cancellation_token(shutdown.clone());
        let reader = tools::Reader::new(client);
        let service: StreamableHttpService<_, LocalSessionManager> =
            StreamableHttpService::new(move || Ok(reader.clone()), Default::default(), config);
        let router = Router::new()
            .route_service("/mcp", service)
            .layer(middleware::from_fn_with_state(Arc::new(guard), authorize));
        let stop = shutdown.clone();
        tokio::spawn(async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(stop.clone().cancelled_owned())
                .await;
            stop.cancel();
        });
        Ok(Self {
            endpoint: format!("http://{address}/mcp"),
            authorization,
            shutdown,
        })
    }
}

struct Access {
    host: String,
    authorization: Arc<str>,
    shutdown: CancellationToken,
    permits: Semaphore,
}

async fn authorize(
    axum::extract::State(access): axum::extract::State<Arc<Access>>,
    request: Request,
    next: Next,
) -> Response {
    // 仅面向本机原生客户端，拒绝网页、其他 Host 和携带查询参数的请求。
    let headers = request.headers();
    if headers.contains_key(header::ORIGIN)
        || headers
            .get(header::HOST)
            .is_none_or(|host| host.as_bytes() != access.host.as_bytes())
        || request.uri().query().is_some()
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if !headers
        .get(header::AUTHORIZATION)
        .is_some_and(|value| bool::from(value.as_bytes().ct_eq(access.authorization.as_bytes())))
    {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Ok(_permit) = access.permits.try_acquire() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    tokio::select! {
        biased;
        _ = access.shutdown.cancelled() => StatusCode::SERVICE_UNAVAILABLE.into_response(),
        response = tokio::time::timeout(std::time::Duration::from_secs(20), next.run(request)) =>
            response.unwrap_or_else(|_| StatusCode::GATEWAY_TIMEOUT.into_response()),
    }
}

#[cfg(test)]
mod tests;
