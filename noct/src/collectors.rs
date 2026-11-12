use std::{path::PathBuf, time::Duration};

use noct_models::{EventMsg, pressure::{self, PressureInfo}};
use tokio::{sync::{broadcast, mpsc::UnboundedSender}, task::JoinHandle};

pub fn collect_psi(
    path: PathBuf,
    sender: UnboundedSender<EventMsg<PressureInfo>>,
    mut shutdown: broadcast::Receiver<()>,
) -> JoinHandle<anyhow::Result<()>> {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(1));

        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    let contents = tokio::fs::read_to_string(&path).await?;
                    let Some(psi) = pressure::parse_pressure(&contents) else {
                        continue;
                    };
                    if let Err(_) = sender.send(EventMsg::new(psi)) {
                        return Ok(());
                    }
                }

                _ = shutdown.recv() => {
                    return Ok(());
                }
            }
        }
    })
}
