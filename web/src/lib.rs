//! The noct-web crate contains the server implementation.

use noct_config::ServerConfig;
use noct_models::{
    ConnectionCount, ConnectionRetrans, EventMsg, MemStats, PacketEvent, PressureInfo,
};
use tokio::{
    net::TcpListener,
    sync::{broadcast, mpsc::UnboundedReceiver},
};

/// The application's controllers that implement request handlers.
pub mod controllers;
/// Contains the web server error type.
pub mod error;
/// Contains the application's route definitions.
pub mod routes;
/// Contains the application's state definitions and functionality.
pub mod state;

/// Grouping of the event channels expected by the web server.
pub struct EventReceivers {
    pub ingress_events: UnboundedReceiver<EventMsg<PacketEvent>>,
    pub egress_events: UnboundedReceiver<EventMsg<PacketEvent>>,
    pub retrans_events: UnboundedReceiver<EventMsg<ConnectionRetrans>>,
    pub average_srtt: UnboundedReceiver<EventMsg<u32>>,
    pub connection_count: UnboundedReceiver<EventMsg<ConnectionCount>>,
    pub cpu_psi: UnboundedReceiver<EventMsg<PressureInfo>>,
    pub mem_psi: UnboundedReceiver<EventMsg<PressureInfo>>,
    pub io_psi: UnboundedReceiver<EventMsg<PressureInfo>>,
    pub mem_stats: UnboundedReceiver<EventMsg<MemStats>>,
}

/// Runs the web server.
///
/// This function does all the work to initialize and run the web server:
///
/// 1. Initialize the application's state (see [state::init_app_state]).
/// 2. Initialize the application's routes (see [routes::init_routes]).
/// 3. Start listening for requests on the configured interface and port.
pub async fn run(
    config: ServerConfig,
    receivers: EventReceivers,
    mut shutdown: broadcast::Receiver<()>,
) -> anyhow::Result<()> {
    let app_state = state::init_app_state(receivers).await?;
    let app = routes::init_routes(app_state);

    let addr = config.addr();
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!("server listening on {}", &addr);

    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(async move {
            if let Err(e) = shutdown.recv().await {
                tracing::error!("server shutdown signal failed: {e}");
            }
            tracing::info!("shutting down server");
        })
        .await?;

    Ok(())
}

/// Helpers that simplify writing server tests.
#[cfg(feature = "test-helpers")]
pub mod test_helpers;
