use std::io::Write as _;

use log::{LevelFilter, Log, Metadata, Record};

pub(crate) struct StderrLogger;

static LOGGER: StderrLogger = StderrLogger;

impl StderrLogger {
    pub(crate) fn init() {
        let Some(level) = std::env::var_os("WEBCAMCRAFT_LOG") else {
            return;
        };
        let level = level
            .to_str()
            .and_then(|text| text.parse::<LevelFilter>().ok())
            .unwrap_or(LevelFilter::Debug);
        if log::set_logger(&LOGGER).is_ok() {
            log::set_max_level(level);
        }
    }
}

impl Log for StderrLogger {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= log::max_level()
    }

    fn flush(&self) {}

    fn log(&self, record: &Record<'_>) {
        if self.enabled(record.metadata()) {
            let _ = writeln!(
                std::io::stderr().lock(),
                "{:<5} {}: {}",
                record.level(),
                record.target(),
                record.args()
            );
        }
    }
}
