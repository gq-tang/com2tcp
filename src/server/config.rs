use super::tcp_ser;
use super::udp_ser;
use crate::common::logger;
use crate::common::serial;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub channel_buffer: usize,
    pub logger: logger::Config,
    pub serial: serial::Config,
    pub server: tcp_ser::Config,
    pub discovery: udp_ser::Config,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            channel_buffer: 1,
            logger: logger::Config::default(),
            serial: serial::Config::default(),
            server: tcp_ser::Config::default(),
            discovery: udp_ser::Config::default(),
        }
    }
}
