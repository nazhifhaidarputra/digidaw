use std::{
    backtrace::Backtrace,
    cmp::Reverse,
    fs::{copy, create_dir_all, read, read_dir},
    panic::{PanicHookInfo, set_hook, take_hook},
    path::{Path, PathBuf},
    sync::{Once, OnceLock},
    thread::current,
    time::Duration,
};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::{
    MitigationError,
    auto_save::{remove_if_exists, write_json_atomically},
    device::UserDevice,
    session_log::SessionLog,
};

/// Number of reports kept on disk; older ones are pruned after every write.
pub const MAX_STORED_CRASH_REPORTS: usize = 20;

/// Crash detected on the Rust side. Codes are documented in `docs/CODE_ERROR_GUIDE.md`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum RustCrashSource {
    /// A Rust panic on any thread (code 1001).
    Panic {
        /// Name of the panicking thread, or `<unnamed>`.
        thread: String,
        /// Panic payload text.
        message: String,
        /// `file:line:column` of the panic, when known.
        location: Option<String>,
        /// Captured backtrace, when available.
        backtrace: Option<String>,
    },
    /// The previous session ended without a clean shutdown (code 1002). No hook observed it:
    /// typically a native plugin crash, a kill, or a power loss.
    UncleanShutdown,
}

impl RustCrashSource {
    /// Stable numeric code.
    pub fn code(&self) -> u16 {
        match self {
            Self::Panic { .. } => 1001,
            Self::UncleanShutdown => 1002,
        }
    }

    fn summary(&self) -> String {
        match self {
            Self::Panic {
                thread,
                message,
                location,
                ..
            } => match location {
                Some(location) => format!("Panic on thread '{thread}' at {location}: {message}"),
                None => format!("Panic on thread '{thread}': {message}"),
            },
            Self::UncleanShutdown => "The previous session did not shut down cleanly".into(),
        }
    }
}

/// Crash reported by the Flutter side. Codes are documented in `docs/CODE_ERROR_GUIDE.md`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum FlutterCrashSource {
    /// An error caught by `FlutterError.onError`, such as a build or layout failure (code 2001).
    FrameworkError {
        /// Flutter library that reported the error.
        library: Option<String>,
        /// Error text.
        message: String,
        /// Dart stack trace.
        stack: Option<String>,
    },
    /// An uncaught asynchronous error caught by `PlatformDispatcher.onError` (code 2002).
    UncaughtAsync {
        /// Error text.
        message: String,
        /// Dart stack trace.
        stack: Option<String>,
    },
}

impl FlutterCrashSource {
    /// Stable numeric code.
    pub fn code(&self) -> u16 {
        match self {
            Self::FrameworkError { .. } => 2001,
            Self::UncaughtAsync { .. } => 2002,
        }
    }

    fn summary(&self) -> String {
        match self {
            Self::FrameworkError {
                library: Some(library),
                message,
                ..
            } => format!("Flutter error in {library}: {message}"),
            Self::FrameworkError { message, .. } => format!("Flutter error: {message}"),
            Self::UncaughtAsync { message, .. } => format!("Uncaught async error: {message}"),
        }
    }
}

/// Define the `CrashSource`.
///
/// Every code will have a error code:
///
/// This code will references from `CODE_ERROR_GUIDE.md` to define
/// which error code means
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum CrashSource {
    /// Crash raised by the Flutter UI.
    Flutter(FlutterCrashSource),
    /// Crash raised by, or detected in, the Rust engine.
    Rust(RustCrashSource),
}

impl CrashSource {
    /// Stable numeric code listed in `docs/CODE_ERROR_GUIDE.md`.
    pub fn code(&self) -> u16 {
        match self {
            Self::Flutter(source) => source.code(),
            Self::Rust(source) => source.code(),
        }
    }

    /// One-line human-readable description.
    pub fn summary(&self) -> String {
        match self {
            Self::Flutter(source) => source.summary(),
            Self::Rust(source) => source.summary(),
        }
    }
}

/// One crash, as written to disk.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CrashReport {
    /// When the crash is happening. stored in timestamp type
    pub when: jiff::Timestamp,
    /// Stable code of `source`, duplicated for readers of the raw JSON.
    pub code: u16,
    /// What crashed.
    pub source: CrashSource,
    /// To know which device the user use, from CPU, GPU, RAM, OS, etc.
    /// Will be useful to know the crash cause
    pub device: UserDevice,
    /// Application version that produced the report.
    pub app_version: String,
    /// How the application was packaged (`deb`, `rpm`, `appimage`, `windows-installer`,
    /// `source`, ...). Empty in reports written before it was recorded.
    #[serde(default)]
    pub distribution: String,
}

/// A report loaded from the store, with the identifier used to remove or export it.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredCrashReport {
    /// File stem of the report inside the crash directory.
    pub id: String,
    /// Decoded report.
    pub report: CrashReport,
}

/// Directory of JSON crash reports, newest [`MAX_STORED_CRASH_REPORTS`] kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrashStore {
    dir: PathBuf,
}

impl CrashStore {
    const PREFIX: &'static str = "crash-";
    const EXTENSION: &'static str = "json";
    const LOG_EXTENSION: &'static str = "log";

    /// Creates the directory when missing.
    pub fn open(dir: impl Into<PathBuf>) -> Result<Self, MitigationError> {
        let dir = dir.into();
        create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    /// Writes `report`, prunes old reports, and returns the new report's identifier.
    pub fn write(&self, report: &CrashReport) -> Result<String, MitigationError> {
        self.write_with_log(report, None)
    }

    /// Writes `report` with a copy of `log` beside it, prunes old reports, and returns the new
    /// report's identifier.
    ///
    /// The log is best effort: when it cannot be copied the report is still written, because
    /// the report matters more than its log.
    pub fn write_with_log(
        &self,
        report: &CrashReport,
        log: Option<&SessionLog>,
    ) -> Result<String, MitigationError> {
        let id = format!(
            "{}{}-{}",
            Self::PREFIX,
            report.when.as_nanosecond(),
            report.code
        );
        if let Some(log) = log
            && log.copy_to(&self.log_path(&id)?).is_err()
        {
            remove_if_exists(&self.log_path(&id)?)?;
        }
        write_json_atomically(&self.report_path(&id)?, report)?;
        self.prune(MAX_STORED_CRASH_REPORTS)?;
        Ok(id)
    }

    /// Lists readable reports, newest first. Unreadable files are logged and skipped.
    pub fn list(&self) -> Result<Vec<StoredCrashReport>, MitigationError> {
        let mut reports = Vec::new();
        for entry in read_dir(&self.dir)? {
            let path = entry?.path();
            let Some(id) = Self::report_id(&path) else {
                continue;
            };
            match read(&path)
                .map_err(MitigationError::from)
                .and_then(|bytes| Ok(serde_json::from_slice::<CrashReport>(&bytes)?))
            {
                Ok(report) => reports.push(StoredCrashReport { id, report }),
                Err(error) => tracing::warn!(
                    "Skipping unreadable crash report {}: {error}",
                    path.display()
                ),
            }
        }
        reports.sort_by_key(|stored| Reverse(stored.report.when));
        Ok(reports)
    }

    /// Deletes one report and its log.
    pub fn remove(&self, id: &str) -> Result<(), MitigationError> {
        remove_if_exists(&self.log_path(id)?)?;
        remove_if_exists(&self.report_path(id)?)
    }

    /// Copies one report's JSON to `destination`, and its log, when it has one, beside it with
    /// a `.log` extension. Returns where the log was written.
    pub fn export(&self, id: &str, destination: &Path) -> Result<Option<PathBuf>, MitigationError> {
        copy(self.report_path(id)?, destination)?;
        let log = self.log_path(id)?;
        if !log.exists() {
            return Ok(None);
        }
        let log_destination = Self::exported_log_path(destination);
        copy(log, &log_destination)?;
        Ok(Some(log_destination))
    }

    /// `destination` with a `.log` extension, or with `.log` appended when it already has one.
    fn exported_log_path(destination: &Path) -> PathBuf {
        if destination
            .extension()
            .is_some_and(|ext| ext == Self::LOG_EXTENSION)
        {
            let mut name = destination.as_os_str().to_owned();
            name.push(".");
            name.push(Self::LOG_EXTENSION);
            return PathBuf::from(name);
        }
        destination.with_extension(Self::LOG_EXTENSION)
    }

    fn prune(&self, keep: usize) -> Result<(), MitigationError> {
        for stale in self.list()?.into_iter().skip(keep) {
            self.remove(&stale.id)?;
        }
        Ok(())
    }

    fn report_path(&self, id: &str) -> Result<PathBuf, MitigationError> {
        self.file_path(id, Self::EXTENSION)
    }

    fn log_path(&self, id: &str) -> Result<PathBuf, MitigationError> {
        self.file_path(id, Self::LOG_EXTENSION)
    }

    fn file_path(&self, id: &str, extension: &str) -> Result<PathBuf, MitigationError> {
        let valid = id.starts_with(Self::PREFIX)
            && id.len() > Self::PREFIX.len()
            && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if !valid {
            return Err(MitigationError::InvalidReportId(id.to_owned()));
        }
        Ok(self.dir.join(format!("{id}.{extension}")))
    }

    fn report_id(path: &Path) -> Option<String> {
        if path.extension()? != Self::EXTENSION {
            return None;
        }
        let stem = path.file_stem()?.to_str()?;
        stem.starts_with(Self::PREFIX).then(|| stem.to_owned())
    }
}

/// Writes reports with the device description, version, and distribution captured at
/// configuration time, so recording from the panic hook does no hardware probing.
#[derive(Clone, Debug)]
pub struct CrashReporter {
    store: CrashStore,
    device: UserDevice,
    app_version: String,
    distribution: String,
    session_log: Option<SessionLog>,
}

impl CrashReporter {
    /// Creates a reporter that writes into `store`.
    pub fn new(
        store: CrashStore,
        device: UserDevice,
        app_version: impl Into<String>,
        distribution: impl Into<String>,
    ) -> Self {
        Self {
            store,
            device,
            app_version: app_version.into(),
            distribution: distribution.into(),
            session_log: None,
        }
    }

    /// Copies `log`, the log of the running session, next to every report [`Self::record`]
    /// writes.
    pub fn with_session_log(mut self, log: SessionLog) -> Self {
        self.session_log = Some(log);
        self
    }

    /// Store backing this reporter.
    pub fn store(&self) -> &CrashStore {
        &self.store
    }

    /// Writes a report for `source` stamped with the current time, with a copy of the running
    /// session's log, and returns its identifier.
    pub fn record(&self, source: CrashSource) -> Result<String, MitigationError> {
        if let Some(flush) = LOG_FLUSHER.get() {
            flush(LOG_FLUSH_TIMEOUT);
        }
        self.record_with_log(source, self.session_log.as_ref())
    }

    /// Writes a report for `source` stamped with the current time, with a copy of `log` when
    /// given, and returns its identifier.
    pub fn record_with_log(
        &self,
        source: CrashSource,
        log: Option<&SessionLog>,
    ) -> Result<String, MitigationError> {
        self.store.write_with_log(
            &CrashReport {
                when: Timestamp::now(),
                code: source.code(),
                source,
                device: self.device.clone(),
                app_version: self.app_version.clone(),
                distribution: self.distribution.clone(),
            },
            log,
        )
    }
}

/// Longest [`CrashReporter::record`] waits for queued log records to reach the session log.
const LOG_FLUSH_TIMEOUT: Duration = Duration::from_millis(200);

static REPORTER: OnceLock<CrashReporter> = OnceLock::new();
static LOG_FLUSHER: OnceLock<fn(Duration)> = OnceLock::new();

/// Registers `flush`, which writes queued log records to the session log, waiting at most the
/// given time. [`CrashReporter::record`] calls it before copying the log, so the report's log
/// ends with the records that led up to the crash. It runs inside the panic hook, so it must not
/// panic, and must return promptly when called from the thread that writes the log.
///
/// The first registration wins.
pub fn set_log_flusher(flush: fn(Duration)) {
    // A later registration is refused, keeping the first.
    LOG_FLUSHER.set(flush).ok();
}

/// Makes `reporter` the process-wide reporter used by the panic hook.
///
/// The first configuration wins; later calls (such as after a Flutter hot restart) return the
/// reporter already in place.
pub fn configure_reporter(reporter: CrashReporter) -> &'static CrashReporter {
    REPORTER.get_or_init(|| reporter)
}

/// Process-wide reporter, once configured.
pub fn reporter() -> Option<&'static CrashReporter> {
    REPORTER.get()
}

/// Installs a panic hook that writes a [`RustCrashSource::Panic`] report and then runs the
/// previously installed hook. Panics before [`configure_reporter`] only reach the previous hook.
///
/// The hook deliberately avoids the `log` facade: a panic raised while the logger holds a lock
/// would otherwise deadlock.
pub fn install_panic_hook() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        let previous = take_hook();
        set_hook(Box::new(move |info| {
            if let Some(reporter) = reporter() {
                let _ = reporter.record(CrashSource::Rust(panic_source(info)));
            }
            previous(info);
        }));
    });
}

fn panic_source(info: &PanicHookInfo<'_>) -> RustCrashSource {
    let payload = info.payload();
    let message = payload
        .downcast_ref::<&str>()
        .map(|message| (*message).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "non-string panic payload".to_owned());
    RustCrashSource::Panic {
        thread: current().name().unwrap_or("<unnamed>").to_owned(),
        message,
        location: info.location().map(ToString::to_string),
        backtrace: Some(Backtrace::force_capture().to_string()),
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "crash store tests fail immediately when temporary files cannot be used"
)]
mod tests {
    use std::fs::{read_to_string, write};

    use super::*;

    fn report(seconds: i64, source: CrashSource) -> CrashReport {
        CrashReport {
            when: Timestamp::from_second(seconds).expect("valid timestamp"),
            code: source.code(),
            source,
            device: UserDevice::default(),
            app_version: "1.0.0".into(),
            distribution: "rpm".into(),
        }
    }

    #[test]
    fn reports_round_trip_newest_first() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let store = CrashStore::open(dir.path()).expect("open store");
        let panic = CrashSource::Rust(RustCrashSource::Panic {
            thread: "audio".into(),
            message: "boom".into(),
            location: Some("src/lib.rs:1:1".into()),
            backtrace: None,
        });
        let flutter = CrashSource::Flutter(FlutterCrashSource::UncaughtAsync {
            message: "bad state".into(),
            stack: None,
        });

        store
            .write(&report(10, panic.clone()))
            .expect("write panic");
        let newest = store
            .write(&report(20, flutter.clone()))
            .expect("write flutter");

        let listed = store.list().expect("list");
        let [latest, oldest] = listed.as_slice() else {
            panic!("expected two reports, got {listed:?}");
        };
        assert_eq!(latest.id, newest);
        assert_eq!(latest.report.source, flutter);
        assert_eq!(latest.report.code, 2002);
        assert_eq!(oldest.report.source, panic);

        store.remove(&newest).expect("remove");
        assert_eq!(store.list().expect("list").len(), 1);
    }

    #[test]
    fn prune_keeps_only_the_newest_reports() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let store = CrashStore::open(dir.path()).expect("open store");
        let kept = i64::try_from(MAX_STORED_CRASH_REPORTS).expect("small constant");
        for second in 0..kept + 5 {
            store
                .write(&report(
                    second,
                    CrashSource::Rust(RustCrashSource::UncleanShutdown),
                ))
                .expect("write");
        }

        let listed = store.list().expect("list");
        assert_eq!(listed.len(), MAX_STORED_CRASH_REPORTS);
        assert_eq!(
            listed.last().expect("oldest kept").report.when.as_second(),
            5
        );
    }

    #[test]
    fn report_ids_cannot_escape_the_store() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let store = CrashStore::open(dir.path()).expect("open store");

        for id in [
            "../secret",
            "crash-../../x",
            "other-1",
            "crash-",
            "crash-1/2",
        ] {
            assert!(matches!(
                store.remove(id),
                Err(MitigationError::InvalidReportId(_))
            ));
        }
    }

    #[test]
    fn reports_carry_their_log_through_export_and_removal() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let store = CrashStore::open(dir.path().join("crashes")).expect("open store");
        let log = SessionLog::new(dir.path().join("session.log"));
        write(log.path(), "last words\n").expect("write log");

        let id = store
            .write_with_log(
                &report(10, CrashSource::Rust(RustCrashSource::UncleanShutdown)),
                Some(&log),
            )
            .expect("write");

        let exported = dir.path().join("exported.json");
        let exported_log = store.export(&id, &exported).expect("export");
        assert_eq!(exported_log, Some(dir.path().join("exported.log")));
        assert_eq!(
            read_to_string(dir.path().join("exported.log")).expect("read log"),
            "last words\n"
        );
        let json: CrashReport =
            serde_json::from_slice(&read(&exported).expect("read")).expect("decode");
        assert_eq!(json.distribution, "rpm");

        store.remove(&id).expect("remove");
        assert_eq!(
            read_dir(dir.path().join("crashes")).expect("list").count(),
            0,
            "the log is removed with its report"
        );
    }

    #[test]
    fn reports_without_a_log_export_only_the_report() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let store = CrashStore::open(dir.path().join("crashes")).expect("open store");
        let missing = SessionLog::new(dir.path().join("missing.log"));
        let id = store
            .write_with_log(
                &report(10, CrashSource::Rust(RustCrashSource::UncleanShutdown)),
                Some(&missing),
            )
            .expect("write");

        let exported = store
            .export(&id, &dir.path().join("exported.json"))
            .expect("export");
        assert_eq!(exported, None);
    }

    #[test]
    fn reports_written_before_distribution_still_load() {
        let mut value = serde_json::to_value(report(
            10,
            CrashSource::Rust(RustCrashSource::UncleanShutdown),
        ))
        .expect("encode");
        value
            .as_object_mut()
            .expect("report object")
            .remove("distribution");
        let decoded: CrashReport = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded.distribution, "");
    }

    #[test]
    fn codes_are_stable() {
        assert_eq!(RustCrashSource::UncleanShutdown.code(), 1002);
        assert_eq!(
            FlutterCrashSource::FrameworkError {
                library: None,
                message: String::new(),
                stack: None,
            }
            .code(),
            2001
        );
    }
}
