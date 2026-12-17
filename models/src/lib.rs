//! The noct-models crate contains the different entities
//! to manipulate data within the application.

/// Contains the entities for mapping the different events and data
/// used throughout the application.
mod structures;
/// Contains utilities for working with the different models of the app.
mod utils;

pub use structures::{
    addr_type::AddrType,
    conn_count::ConnectionCount,
    conn_retrans::ConnectionRetrans,
    mem_stats::MemStats,
    packet_event::PacketEvent,
    pressure::{PressureInfo, PressureLine},
    protocol::IpProto,
};
pub use utils::event_msg::EventMsg;
