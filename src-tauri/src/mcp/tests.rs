use super::*;
use crate::session::{SelfInfo, test_support::fake_creds};
use reqwest::{Client, RequestBuilder};
use serde_json::Value;

fn login() -> Session {
    Session {
        creds: Some(fake_creds()),
        user: Some(SelfInfo {
            uid: 7,
            ..Default::default()
        }),
        ..Default::default()
    }
}

async fn start() -> (Service, String, String) {
    let service = Service::default();
    let session = login();
    service
        .start(&ApiClient::new().unwrap(), &session, 7)
        .await
        .unwrap();
    let config = service
        .config(&session, 7, McpConfigPart::Json)
        .await
        .unwrap();
    assert!(!config.contains(session.bduss().unwrap()));
    let config: Value = serde_json::from_str(&config).unwrap();
    let endpoint = &config["mcpServers"]["unitieba"];
    let url = endpoint["url"].as_str().unwrap().to_owned();
    let auth = endpoint["headers"]["Authorization"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(url.starts_with("http://127.0.0.1:") && url.ends_with("/mcp"));
    assert!(auth.starts_with("Bearer ") && auth.len() > 40);
    (service, url, auth)
}

#[tokio::test]
async fn preview_is_masked_and_copied_formats_share_the_live_endpoint() {
    let (service, url, authorization) = start().await;
    let session = login();
    let view = service.connection(&session, 7).await.unwrap().unwrap();
    assert_eq!(view.url, url);
    let serialized = serde_json::to_string(&view).unwrap();
    assert!(!serialized.contains(&authorization));
    assert!(!serialized.contains(session.bduss().unwrap()));
    assert!(service.connection(&session, 8).await.is_err());
    for (part, preview) in [
        (McpConfigPart::Claude, view.claude),
        (McpConfigPart::Codex, view.codex),
        (McpConfigPart::Json, view.json),
    ] {
        let value = service.config(&session, 7, part).await.unwrap();
        assert!(value.contains(&url) && value.contains(&authorization));
        assert!(value.replace(&authorization, "Bearer ••••••••") == preview);
    }
    assert!(
        service
            .config(&session, 7, McpConfigPart::Authorization)
            .await
            .unwrap()
            == authorization
    );
    assert_eq!(
        service
            .config(&session, 7, McpConfigPart::Url)
            .await
            .unwrap(),
        url
    );
}

fn request(client: &Client, url: &str, method: &str, params: Value) -> RequestBuilder {
    client
        .post(url)
        .header("accept", "application/json, text/event-stream")
        .json(&json!({"jsonrpc":"2.0", "id":1, "method":method, "params":params}))
}

#[tokio::test]
async fn off_by_default_and_requires_current_verified_account() {
    let service = Service::default();
    let client = ApiClient::new().unwrap();
    assert!(service.connection(&login(), 7).await.unwrap().is_none());
    for session in [
        Session::default(),
        Session {
            user: None,
            ..login()
        },
        Session {
            creds: None,
            ..login()
        },
        Session {
            user: Some(SelfInfo {
                uid: 8,
                ..Default::default()
            }),
            ..login()
        },
    ] {
        assert!(matches!(
            service.start(&client, &session, 7).await,
            Err(TiebaError::Unauthorized)
        ));
        assert!(
            service
                .config(&session, 7, McpConfigPart::Json)
                .await
                .is_err()
        );
    }
    assert!(service.connection(&login(), 7).await.unwrap().is_none());
    assert!(
        service
            .config(&login(), 7, McpConfigPart::Json)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn rejects_web_requests_and_revokes_previous_config() {
    let (service, url, auth) = start().await;
    let client = Client::builder().no_proxy().build().unwrap();
    let list = || request(&client, &url, "tools/list", json!({}));
    assert_eq!(
        list().send().await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        list().bearer_auth("invalid").send().await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    for (header, value) in [("origin", "https://example.com"), ("host", "example.com")] {
        let res = list()
            .header("authorization", &auth)
            .header(header, value)
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }
    service.stop().await;
    assert!(service.connection(&login(), 7).await.unwrap().is_none());
    assert!(
        service
            .config(&login(), 7, McpConfigPart::Json)
            .await
            .is_err()
    );
    if let Ok(res) = list().header("authorization", &auth).send().await {
        assert!(!res.status().is_success());
    }
    service
        .start(&ApiClient::new().unwrap(), &login(), 7)
        .await
        .unwrap();
    let config: Value = serde_json::from_str(
        &service
            .config(&login(), 7, McpConfigPart::Json)
            .await
            .unwrap(),
    )
    .unwrap();
    let new_url = config["mcpServers"]["unitieba"]["url"].as_str().unwrap();
    let res = request(&client, new_url, "tools/list", json!({}))
        .header("authorization", &auth)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn real_http_handshake_and_read_only_allowlist() {
    let (_service, url, auth) = start().await;
    let client = Client::builder().no_proxy().build().unwrap();
    let rpc = |method: &str, params| {
        let request = request(&client, &url, method, params).header("authorization", &auth);
        async move {
            let response = request.send().await.unwrap();
            assert!(response.status().is_success(), "{}", response.status());
            response.json::<Value>().await.unwrap()
        }
    };
    let init = rpc(
        "initialize",
        json!({
            "protocolVersion":"2025-11-25","capabilities":{},
            "clientInfo":{"name":"unitieba-test","version":"1"}
        }),
    )
    .await;
    assert_eq!(init["result"]["serverInfo"]["name"], "UniTieba");
    let result = rpc("tools/list", json!({})).await;
    let tools = result["result"]["tools"].as_array().unwrap();
    let mut names: Vec<_> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    names.sort();
    assert_eq!(names, ["get_comments", "get_posts", "search_threads"]);
    assert!(
        tools
            .iter()
            .all(|t| t["annotations"]["readOnlyHint"] == true)
    );
    for (name, args) in [
        ("search_threads", json!({"keyword":"  "})),
        ("get_posts", json!({"tid":"-1"})),
        ("get_posts", json!({"tid":"1", "page":10001})),
        ("get_comments", json!({"tid":"1","pid":"0"})),
        ("agree", json!({})),
        ("reply", json!({})),
        ("create_thread", json!({})),
    ] {
        let response = rpc("tools/call", json!({"name":name,"arguments":args})).await;
        assert!(
            response["result"]["isError"] == true || response.get("error").is_some(),
            "{name}"
        );
    }
}
