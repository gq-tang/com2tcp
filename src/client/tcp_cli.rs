use anyhow::Result;
use hex::encode;
use serde::Deserialize;
use std::sync::Arc;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    select,
    sync::{Mutex, broadcast, mpsc},
};
use tracing::{debug, error, info};

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8888,
        }
    }
}

impl Config {
    fn get_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

pub struct TcpClient {
    cfg: Config,
    serial_tx: mpsc::Sender<Vec<u8>>,            // tcp -> serial
    tcp_rx: Arc<Mutex<mpsc::Receiver<Vec<u8>>>>, // serial -> tcp
    quit_tx: broadcast::Sender<()>,
}

impl TcpClient {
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
            quit_tx,
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        let addr = self.cfg.get_addr();
        info!(addr=%addr,"TcpClient connecting...");

        let stream = TcpStream::connect(addr).await?;
        let (mut reader, mut writer) = stream.into_split();

        let mut quit_rx = self.quit_tx.subscribe();
        let serial_tx = self.serial_tx.clone();
        let tcp2serial = tokio::spawn(async move {
            let mut buffer = [0u8; 1024];
            loop {
                tokio::select! {
                    read_res=reader.read(&mut buffer)=> {
                        match read_res{
                            Ok(0) => {
                                info!("client disconnected");
                                break;
                            }
                            Ok(n) => {
                                debug!(
                                    data = %encode(&buffer[..n]),
                                    "reciv from TCP and send to serial port"
                                );
                                let res =serial_tx.send(buffer[..n].to_vec()).await;
                                if let Err(e) = res {
                                    error!(error = %e,"reciv from TCP and send to serial port failed");
                                    return Err("write to serial port failed");
                                }
                            }
                            Err(e)=>{
                                error!(error = %e,"read from TCP failed");
                                return Err("read from TCP failed");
                            }
                        }
                    }
                    _=quit_rx.recv()=>{break;}
                }
            }
            Ok(())
        });

        let tcp_rx = self.tcp_rx.clone();
        let mut quit_rx = self.quit_tx.subscribe();
        let serial2tcp = tokio::spawn(async move {
            let mut tcp_rx = tcp_rx.lock().await;
            loop {
                select! {
                    msg=tcp_rx.recv()=>{
                        if let Some(msg) = msg {
                            debug!(
                                data = %encode(&msg),
                                "reciv from serial and send to TCP port"
                            );
                            let res = writer.write_all(&msg).await;
                            if let Err(e) = res {
                                error!(error = %e,"reciv from serial and send to TCP port failed");
                                return Err("write to TCP failed");
                            }
                        }
                    }
                    _=quit_rx.recv()=>{break;}
                }
            }
            Ok(())
        });

        let _ = tcp2serial.await?;
        let _ = serial2tcp.await?;
        Ok(())
    }
}
