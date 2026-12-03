use axum::{
    Router,
    body::{Body, Bytes},
    http::{HeaderName, Request},
    response::Response,
};
use hyper::{HeaderMap, Method};
use noct_models::{
    ConnectionCount, ConnectionRetrans, EventMsg, MemStats, PacketEvent, PressureInfo,
};
use tokio::sync::mpsc::{self, UnboundedSender};
use tower::ServiceExt;

use crate::{EventReceivers, routes, state};

/// A request that a test sends to the application.
///
/// The requests are constructed via the test context (see [TestContext]).
pub struct TestRequest {
    router: Router,
    uri: String,
    method: Method,
    headers: HeaderMap,
    body: Body,
}

impl TestRequest {
    fn new(router: Router, uri: &str) -> Self {
        Self {
            router,
            uri: String::from(uri),
            headers: HeaderMap::new(),
            body: Body::empty(),
            method: Method::GET,
        }
    }

    /// Sets the HTTP method for the request. See [axum::http::Method].
    #[allow(unused)]
    pub fn method(mut self, method: Method) -> Self {
        self.method = method;
        self
    }

    /// Adds an HTTP header to the request.
    ///
    /// Header names must be passed as [axum::http::HeaderName]
    /// while values can be passed as [&str].
    #[allow(unused)]
    pub fn header(mut self, name: HeaderName, value: &str) -> Self {
        self.headers.insert(name, value.parse().unwrap());
        self
    }

    /// Sets the body for the request.
    #[allow(unused)]
    pub fn body(mut self, body: Body) -> Self {
        self.body = body;
        self
    }

    /// Sends the request to the application under test.
    #[allow(unused)]
    pub async fn send(self) -> Response {
        let mut request_builder = Request::builder().uri(&self.uri);

        for (key, value) in &self.headers {
            request_builder = request_builder.header(key, value);
        }

        request_builder = request_builder.method(&self.method);

        let request = request_builder.body(self.body);

        self.router.oneshot(request.unwrap()).await.unwrap()
    }
}

/// Testing convenience for [axum::Router].
pub trait RouterExt {
    /// Creates a [TestRequest] pointed at the application under test.
    #[allow(unused)]
    fn request(&self, uri: &str) -> TestRequest;
}

impl RouterExt for Router {
    #[allow(unused)]
    fn request(&self, uri: &str) -> TestRequest {
        TestRequest::new(self.clone(), uri)
    }
}

/// Testing convenience for [axum::body::Body].
pub trait BodyExt {
    /// Returns the body as raw bytes.
    #[allow(unused, async_fn_in_trait)]
    async fn into_bytes(self) -> Bytes;

    /// Returns the body parsed as JSON.
    #[allow(unused, async_fn_in_trait)]
    async fn into_json<T>(self) -> T
    where
        T: serde::de::DeserializeOwned;
}

impl BodyExt for Body {
    #[allow(unused)]
    async fn into_bytes(self) -> Bytes {
        // Don't care about the size limit in tests.
        axum::body::to_bytes(self, usize::MAX)
            .await
            .expect("failed to read response body")
    }

    #[allow(unused)]
    async fn into_json<T>(self) -> T
    where
        T: serde::de::DeserializeOwned,
    {
        let body = self.into_bytes().await;
        serde_json::from_slice::<T>(&body).expect("failed to deserialize JSON body")
    }
}

/// Provides context information for application tests.
///
/// A [TestContext] is passed as an argument to tests marked with the [noct_macros::test] attribute
/// macro. It is used to access the application under test.
pub struct TestContext {
    /// The application that is being tested.
    pub app: Router,
    /// Channel for sending ingress stats.
    pub ingress_stats_tx: UnboundedSender<EventMsg<PacketEvent>>,
    /// Channel for sending egress stats.
    pub egress_stats_tx: UnboundedSender<EventMsg<PacketEvent>>,
    /// Channel for sending retransmission events.
    pub retrans_tx: UnboundedSender<EventMsg<ConnectionRetrans>>,
    /// Channel for sending updates to average SRTT.
    pub srtt_tx: UnboundedSender<EventMsg<u32>>,
    /// Channel for sending updates to the connection counter.
    pub conn_count_tx: UnboundedSender<EventMsg<ConnectionCount>>,
    /// Channel for sending CPU PSI info.
    pub cpu_psi_tx: UnboundedSender<EventMsg<PressureInfo>>,
    /// Channel for sending memory PSI info.
    pub mem_psi_tx: UnboundedSender<EventMsg<PressureInfo>>,
    /// Channel for sending IO PSI info.
    pub io_psi_tx: UnboundedSender<EventMsg<PressureInfo>>,
    /// Channel for sending memory info.
    pub mem_stats_tx: UnboundedSender<EventMsg<MemStats>>,
}

/// Sets up a test and returns a [TestContext].
///
/// This function initializes a new instance of the application.
///
/// This function is not invoked directly but used inside of the [noct_macros::test] attribute
/// macro. The test context is automatically passed to test cases marked with that macro.
pub async fn setup() -> TestContext {
    let (ingress_stats_tx, ingress_stats_rx) = mpsc::unbounded_channel();
    let (egress_stats_tx, egress_stats_rx) = mpsc::unbounded_channel();
    let (retrans_tx, retrans_rx) = mpsc::unbounded_channel();
    let (srtt_tx, srtt_rx) = mpsc::unbounded_channel();
    let (conn_count_tx, conn_count_rx) = mpsc::unbounded_channel();
    let (cpu_psi_tx, cpu_psi_rx) = mpsc::unbounded_channel();
    let (mem_psi_tx, mem_psi_rx) = mpsc::unbounded_channel();
    let (io_psi_tx, io_psi_rx) = mpsc::unbounded_channel();
    let (mem_stats_tx, mem_stats_rx) = mpsc::unbounded_channel();
    let receivers = EventReceivers {
        ingress_events: ingress_stats_rx,
        egress_events: egress_stats_rx,
        retrans_events: retrans_rx,
        average_srtt: srtt_rx,
        connection_count: conn_count_rx,
        cpu_psi: cpu_psi_rx,
        mem_psi: mem_psi_rx,
        io_psi: io_psi_rx,
        mem_stats: mem_stats_rx,
    };

    let app_state = state::init_app_state(receivers)
        .await
        .expect("must initialize app state");

    let app = routes::init_routes(app_state);

    TestContext {
        app,
        ingress_stats_tx,
        egress_stats_tx,
        retrans_tx,
        srtt_tx,
        conn_count_tx,
        cpu_psi_tx,
        mem_psi_tx,
        io_psi_tx,
        mem_stats_tx,
    }
}
