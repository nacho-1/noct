use hyper::StatusCode;
use noct_models::{PressureInfo, PressureLine};
use noct_web::test_helpers::{BodyExt, RouterExt, TestContext};

use crate::common::send_event;

mod common;

#[noct_macros::test]
async fn test_initial_state(context: &TestContext) {
    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    assert!(metrics.contains("cpu_psi_ratio{type=\"some\",window=\"10\"} 0"));
    assert!(metrics.contains("cpu_psi_ratio{type=\"some\",window=\"60\"} 0"));
    assert!(metrics.contains("cpu_psi_ratio{type=\"some\",window=\"300\"} 0"));
    assert!(metrics.contains("cpu_psi_ratio{type=\"full\",window=\"10\"} 0"));
    assert!(metrics.contains("cpu_psi_ratio{type=\"full\",window=\"60\"} 0"));
    assert!(metrics.contains("cpu_psi_ratio{type=\"full\",window=\"300\"} 0"));
    assert!(metrics.contains("cpu_psi_total{type=\"some\"} 0"));
    assert!(metrics.contains("cpu_psi_total{type=\"full\"} 0"));
}

#[noct_macros::test]
async fn test_updated_values(context: &TestContext) {
    let event = PressureInfo {
        some: PressureLine {
            avg10: 2.1,
            avg60: 1.6,
            avg300: 0.9,
            total: 345921,
        },
        full: PressureLine {
            avg10: 1.8,
            avg60: 1.1,
            avg300: 0.5,
            total: 123693,
        },
    };
    send_event(event, &context.cpu_psi_tx).await;

    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    assert!(metrics.contains("cpu_psi_ratio{type=\"some\",window=\"10\"} 2.1"));
    assert!(metrics.contains("cpu_psi_ratio{type=\"some\",window=\"60\"} 1.6"));
    assert!(metrics.contains("cpu_psi_ratio{type=\"some\",window=\"300\"} 0.9"));
    assert!(metrics.contains("cpu_psi_ratio{type=\"full\",window=\"10\"} 1.8"));
    assert!(metrics.contains("cpu_psi_ratio{type=\"full\",window=\"60\"} 1.1"));
    assert!(metrics.contains("cpu_psi_ratio{type=\"full\",window=\"300\"} 0.5"));
    assert!(metrics.contains("cpu_psi_total{type=\"some\"} 345921"));
    assert!(metrics.contains("cpu_psi_total{type=\"full\"} 123693"));
}

#[noct_macros::test]
async fn test_total_reset(context: &TestContext) {
    let event = PressureInfo {
        some: PressureLine {
            avg10: 0.0,
            avg60: 0.0,
            avg300: 0.0,
            total: 345921,
        },
        full: PressureLine {
            avg10: 0.0,
            avg60: 0.0,
            avg300: 0.0,
            total: 123693,
        },
    };
    send_event(event, &context.cpu_psi_tx).await;
    // Updated PSI values have lower total.
    let event = PressureInfo {
        some: PressureLine {
            avg10: 0.0,
            avg60: 0.0,
            avg300: 0.0,
            total: 200,
        },
        full: PressureLine {
            avg10: 0.0,
            avg60: 0.0,
            avg300: 0.0,
            total: 100,
        },
    };
    send_event(event, &context.cpu_psi_tx).await;

    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    // Resets the counters but won't see the updated values until next event.
    assert!(metrics.contains("cpu_psi_total{type=\"some\"} 0"));
    assert!(metrics.contains("cpu_psi_total{type=\"full\"} 0"));

    // This event updates the counters.
    let event = PressureInfo {
        some: PressureLine {
            avg10: 0.0,
            avg60: 0.0,
            avg300: 0.0,
            total: 300,
        },
        full: PressureLine {
            avg10: 0.0,
            avg60: 0.0,
            avg300: 0.0,
            total: 150,
        },
    };
    send_event(event, &context.cpu_psi_tx).await;

    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    assert!(metrics.contains("cpu_psi_total{type=\"some\"} 300"));
    assert!(metrics.contains("cpu_psi_total{type=\"full\"} 150"));
}
