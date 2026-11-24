use hyper::StatusCode;
use noct_web::test_helpers::{BodyExt, RouterExt, TestContext};

use crate::common::send_event;

mod common;

#[noct_macros::test]
async fn test_initial_state(context: &TestContext) {
    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    assert!(metrics.contains("average_srtt 0"));
}

#[noct_macros::test]
async fn test_updated_srtt(context: &TestContext) {
    send_event(67, &context.srtt_tx).await;

    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    assert!(metrics.contains("average_srtt 67"));
}

