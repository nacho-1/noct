use std::{path::PathBuf, time::Duration};

use noct_models::{EventMsg, MemStats, PressureInfo};
use tokio::{
    sync::{broadcast, mpsc::UnboundedSender},
    task::JoinHandle,
};

/// Periodically reads pressure file.
///
/// [path] should be the absolute path to the pressure file,
/// ex. `/sys/fs/cgroup/system.slice/test.service/cpu.pressure`.
/// Will return an error if it fails to read the file.
/// If it reads the file but it has an invalid pressure format,
/// it will just skip the iteration. See [PressureInfo::from_str].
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

/// Periodically collects memory information from cgroup.
///
/// [path] should be the absolute path to the cgroup,
/// ex. `/sys/fs/cgroup/system.slice/test.service`.
/// Will return an error if it fails to read the file.
/// If it reads the file but it has an invalid format,
/// it will just skip the iteration. See [MemStats::from_strs].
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

                let Some(stats) = MemStats::from_strs(&mem_current, &mem_stat) else {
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
