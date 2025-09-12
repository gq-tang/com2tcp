use hex::encode;
use serde::Deserialize;
use tokio::{
    net::UdpSocket,
    time::{Duration, timeout},
};
use tracing::info;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub broadcast: String,
    pub port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            broadcast: "255.255.255.255".to_string(),
            port: 8889,
        }
    }
}

impl Config {
    fn get_addr(&self) -> String {
        format!("{}:{}", self.broadcast, self.port)
    }
}

pub struct UdpClient {
    cfg: Config,
}

const PHANTOM_ADDR: &str = "0.0.0.0:0";

impl UdpClient {
    pub fn new(cfg: Config) -> Self {
        Self { cfg }
    }

    pub async fn discovery(&self) -> anyhow::Result<String> {
        let broadcast_addr = self.cfg.get_addr();
        let socket = UdpSocket::bind(PHANTOM_ADDR).await?;
        socket.set_broadcast(true)?;

        let msg = b"ping";
        socket.send_to(msg, broadcast_addr).await?;

        let mut buf = [0u8; 1024];
        match timeout(Duration::from_secs(3), socket.recv_from(&mut buf)).await {
            Ok(recv_res) => match recv_res {
                Ok((n, src)) => {
                    info!(udp_server=%src,data=%encode(&buf[..n]),"reciv from UDP discovery");
                    Ok(src.to_string())
                }
                Err(e) => Err(e.into()),
            },
            Err(e) => Err(e.into()),
        }
    }
}
