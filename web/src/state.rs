use std::sync::Arc;

use anyhow::Ok;
use noct_models::{ConnectionCount, ConnectionRetrans, EventMsg, IpProto, MemStats, PacketEvent, PressureInfo};
use prometheus::{GaugeVec, IntCounterVec, IntGauge, IntGaugeVec, Opts, Registry, core::GenericGauge, proto::MetricFamily};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::EventReceivers;

/// The application's state that is available in [crate::controllers].
pub struct AppState {
    registry: Registry,
}

impl AppState {
    /// Gathers the collected metrics.
    pub fn gather_metrics(&self) -> Vec<MetricFamily> {
        self.registry.gather()
    }
}

/// The application's state as it is shared across the application,
/// e.g. in controllers and middlewares.
///
/// This is the [AppState] struct wrappend in an [std::sync::Arc].
pub type SharedAppState = Arc<AppState>;

/// Initializes the application state.
pub async fn init_app_state(
    receivers: EventReceivers,
) -> anyhow::Result<AppState> {
    let registry = Registry::new();

    let in_traffic =
        init_traffic_counter("incoming_traffic_count", "Total amount of incoming traffic")?;
    let out_traffic =
        init_traffic_counter("outgoing_traffic_count", "Total amount of outgoing traffic")?;
    let retransmissions =
        init_retrans_counter("retransmission_count", "Number of segments retransmitted")?;
    let average_srtt =
        IntGauge::new("average_srtt", "Average smooth RTT over all active connections")?;
    let active_conns =
        init_connections_gauge("active_connections", "Number of active connections")?;
    let cpu_psi_ratio =
        init_psi_ratio_gauge("cpu_psi_ratio", "CPU stall time ratio")?;
    let cpu_psi_total =
        init_psi_total_counter("cpu_psi_total", "CPU total stall time")?;
    let mem_psi_ratio =
        init_psi_ratio_gauge("mem_psi_ratio", "Memory stall time ratio")?;
    let mem_psi_total =
        init_psi_total_counter("mem_psi_total", "Memory total stall time")?;
    let io_psi_ratio =
        init_psi_ratio_gauge("io_psi_ratio", "IO stall time ratio")?;
    let io_psi_total =
        init_psi_total_counter("io_psi_total", "IO total stall time")?;
    let mem_total =
        GenericGauge::<prometheus::core::AtomicU64>::new("mem_use_total", "Total memory in use")?;
    let mem_reclaimable =
        GenericGauge::<prometheus::core::AtomicU64>::new("mem_reclaimable_total", "Total easily reclaimable memory")?;

    registry.register(Box::new(in_traffic.clone()))?;
    registry.register(Box::new(out_traffic.clone()))?;
    registry.register(Box::new(retransmissions.clone()))?;
    registry.register(Box::new(average_srtt.clone()))?;
    registry.register(Box::new(active_conns.clone()))?;
    registry.register(Box::new(cpu_psi_ratio.clone()))?;
    registry.register(Box::new(cpu_psi_total.clone()))?;
    registry.register(Box::new(mem_psi_ratio.clone()))?;
    registry.register(Box::new(mem_psi_total.clone()))?;
    registry.register(Box::new(io_psi_ratio.clone()))?;
    registry.register(Box::new(io_psi_total.clone()))?;
    registry.register(Box::new(mem_total.clone()))?;
    registry.register(Box::new(mem_reclaimable.clone()))?;

    tokio::spawn(read_traffic_events(receivers.ingress_events, in_traffic));
    tokio::spawn(read_traffic_events(receivers.egress_events, out_traffic));
    tokio::spawn(read_retrans_events(receivers.retrans_events, retransmissions));
    tokio::spawn(read_srtt(receivers.average_srtt, average_srtt));
    tokio::spawn(read_active_connections(receivers.connection_count, active_conns));
    tokio::spawn(read_psi(receivers.cpu_psi, cpu_psi_ratio, cpu_psi_total));
    tokio::spawn(read_psi(receivers.mem_psi, mem_psi_ratio, mem_psi_total));
    tokio::spawn(read_psi(receivers.io_psi, io_psi_ratio, io_psi_total));
    tokio::spawn(read_mem_stats(receivers.mem_stats, mem_total, mem_reclaimable));

    Ok(AppState { registry })
}

/// Updates the metric counters.
async fn read_traffic_events(
    mut rx: UnboundedReceiver<EventMsg<PacketEvent>>,
    counter: IntCounterVec,
) {
    while let Some(msg) = rx.recv().await {
        let protocol = msg.event.protocol.to_string();
        counter
            .with_label_values(&[&protocol])
            .inc_by(u64::from(msg.event.pkt_len));

        // Feature to be able to sync tests.
        // Basically wait till the counters are updated to perform checks.
        #[cfg(feature = "test-helpers")]
        if let Some(ack) = msg.ack {
            let _ = ack.send(());
        }
    }
}

/// Updates the retransmission counter.
async fn read_retrans_events(
    mut rx: UnboundedReceiver<EventMsg<ConnectionRetrans>>,
    counter: IntCounterVec,
) {
    while let Some(msg) = rx.recv().await {
        let addr_type = if msg.event.dst_addr.is_ipv4() {"IPv4"} else {"IPv6"};
        counter
            .with_label_values(&[addr_type])
            .inc_by(msg.event.segments as u64);

        // Same as read_traffic_events
        #[cfg(feature = "test-helpers")]
        if let Some(ack) = msg.ack {
            let _ = ack.send(());
        }
    }
}

/// Updates the average SRTT gauge.
async fn read_srtt(
    mut rx: UnboundedReceiver<EventMsg<u32>>,
    gauge: IntGauge,
) {
    while let Some(msg) = rx.recv().await {
        gauge.set(i64::from(msg.event));

        // Same as read_traffic_events
        #[cfg(feature = "test-helpers")]
        if let Some(ack) = msg.ack {
            let _ = ack.send(());
        }
    }
}

/// Updates the active connection gauge.
async fn read_active_connections(
    mut rx: UnboundedReceiver<EventMsg<ConnectionCount>>,
    gauge: IntGaugeVec,
) {
    while let Some(msg) = rx.recv().await {
        let addr_type = msg.event.addr_type.to_string();
        gauge
            .with_label_values(&[&addr_type])
            .set(i64::from(msg.event.count));

        // Same as read_traffic_events
        #[cfg(feature = "test-helpers")]
        if let Some(ack) = msg.ack {
            let _ = ack.send(());
        }
    }
}

/// Updates PSI metrics.
async fn read_psi(
    mut rx: UnboundedReceiver<EventMsg<PressureInfo>>,
    gauge: GaugeVec,
    counter: IntCounterVec,
) {
    let mut current = [0u64; 2];

    while let Some(msg) = rx.recv().await {
        for (i, (psi_type, psi)) in [("some", msg.event.some), ("full", msg.event.full)].into_iter().enumerate() {
            match psi.total.checked_sub(current[i]) {
                Some(diff) => {
                    counter
                        .with_label_values(&[psi_type])
                        .inc_by(diff);

                    current[i] = psi.total;
                }
                None => {
                    counter
                        .with_label_values(&[psi_type])
                        .reset();

                    current[i] = 0;
                }
            }

            for (window, value) in [
                ("10", psi.avg10),
                ("60", psi.avg60),
                ("300", psi.avg300)] {
                gauge
                    .with_label_values(&[psi_type, window])
                    .set(value);
            }
        }

        // Same as read_traffic_events
        #[cfg(feature = "test-helpers")]
        if let Some(ack) = msg.ack {
            let _ = ack.send(());
        }
    }
}

/// Updates memory stats metrics.
async fn read_mem_stats(
    mut rx: UnboundedReceiver<EventMsg<MemStats>>,
    mem_total: GenericGauge<prometheus::core::AtomicU64>,
    mem_reclaimable: GenericGauge<prometheus::core::AtomicU64>,
) {
    while let Some(msg) = rx.recv().await {
        mem_total.set(msg.event.current);
        mem_reclaimable.set(msg.event.reclaimable_memory());

        #[cfg(feature = "test-helpers")]
        if let Some(ack) = msg.ack {
            let _ = ack.send(());
        }
    }
}

/// Initializes a counter for traffic bytes.
///
/// Needed so that it already starts with the protocol values on 0,
/// otherwise it'll have no protocol values until they are increased,
/// and therefore the no metric.
fn init_traffic_counter(name: &str, help: &str) -> anyhow::Result<IntCounterVec> {
    let counter = IntCounterVec::new(Opts::new(name, help), &["protocol"])?;

    // TODO: implement better way to iterate through enum.
    for proto in [
        IpProto::TCP.to_string(),
        IpProto::UDP.to_string(),
        IpProto::Other.to_string(),
    ] {
        counter.with_label_values(&[proto]);
    }

    Ok(counter)
}

/// Initializes a counter for retransmitted segments.
fn init_retrans_counter(name: &str, help: &str) -> anyhow::Result<IntCounterVec> {
    let counter = IntCounterVec::new(Opts::new(name, help), &["addressing"])?;

    for addr_type in ["IPv4", "IPv6"] {
        counter.with_label_values(&[addr_type]);
    }

    Ok(counter)
}

/// Initializes a gauge for active connections.
fn init_connections_gauge(name: &str, help: &str) -> anyhow::Result<IntGaugeVec> {
    let gauge = IntGaugeVec::new(Opts::new(name, help), &["addressing"])?;

    for addr_type in ["IPv4", "IPv6"] {
        gauge.with_label_values(&[addr_type]);
    }

    Ok(gauge)
}

/// Initializes a gauge for PSI.
fn init_psi_ratio_gauge(name: &str, help: &str) -> anyhow::Result<GaugeVec> {
    let gauge = GaugeVec::new(Opts::new(name, help), &["type", "window"])?;

    for psi_type in ["some", "full"] {
        for window in ["10", "60", "300"] {
            gauge.with_label_values(&[psi_type, window]);
        }
    }

    Ok(gauge)
}

/// Initializes a counter for total stall time.
fn init_psi_total_counter(name: &str, help: &str) -> anyhow::Result<IntCounterVec> {
    let counter = IntCounterVec::new(Opts::new(name, help), &["type"])?;

    for psi_type in ["some", "full"] {
        counter.with_label_values(&[psi_type]);
    }

    Ok(counter)
}
