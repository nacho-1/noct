use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    str::FromStr,
};

use hyper::StatusCode;
use noct_models::ConnectionRetrans;
use noct_web::test_helpers::{BodyExt, RouterExt, TestContext};

use crate::common::send_event;

mod common;

#[noct_macros::test]
async fn test_initial_state(context: &TestContext) {
    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    assert!(metrics.contains("retransmission_count{addressing=\"IPv4\"} 0"));
    assert!(metrics.contains("retransmission_count{addressing=\"IPv6\"} 0"));
}

#[noct_macros::test]
async fn test_ip4_retransmission(context: &TestContext) {
    let event = ConnectionRetrans {
        src_addr: IpAddr::V4(Ipv4Addr::from_octets([192, 168, 1, 1])),
        dst_addr: IpAddr::V4(Ipv4Addr::from_octets([192, 168, 2, 1])),
        src_port: 1992,
        dst_port: 3624,
        segments: 2,
    };

    send_event(event, &context.retrans_tx).await;

    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    assert!(metrics.contains("retransmission_count{addressing=\"IPv4\"} 2"));
    assert!(metrics.contains("retransmission_count{addressing=\"IPv6\"} 0"));
}

#[noct_macros::test]
async fn test_ip6_retransmission(context: &TestContext) {
    let event = ConnectionRetrans {
        src_addr: IpAddr::V6(Ipv6Addr::from_str("2001:db8::1").unwrap()),
        dst_addr: IpAddr::V6(Ipv6Addr::from_str("2001:db8::2").unwrap()),
        src_port: 1992,
        dst_port: 3624,
        segments: 3,
    };

    send_event(event, &context.retrans_tx).await;

    let response = context.app.request("/metrics").send().await;

    assert_eq!(response.status(), StatusCode::OK);

    let metrics = response.into_body().into_bytes().await;
    let metrics = String::from_utf8(metrics.to_vec()).unwrap();

    assert!(metrics.contains("retransmission_count{addressing=\"IPv4\"} 0"));
    assert!(metrics.contains("retransmission_count{addressing=\"IPv6\"} 3"));
}
