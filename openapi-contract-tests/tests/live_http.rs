//! Live HTTP integration tests — these hit a real public endpoint
//! (`https://httpbin.org`) to verify that the `api!` macro + `ApiRequest`
//! pipeline actually works end-to-end over the network, not just against
//! a mockito mock.
//!
//! All tests are `#[ignore]` by default so `cargo test` stays hermetic.
//! Run explicitly with:
//!
//!     cargo test -p openapi-contract-tests --test live_http -- --ignored
//!
//! A test failure here means either (a) the wire format this crate
//! produces drifted from HTTP reality, or (b) httpbin.org is down.
//! If it's (b), rerun later — do NOT "fix" by deleting the test.

use openapi_contract::sse::SseStream;
use openapi_contract::{api, generate_types, ApiClient, ApiError, Method};

generate_types!("openapi-spec.json");

struct HttpbinClient {
    base_url: String,
    http: reqwest::Client,
}

impl HttpbinClient {
    fn new() -> Self {
        Self {
            base_url: "https://httpbin.org".into(),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                .build()
                .expect("reqwest client"),
        }
    }
}

impl ApiClient for HttpbinClient {
    fn request(
        &self,
        method: Method,
        path: &str,
        query: Option<&str>,
        body: Option<String>,
    ) -> impl std::future::Future<Output = Result<reqwest::Response, ApiError>> + Send {
        let mut url = format!("{}{}", self.base_url, path);
        if let Some(qs) = query {
            url.push('?');
            url.push_str(qs);
        }
        let mut req = self.http.request(method.as_reqwest(), &url);
        if let Some(b) = body {
            req = req.header("content-type", "application/json").body(b);
        }
        async move { req.send().await.map_err(ApiError::from) }
    }

    fn request_stream(
        &self,
        method: Method,
        path: &str,
        query: Option<&str>,
    ) -> impl std::future::Future<Output = Result<SseStream, ApiError>> + Send {
        let mut url = format!("{}{}", self.base_url, path);
        if let Some(qs) = query {
            url.push('?');
            url.push_str(qs);
        }
        let req = self.http.request(method.as_reqwest(), &url);
        async move {
            let resp = req.send().await.map_err(ApiError::from)?;
            let stream = resp.bytes_stream();
            Ok(SseStream::new(Box::pin(stream)))
        }
    }
}

#[tokio::test]
#[ignore]
async fn live_get_with_query() {
    let client = HttpbinClient::new();
    let resp: HttpbinGetResponse = api!(GET "/get", query = { foo: "bar" })
        .fetch(&client)
        .await
        .expect("httpbin /get should respond 200");
    assert!(
        resp.url.contains("/get"),
        "echoed url should mention /get, got: {}",
        resp.url
    );
    assert!(
        resp.url.contains("foo=bar"),
        "echoed url should carry the query string we sent, got: {}",
        resp.url
    );
}

#[tokio::test]
#[ignore]
async fn live_post_with_body() {
    let client = HttpbinClient::new();
    let body = serde_json::json!({ "hello": "world", "n": 42 });
    let resp: HttpbinPostResponse = api!(POST "/post", body = &body)
        .fetch(&client)
        .await
        .expect("httpbin /post should respond 200");
    assert!(resp.url.ends_with("/post"), "url was: {}", resp.url);
}

#[tokio::test]
#[ignore]
async fn live_status_404_returns_api_error() {
    let client = HttpbinClient::new();
    let result: Result<serde_json::Value, _> = api!(GET "/status/{code}", code = &"404")
        .fetch(&client)
        .await;
    let err = result.expect_err("404 must surface as ApiError");
    match err {
        ApiError::Api { status, .. } => assert_eq!(status, 404),
        other => panic!("expected ApiError::Api(404), got: {other:?}"),
    }
}
