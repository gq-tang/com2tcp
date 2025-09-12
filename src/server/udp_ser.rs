use hex::encode;
use serde::Deserialize;
use tokio::{net::UdpSocket, sync::broadcast};
use tracing::{error, info};

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8889,
        }
    }
}

impl Config {
    fn get_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

pub struct UdpServer {
    cfg: Config,
    quit_tx: broadcast::Sender<()>,
}

impl UdpServer {
    pub fn new(cfg: Config, quit_tx: broadcast::Sender<()>) -> Self {
        Self { cfg, quit_tx }
    }

    pub async fn run(&self) -> anyhow::Result<()> {
        let addr = self.cfg.get_addr();
        let socket = UdpSocket::bind(&addr).await?;
        info!(addr = &addr, "UdpDiscoveryServer listening...");
        let mut quit_rx = self.quit_tx.subscribe();
        let mut buf = [0u8; 1024];

        loop {
            tokio::select! {
                recv_res = socket.recv_from(&mut buf) =>{
                    match recv_res{
                        Ok((n, src))=>{
                            info!(udp_client=%src,data=%encode(&buf[..n]),"reciv from UDP client");
                            socket.send_to("pong".as_bytes(), &src).await.unwrap();
                        }
                        Err(e)=>{
                            error!(error=%e,"reciv from UDP failed");
                        }
                    }
                }
                _=quit_rx.recv()=>{
                    break;
                }
            }
        }

        Ok(())
    }
}
