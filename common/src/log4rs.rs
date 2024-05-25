#![deprecated]
use log::LevelFilter;
use log4rs::{
    append::rolling_file::{
        policy::compound::{
            roll::fixed_window::FixedWindowRoller, trigger::size::SizeTrigger, CompoundPolicy,
        },
        RollingFileAppender,
    },
    config::{Appender, Root},
    encode::pattern::PatternEncoder,
    Config,
};

pub fn init_log() -> anyhow::Result<()> {
    let rolling_file_appender = RollingFileAppender::builder()
        .encoder(Box::new(PatternEncoder::new(
            "{d(%Y-%m-%d %H:%M:%S)} {M}:{m}{n}",
        )))
        .build("logs/app.log", Box::new(create_compound_policy()?))?;

    let config = Config::builder()
        .appender(Appender::builder().build("file_out", Box::new(rolling_file_appender)))
        .build(
            Root::builder()
                .appender("file_out")
                .build(LevelFilter::Info),
        )
        .unwrap();

    log4rs::init_config(config)?;
    Ok(())
}

fn create_compound_policy() -> anyhow::Result<CompoundPolicy> {
    let size_trigger = SizeTrigger::new(100 * 1024 * 1024);

    let fixed_window = FixedWindowRoller::builder()
        .base(0)
        .build("logs/log-{}.log", 10)?;
    Ok(CompoundPolicy::new(
        Box::new(size_trigger),
        Box::new(fixed_window),
    ))
}
