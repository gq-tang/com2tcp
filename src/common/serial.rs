use anyhow::Result;
use hex::encode;
use serde::Deserialize;
use std::sync::Arc;
use tokio::io::split;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{Mutex, broadcast, mpsc};
use tokio_serial::SerialPortBuilderExt;
use tokio_serial::{DataBits, Parity, StopBits};
use tracing::{debug, error, info, warn};

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    #[serde(default = "default_serial_port")]
    pub port: String,
    #[serde(default = "default_baudrate")]
    pub baudrate: u32,
    #[serde(default = "default_data_bits")]
    pub data_bits: u8,
    #[serde(default = "default_parity")]
    pub parity: u8,
    #[serde(default = "default_stop_bits")]
    pub stop_bits: u8,
}

fn default_serial_port() -> String {
    "/dev/ttyUSB0".to_string()
}

fn default_baudrate() -> u32 {
    115200
}

fn default_data_bits() -> u8 {
    8
}

fn default_parity() -> u8 {
    0
}

fn default_stop_bits() -> u8 {
    1
}

impl Default for Config {
    fn default() -> Self {
        let port_name = if cfg!(windows) {
            "COM2"
        } else {
            "/dev/ttyUSB0"
        };
        Self {
            port: port_name.to_string(),
            baudrate: 115200,
            data_bits: 8,
            parity: 0,
            stop_bits: 1,
        }
    }
}

impl Config {
    pub fn data_bits(&self) -> DataBits {
        match self.data_bits {
            5 => DataBits::Five,
            6 => DataBits::Six,
            7 => DataBits::Seven,
            _ => DataBits::Eight,
        }
    }

    pub fn stop_bits(&self) -> StopBits {
        match self.stop_bits {
            2 => StopBits::Two,
            _ => StopBits::One,
        }
    }

    pub fn parity(&self) -> Parity {
        match &self.parity {
            1 => Parity::Odd,
            2 => Parity::Even,
            _ => Parity::None,
        }
    }
}

pub struct SerialServer {
    cfg: Config,
    tcp_tx: mpsc::Sender<Vec<u8>>,                  // Serial -> TCP
    serial_rx: Arc<Mutex<mpsc::Receiver<Vec<u8>>>>, // TCP -> Serial
    quit_tx: broadcast::Sender<()>,
}

impl SerialServer {
    pub fn new(
        cfg: Config,
        tcp_tx: mpsc::Sender<Vec<u8>>,
        serial_rx: mpsc::Receiver<Vec<u8>>,
        quit_tx: broadcast::Sender<()>,
    ) -> Self {
        Self {
            cfg,
            tcp_tx,
            serial_rx: Arc::new(Mutex::new(serial_rx)),
            quit_tx,
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        let port = tokio_serial::new(&self.cfg.port, self.cfg.baudrate)
            .data_bits(self.cfg.data_bits())
            .stop_bits(self.cfg.stop_bits())
            .parity(self.cfg.parity())
            .open_native_async()?;

        info!(port = %self.cfg.port, "Serial port opened.");

        let (mut port_rx, mut port_tx) = split(port);

        let serial_rx = self.serial_rx.clone();
        let mut quit_rx = self.quit_tx.subscribe();
        let tcp2serial = tokio::spawn(async move {
            let mut serial_rx = serial_rx.lock().await;
            loop {
                tokio::select! {
                   msg=serial_rx.recv() => {
                        if let Some(msg) = msg {
                            debug!(
                                data = %encode(&msg),
                                "reciv from TCP and send to serial port"
                            );
                            let res = port_tx.write_all(&msg).await;
                            if let Err(e) = res {
                                error!(error = %e,"reciv from TCP and send to serial port failed");
                                return Err("write to serial port failed");
                            }
                        }
                    }
                    _ = quit_rx.recv() => {
                        break;
                    }
                }
            }
            Ok(())
        });

        let tcp_tx = self.tcp_tx.clone();
        let mut buffer = [0u8; 1024];
        let mut quit_rx = self.quit_tx.subscribe();
        let serial2tcp = tokio::spawn(async move {
            loop {
                tokio::select! {
                    res=port_rx.read(&mut buffer) =>{
                        match res {
                                Ok(0) => {
                                warn!("serial port closed");
                                break;
                            }
                            Ok(n) => {
                                debug!(
                                    data = %encode(&buffer[..n]),
                                    "read from serial port and send to tcp.",
                                );
                                let res = tcp_tx.try_send(buffer[..n].to_vec());
                                if let Err(e) = res {
                                    error!(error = %e,"read from serial port and send to tcp failed");
                                    continue;
                                }
                            }
                            Err(e) => {
                                error!(error = %e, "Failed read serial port data");
                                return Err("read from serial port failed");
                            }
                        }
                    }
                    _ = quit_rx.recv() => {
                        break;
                    }
                }
            }
            Ok(())
        });

        let _ = tcp2serial.await?;
        let _ = serial2tcp.await?;

        Ok(())
    }
}
