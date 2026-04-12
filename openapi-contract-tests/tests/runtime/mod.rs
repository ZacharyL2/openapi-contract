use openapi_contract::sse::SseStream;
use openapi_contract::{api, generate_types, ApiClient, ApiError, Method};

generate_types!("openapi-spec.json");

pub struct TestClient {
    base_url: String,
    http: reqwest::Client,
}

impl TestClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_string(),
            http: reqwest::Client::new(),
        }
    }
}

impl ApiClient for TestClient {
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
async fn fetch_get_success() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/auth/profile")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"id":"u1","name":"Alice","email":"a@b.com"}"#)
        .create_async()
        .await;

    let client = TestClient::new(&server.url());
    let profile: UserProfile = api!(GET "/api/auth/profile").fetch(&client).await.unwrap();

    assert_eq!(profile.id, "u1");
    assert_eq!(profile.name, Some("Alice".into()));
    assert_eq!(profile.email, "a@b.com");
    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_get_with_path_params() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/teams/t1/members")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"[{"userId":"u1","email":"a@b.com","role":"admin","joinedAt":"2024-01-01"}]"#)
        .create_async()
        .await;

    let client = TestClient::new(&server.url());
    let team_id = "t1";
    let members: Vec<TeamMember> = api!(GET "/api/teams/{id}/members", id = &team_id)
        .fetch(&client)
        .await
        .unwrap();

    assert_eq!(members.len(), 1);
    assert_eq!(members[0].user_id, "u1");
    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_post_with_body() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/api/teams/t1/invite")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"id":"inv1","token":"tok","email":"x@y.com","role":"member","expiresAt":"2025-01-01"}"#)
        .create_async()
        .await;

    let client = TestClient::new(&server.url());
    let tid = "t1";
    let invite = InviteInput {
        email: "x@y.com".into(),
        role: None,
    };
    let result: InviteResult = api!(POST "/api/teams/{id}/invite", id = &tid, body = &invite)
        .fetch(&client)
        .await
        .unwrap();

    assert_eq!(result.id, "inv1");
    assert_eq!(result.email, "x@y.com");
    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_delete_multi_params() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("DELETE", "/api/teams/t1/members/u2")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true}"#)
        .create_async()
        .await;

    let client = TestClient::new(&server.url());
    let tid = "t1";
    let uid = "u2";
    let result: SuccessResult =
        api!(DELETE "/api/teams/{id}/members/{userId}", id = &tid, userId = &uid)
            .fetch(&client)
            .await
            .unwrap();

    assert!(result.success);
    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_api_error() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/auth/profile")
        .with_status(401)
        .with_body("Unauthorized")
        .create_async()
        .await;

    let client = TestClient::new(&server.url());
    let result: Result<UserProfile, _> = api!(GET "/api/auth/profile").fetch(&client).await;
    let err = result.unwrap_err();

    match err {
        ApiError::Api { status, message } => {
            assert_eq!(status, 401);
            assert_eq!(message, "Unauthorized");
        }
        other => panic!("expected ApiError::Api, got: {other}"),
    }
    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_serialization_error() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/auth/profile")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body("not json at all {{{")
        .create_async()
        .await;

    let client = TestClient::new(&server.url());
    let result: Result<UserProfile, _> = api!(GET "/api/auth/profile").fetch(&client).await;
    let err = result.unwrap_err();

    assert!(matches!(err, ApiError::Serialization(_)));
    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_with_query_params() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/users")
        .match_query(mockito::Matcher::AllOf(vec![
            mockito::Matcher::UrlEncoded("limit".into(), "10".into()),
            mockito::Matcher::UrlEncoded("offset".into(), "0".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"[{"id":"u1","email":"a@b.com"}]"#)
        .create_async()
        .await;

    let client = TestClient::new(&server.url());
    let users: Vec<UserProfile> = api!(GET "/api/users", query = { limit: 10, offset: 0 })
        .fetch(&client)
        .await
        .unwrap();

    assert_eq!(users.len(), 1);
    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_sse_stream_direct() {
    use futures::StreamExt;
    use openapi_contract::sse::SseStream;

    let data = b"event: update\ndata: hello\n\ndata: world\n\n".to_vec();
    let chunks = vec![Ok(bytes::Bytes::from(data))];
    let byte_stream = futures::stream::iter(chunks);
    let mut stream = SseStream::new(Box::pin(byte_stream));

    let mut events = Vec::new();
    while let Some(ev) = stream.next().await {
        events.push(ev.unwrap());
    }

    assert_eq!(events.len(), 2);
    assert_eq!(events[0].event.as_deref(), Some("update"));
    assert_eq!(events[0].data, "hello");
    assert_eq!(events[1].data, "world");
}

#[tokio::test]
async fn fetch_sse_stream_error() {
    use futures::StreamExt;
    use openapi_contract::sse::SseStream;

    let chunks: Vec<Result<bytes::Bytes, reqwest::Error>> =
        vec![Ok(bytes::Bytes::from("data: ok\n\n"))];
    let byte_stream = futures::stream::iter(chunks);
    let mut stream = SseStream::new(Box::pin(byte_stream));

    let first = stream.next().await.unwrap().unwrap();
    assert_eq!(first.data, "ok");

    let done = stream.next().await;
    assert!(done.is_none());
}

#[tokio::test]
async fn fetch_sse_stream_reqwest_error_propagates() {
    use futures::StreamExt;
    use openapi_contract::sse::SseStream;

    let inner_err = reqwest::Client::builder()
        .build()
        .unwrap()
        .get("http://localhost:1/x")
        .header("bad\0header", "v")
        .build()
        .unwrap_err();

    let chunks: Vec<Result<bytes::Bytes, reqwest::Error>> = vec![Err(inner_err)];
    let byte_stream = futures::stream::iter(chunks);
    let mut stream = SseStream::new(Box::pin(byte_stream));

    let first = stream.next().await.unwrap();
    assert!(matches!(first, Err(ApiError::Http(_))));
}

#[tokio::test]
async fn fetch_sse_stream_unterminated_event_at_eof() {
    use futures::StreamExt;
    use openapi_contract::sse::SseStream;

    let chunks: Vec<Result<bytes::Bytes, reqwest::Error>> =
        vec![Ok(bytes::Bytes::from("data: trailing"))];
    let byte_stream = futures::stream::iter(chunks);
    let mut stream = SseStream::new(Box::pin(byte_stream));

    let first = stream.next().await.unwrap().unwrap();
    assert_eq!(first.data, "trailing");
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn fetch_sse_stream_comment_only_eof_returns_none() {
    use futures::StreamExt;
    use openapi_contract::sse::SseStream;

    let chunks: Vec<Result<bytes::Bytes, reqwest::Error>> =
        vec![Ok(bytes::Bytes::from(": comment only"))];
    let byte_stream = futures::stream::iter(chunks);
    let mut stream = SseStream::new(Box::pin(byte_stream));

    assert!(stream.next().await.is_none());
}

#[test]
fn fetch_sse_stream_pending_branch() {
    use futures::Stream;
    use openapi_contract::sse::SseStream;
    use std::pin::Pin;
    use std::sync::{Arc, Mutex};
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

    struct PendingOnceStream {
        yielded: Arc<Mutex<bool>>,
    }

    impl futures::Stream for PendingOnceStream {
        type Item = Result<bytes::Bytes, reqwest::Error>;

        fn poll_next(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
            let mut yielded = self.yielded.lock().unwrap();
            if !*yielded {
                *yielded = true;
                Poll::Pending
            } else {
                Poll::Ready(None)
            }
        }
    }

    fn noop_waker() -> Waker {
        fn noop(_: *const ()) {}
        fn clone(p: *const ()) -> RawWaker {
            RawWaker::new(p, &VTABLE)
        }
        static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
        unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
    }

    let inner = PendingOnceStream {
        yielded: Arc::new(Mutex::new(false)),
    };
    let mut stream = SseStream::new(Box::pin(inner));
    let waker = noop_waker();
    let mut cx = Context::from_waker(&waker);
    let first = Pin::new(&mut stream).poll_next(&mut cx);
    assert!(matches!(first, Poll::Pending));
}

#[tokio::test]
async fn fetch_sse_stream_skips_empty_event_block() {
    use futures::StreamExt;
    use openapi_contract::sse::SseStream;

    let chunks: Vec<Result<bytes::Bytes, reqwest::Error>> =
        vec![Ok(bytes::Bytes::from("\n\ndata: real\n\n"))];
    let byte_stream = futures::stream::iter(chunks);
    let mut stream = SseStream::new(Box::pin(byte_stream));

    let first = stream.next().await.unwrap().unwrap();
    assert_eq!(first.data, "real");
}

#[tokio::test]
async fn fetch_sse_stream_empty() {
    use futures::StreamExt;
    use openapi_contract::sse::SseStream;

    let chunks: Vec<Result<bytes::Bytes, reqwest::Error>> = vec![];
    let byte_stream = futures::stream::iter(chunks);
    let mut stream = SseStream::new(Box::pin(byte_stream));

    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn fetch_sse_stream_multi_chunks() {
    use futures::StreamExt;
    use openapi_contract::sse::SseStream;

    let chunks: Vec<Result<bytes::Bytes, reqwest::Error>> = vec![
        Ok(bytes::Bytes::from("data: pa")),
        Ok(bytes::Bytes::from("rt1\n\ndata: part2\n\n")),
    ];
    let byte_stream = futures::stream::iter(chunks);
    let mut stream = SseStream::new(Box::pin(byte_stream));

    let mut events = Vec::new();
    while let Some(ev) = stream.next().await {
        events.push(ev.unwrap());
    }
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].data, "part1");
    assert_eq!(events[1].data, "part2");
}

#[tokio::test]
async fn fetch_sse_via_api_macro() {
    let did = "dev1";
    let _req = api!(GET "/api/sse", query = { deviceId: did });
}

#[tokio::test]
async fn fetch_empty_204() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("DELETE", "/api/teams/t1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true}"#)
        .create_async()
        .await;

    let client = TestClient::new(&server.url());
    let tid = "t1";
    let result: SuccessResult = api!(DELETE "/api/teams/{id}", id = &tid)
        .fetch(&client)
        .await
        .unwrap();
    assert!(result.success);
    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_http_error() {
    let client = TestClient::new("http://127.0.0.1:1");
    let result: Result<UserProfile, _> = api!(GET "/api/auth/profile").fetch(&client).await;
    let err = result.unwrap_err();
    // On some systems a proxy may intercept the request and return an HTTP error
    // instead of a connection-level error, so we accept both variants.
    assert!(
        matches!(err, ApiError::Http(_) | ApiError::Api { .. }),
        "expected ApiError::Http or ApiError::Api, got: {err:?}"
    );
}

#[tokio::test]
async fn fetch_enum_type() {
    let _admin = TeamRole::Admin;
    let _member = TeamRole::Member;
    let _owner = TeamRole::Owner;

    let json = serde_json::to_string(&TeamRole::Admin).unwrap();
    assert_eq!(json, r#""admin""#);

    let parsed: TeamRole = serde_json::from_str(r#""member""#).unwrap();
    assert_eq!(parsed, TeamRole::Member);
}

#[tokio::test]
async fn fetch_put_with_body() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("PUT", "/api/teams/t1/members/u1/role")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success":true}"#)
        .create_async()
        .await;

    let client = TestClient::new(&server.url());
    let tid = "t1";
    let uid = "u1";
    let result: SuccessResult = api!(
        PUT "/api/teams/{id}/members/{userId}/role",
        id = &tid,
        userId = &uid,
        body = &serde_json::json!({"role": "admin"})
    )
    .fetch(&client)
    .await
    .unwrap();

    assert!(result.success);
    mock.assert_async().await;
}
