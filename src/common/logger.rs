use crate::common::utils::PathSplitter;
use serde::Deserialize;
use time::UtcOffset;
use time::macros::format_description;
use tracing_appender::rolling;
use tracing_subscriber::Layer;
use tracing_subscriber::fmt::time::OffsetTime;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    #[serde(default = "default_level")]
    pub level: String,
    #[serde(default)]
    pub json: bool,
    #[serde(default)]
    pub file: Option<String>,
}

fn default_level() -> String {
    "debug".to_string()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            level: "debug".to_string(),
            json: false,
            file: None,
        }
    }
}

pub fn init_logger(cfg: Config) {
    // 获取本地时区偏移
    let local_offset = UtcOffset::current_local_offset().unwrap();
    // 定义时间格式
    let format = format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");
    let timer = OffsetTime::new(local_offset, format);
    // 日志等级（环境变量 RUST_LOG > 配置文件）
    let filter = if let Ok(env) = std::env::var("RUST_LOG") {
        EnvFilter::new(env)
    } else {
        EnvFilter::new(&cfg.level)
    };

    // 控制台 Layer
    let timer_clone = timer.clone();
    let console_layer: Box<dyn Layer<_> + Send + Sync> = if cfg.json {
        Box::new(
            fmt::layer()
                .with_timer(timer_clone)
                .with_target(false)
                .json()
                .with_filter(filter.clone()),
        )
    } else {
        Box::new(
            fmt::layer()
                .with_timer(timer_clone)
                .with_target(false)
                .with_filter(filter.clone()),
        )
    };

    let registry = tracing_subscriber::registry().with(console_layer);

    // 文件 Layer (按天滚动)
    if let Some(ref file_path) = cfg.file {
        let log_file = PathSplitter::new(file_path, "logs");
        let file_appender = rolling::daily(log_file.dir(), log_file.file_name());

        // non_blocking 可以避免阻塞写入
        let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

        let file_layer: Box<dyn Layer<_> + Send + Sync> = if cfg.json {
            Box::new(
                fmt::layer()
                    .with_timer(timer)
                    .with_target(false)
                    .with_ansi(false)
                    .json()
                    .with_writer(non_blocking)
                    .with_filter(filter),
            )
        } else {
            Box::new(
                fmt::layer()
                    .with_timer(timer)
                    .with_target(false)
                    .with_ansi(false)
                    .with_writer(non_blocking)
                    .with_filter(filter),
            )
        };

        registry.with(file_layer).init();

        // ⚠️ 注意：_guard 必须保存，否则日志可能丢失
        std::mem::forget(_guard);
    } else {
        registry.init();
    }
}
