use tokio::sync::mpsc::UnboundedReceiver;

use crate::{ConnectionCount, PacketEvent, PressureInfo};

/// Contains entities for distinguishing address families (v4 vs v6).
pub mod addr_type;
/// Contains entities for tracking number of active connections.
pub mod conn_count;
/// Contains entities for tracking retransmissions for connections.
pub mod conn_retrans;
/// Contains entities for tracking the smooth RTT of connections.
pub mod conn_srtt;
/// Contains entities for tracking connection events.
pub mod packet_event;
/// Contains entities for mapping pressure stall information (PSI).
pub mod pressure;
/// Contains entities for working with L4 protocols.
pub mod protocol;

/// Grouping of the event channels expected by the web server.
pub struct EventReceivers {
    pub ingress_events: UnboundedReceiver<PacketEvent>,
    pub egress_events: UnboundedReceiver<PacketEvent>,
    pub connection_count: UnboundedReceiver<ConnectionCount>,
    pub cpu_psi: UnboundedReceiver<PressureInfo>,
}
