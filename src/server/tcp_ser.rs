use anyhow::Result;
use hex::encode;
use serde::Deserialize;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::broadcast;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::{Mutex, mpsc},
};
use tracing::{debug, error, info, warn};

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8888,
        }
    }
}

impl Config {
    fn get_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

pub struct TcpServer {
    cfg: Config,
    serial_tx: mpsc::Sender<Vec<u8>>,            // tcp -> tcp
    tcp_rx: Arc<Mutex<mpsc::Receiver<Vec<u8>>>>, // serial -> tcp
    client_lock: Arc<AtomicBool>,
    quit_tx: broadcast::Sender<()>,
}

impl TcpServer {
    pub fn new(
        cfg: Config,
        serial_tx: mpsc::Sender<Vec<u8>>,
        tcp_rx: mpsc::Receiver<Vec<u8>>,
        quit_tx: broadcast::Sender<()>,
    ) -> Self {
        Self {
            cfg,
            serial_tx,
            tcp_rx: Arc::new(Mutex::new(tcp_rx)),
            client_lock: Arc::new(AtomicBool::new(false)),
            quit_tx,
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        let addr = self.cfg.get_addr();
        info!(addr=%addr,"TcpServer listening...");

        let listener = TcpListener::bind(addr).await?;
        let mut quit_rx = self.quit_tx.subscribe();
        loop {
            tokio::select! {
                accept_res =listener.accept() => {
                    match accept_res{
                        Ok((mut socket,socket_addr))=>{
                            let client_lock = self.client_lock.clone();
                            if client_lock.load(Ordering::SeqCst) {
                            _ = socket
                                .write("only one tcp client can connected".as_bytes())
                                .await;
                            _ = socket.shutdown().await;
                            continue;
                            }
                            info!(socket_addr=%socket_addr,"connection Accepted");
                            client_lock.store(true, Ordering::SeqCst);

                            let (mut reader, mut writer) = socket.into_split();
                            let serial_tx = self.serial_tx.clone();
                            tokio::spawn(async move {
                                let mut buf = [0u8; 1024];
                                loop {
                                    match reader.read(&mut buf).await {
                                        Ok(0) => {
                                            info!(socket_addr=%socket_addr,"client disconnected");
                                            break;
                                        }
                                        Ok(n) => {
                                            let msg = buf[..n].to_vec();
                                            debug!(
                                                socket_addr=%socket_addr,data=%encode(&msg),"read data from tcp client and send to serial"
                                            );
                                            if let Err(e) = serial_tx.try_send(msg) {
                                                error!(
                                                    error=%e, socket_addr=%socket_addr,"read data from tcp client and send to serial failed"
                                                );
                                                continue;
                                            }
                                        }
                                        Err(e) => {
                                            error!( error=%e, socket_addr=%socket_addr,"failed to read from client");
                                            break;
                                        }
                                    }
                                }
                                client_lock.store(false, Ordering::SeqCst);
                            });

                            let tcp_rx = self.tcp_rx.clone();
                            tokio::spawn(async move {
                                while let Some(msg)=tcp_rx.lock().await.recv().await{
                                    if let Err(e)=writer.write(msg.as_slice()).await{
                                        warn!(error=%e,socket_addr=%socket_addr,"failed to write to tcp client");
                                        break;
                                    }
                                }
                            });

                        }
                        Err(e)=>{
                            error!(error=%e,"accept connection error");
                            return Err(anyhow::anyhow!("accept connection error"));
                        }
                    }
                }
                _=quit_rx.recv() => {
                    break;
                }
            }
        }

        Ok(())
    }
}
