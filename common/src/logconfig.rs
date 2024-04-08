use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_log::log::Level;

use tracing_subscriber::fmt::time::{ChronoLocal};
use tracing_subscriber::fmt::writer::MakeWriterExt;

use tracing_subscriber::layer::SubscriberExt;
use crate::appconfig::CONFIG;

pub fn config_tracing() -> anyhow::Result<()> {
    let log_config = &CONFIG.log;
    let timer = ChronoLocal::new("%Y-%m-%d %H:%M:%S%.3f".to_string());
    let console_subscriber = tracing_subscriber::fmt::layer().with_timer(timer.clone()).with_writer(std::io::stdout).with_level(true);


    let file_appender = RollingFileAppender::new(Rotation::HOURLY, &log_config.path, &log_config.name);
    let file_subscriber = tracing_subscriber::fmt::layer()
        .with_timer(timer)
        .with_writer(file_appender)
        .with_ansi(false)
        .with_level(true);
    let subscriber = tracing_subscriber::registry()

        .with(console_subscriber)
        .with(file_subscriber);

    tracing::subscriber::set_global_default(subscriber)?;
    Ok(())
}
