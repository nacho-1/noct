use std::{path::PathBuf, time::Duration};

use noct_models::{EventMsg, PressureInfo};
use tokio::{sync::{broadcast, mpsc::UnboundedSender}, task::JoinHandle};

pub fn collect_psi(
    path: PathBuf,
    sender: UnboundedSender<EventMsg<PressureInfo>>,
    mut shutdown: broadcast::Receiver<()>,
) -> JoinHandle<anyhow::Result<()>> {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(1));

        noct_macros::loop_select!(
            _ = ticker.tick() => {
                let contents = tokio::fs::read_to_string(&path).await?;
                let Some(psi) = PressureInfo::from_str(&contents) else {
                    continue;
                };
                if let Err(_) = sender.send(EventMsg::new(psi)) {
                    break;
                }
            }

            _ = shutdown.recv() => break,
        );

        Ok(())
    })
}
