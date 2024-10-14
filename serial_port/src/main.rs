use std::io::Read;
use std::time::Duration;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Layer, Registry};

pub fn main() -> anyhow::Result<()> {
    let _x = config_tracing_log()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    runtime.block_on(read_serial_port())?;
    Ok(())
}

pub async fn send_request() -> anyhow::Result<()> {
    Ok(())
}


pub async fn read_serial_port() -> anyhow::Result<()> {
    let ports = serialport::available_ports()?;
    for p in ports {
        log::info!("{}", p.port_name);
    }

    let mut reader = serialport::new("COM1", 9600)
        .timeout(Duration::from_secs(3))
        .open()?;

    let mut buffer = [0; 1024];
    loop {
        match reader.read(&mut buffer) {
            Ok(bytes_read) => {
                if bytes_read > 0 {
                    log::info!("Read {} bytes: {:?}", bytes_read, &buffer[0..bytes_read]);
                    send_request().await?
                }
            }
            Err(e) => {
                log::error!("Error reading from serial port: {:?}", e);
            }
        }
    }
}


pub fn config_tracing_log() -> anyhow::Result<(WorkerGuard, WorkerGuard)> {
    let timer = ChronoLocal::new("%Y-%m-%d %H:%M:%S%.3f".to_string());

    let (console_appender, guard1) = tracing_appender::non_blocking(std::io::stdout());

    let fmt_layer = tracing_subscriber::fmt::layer()

        .with_timer(timer.clone())
        .with_target(true)
        .with_writer(console_appender)
        .with_ansi(true)
        .json()
        .with_filter(tracing_subscriber::filter::LevelFilter::DEBUG);

    let file_appender = tracing_appender::rolling::daily("./", "log");

    let (no_blocking, guard) = tracing_appender::non_blocking(file_appender);
    let file_layer = tracing_subscriber::fmt::layer()
        .with_timer(timer)
        .with_target(true)
        .with_ansi(true)
        .with_writer(no_blocking)
        .json()
        .with_filter(tracing_subscriber::filter::LevelFilter::DEBUG);

    // let subscriber = tracing_subscriber::registry()
    // .with(fmt_layer)
    // .with(file_layer);

    // tracing::subscriber::set_global_default(subscriber)?;

    Registry::default().with(fmt_layer).with(file_layer).init();

    Ok((guard1, guard))
}
