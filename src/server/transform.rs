use super::config;
use super::tcp_ser;
use crate::common;
use crate::server::udp_ser;
use anyhow::Result;
use common::{logger, serial, utils};
use std::process;
use tokio::signal;
use tokio::sync::broadcast;
use tokio::sync::mpsc;
use tracing::{debug, error, warn};

pub async fn run(cfg_path: &str, verbose: bool) -> Result<()> {
    let cfg = utils::init_config::<config::Config>(cfg_path);
    if verbose {
        println!("{:#?}", cfg);
    }
    logger::init_logger(cfg.clone().logger);

    let (serial_tx, serial_rx) = mpsc::channel(cfg.channel_buffer);
    let (tcp_tx, tcp_rx) = mpsc::channel(cfg.channel_buffer);

    let (quit_tx, _) = broadcast::channel(2);
    let mut tcp_ser = tcp_ser::TcpServer::new(cfg.server, serial_tx, tcp_rx, quit_tx.clone());
    let mut serial_ser = serial::SerialServer::new(cfg.serial, tcp_tx, serial_rx, quit_tx.clone());
    let udp_ser = udp_ser::UdpServer::new(cfg.discovery, quit_tx.clone());

    let serial_handle = tokio::spawn(async move {
        if let Err(e) = serial_ser.run().await {
            error!(error=%e,"serial server run failed");
            process::exit(1);
        }
    });

    let tcp_handle = tokio::spawn(async move {
        if let Err(e) = tcp_ser.run().await {
            error!(error=%e,"tcp server run failed");
            process::exit(1);
        }
    });

    let udp_handle = tokio::spawn(async move {
        if let Err(e) = udp_ser.run().await {
            error!(error=%e,"udp server run failed");
            process::exit(1);
        }
    });

    _ = signal::ctrl_c().await;
    warn!("ctrl_c signal received.");
    quit_tx.send(())?;
    serial_handle.await?;
    tcp_handle.await?;
    udp_handle.await?;

    debug!("Server graceful stopped");
    Ok(())
}
