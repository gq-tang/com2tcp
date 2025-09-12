use super::tcp_cli;
use crate::client::udp_cli;
use crate::common::logger;
use crate::common::serial;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub channel_buffer: usize,
    pub logger: logger::Config,
    pub serial: serial::Config,
    pub server: tcp_cli::Config,
    pub discovery: udp_cli::Config,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            channel_buffer: 1,
            logger: logger::Config::default(),
            serial: serial::Config::default(),
            server: tcp_cli::Config::default(),
            discovery: udp_cli::Config::default(),
        }
    }
}
