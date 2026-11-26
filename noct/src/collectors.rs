use std::{path::PathBuf, time::Duration};

use noct_models::{EventMsg, MemStats, PressureInfo};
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

pub fn collect_mem_stats(
    path: PathBuf,
    sender: UnboundedSender<EventMsg<MemStats>>,
    mut shutdown: broadcast::Receiver<()>,
) -> JoinHandle<anyhow::Result<()>> {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(1));

        noct_macros::loop_select!(
            _ = ticker.tick() => {
                let (mem_current, mem_stat) = tokio::try_join!(
                    tokio::fs::read_to_string(path.join("memory.current")),
                    tokio::fs::read_to_string(path.join("memory.stat")),
                )?;

                tracing::debug!("memory.current: {}", mem_current);
                tracing::debug!("memory.stat: {}", mem_stat);

                let Some(stats) = MemStats::from_strs(&mem_current, &mem_stat) else {
                    tracing::debug!("failed to parse MemStats");
                    continue;
                };

                if let Err(_) = sender.send(EventMsg::new(stats)) {
                    break;
                }
            }

            _ = shutdown.recv() => break,
        );

        Ok(())
    })
}
