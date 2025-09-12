use super::config;
use super::tcp_cli;
use crate::client::udp_cli::UdpClient;
use crate::common;
use crate::common::utils;
use anyhow::Result;
use common::{logger, serial};
use std::process;
use tokio::signal;
use tokio::sync::broadcast;
use tokio::sync::mpsc;
use tracing::info;
use tracing::{debug, error, warn};

pub async fn run(cfg_path: &str, verbose: bool) -> Result<()> {
    let cfg = utils::init_config::<config::Config>(cfg_path);
    if verbose {
        println!("{:#?}", cfg);
    }
    logger::init_logger(cfg.clone().logger);

    let discovery = UdpClient::new(cfg.clone().discovery);
    let server_addr = discovery.discovery().await?;
    info!(server_addr=%server_addr,"discovery server addr");

    let (serial_tx, serial_rx) = mpsc::channel(cfg.channel_buffer);
    let (tcp_tx, tcp_rx) = mpsc::channel(cfg.channel_buffer);

    let (quit_tx, _) = broadcast::channel(2);
    let mut tcp_cli = tcp_cli::TcpClient::new(cfg.server, serial_tx, tcp_rx, quit_tx.clone());
    let mut serial_ser = serial::SerialServer::new(cfg.serial, tcp_tx, serial_rx, quit_tx.clone());

    let serial_handle = tokio::spawn(async move {
        if let Err(e) = serial_ser.run().await {
            error!(error=%e,"serial server run failed");
            process::exit(1);
        }
    });

    let tcp_handle = tokio::spawn(async move {
        if let Err(e) = tcp_cli.run().await {
            error!(error=%e,"tcp server run failed");
            process::exit(1);
        }
    });

    _ = signal::ctrl_c().await;
    warn!("ctrl_c signal received.");
    quit_tx.send(())?;
    serial_handle.await?;
    tcp_handle.await?;

    debug!("Client graceful stopped");
    Ok(())
}
