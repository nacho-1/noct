use hyper::StatusCode;
use noct_models::MemStats;
use noct_web::test_helpers::{BodyExt, RouterExt, TestContext};

use crate::common::send_event;

mod common;

#[noct_macros::test]
async fn test_initial_state(context: &TestContext) {
    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    assert!(metrics.contains("mem_use_total 0"));
    assert!(metrics.contains("mem_reclaimable_total 0"));
}

#[noct_macros::test]
async fn test_updated_stats(context: &TestContext) {
    let event = MemStats {
        current: 7901982720,
        inactive_file: 3048452096,
        slab_reclaimable: 73901944,
    };
    let total_reclaimable = event.reclaimable_memory();
    send_event(event, &context.mem_stats_tx).await;

    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    assert!(metrics.contains("mem_use_total 7901982720"));
    assert!(metrics.contains(&format!("mem_reclaimable_total {}", total_reclaimable)));
}

