use std::{
    ffi::OsString,
    fs::{File, create_dir_all, remove_file, rename},
    io::{BufWriter, ErrorKind, Result as IoResult, Write, copy},
    path::{Path, PathBuf},
};

/// Bytes written to one segment of the session log before it is rotated. The log keeps the
/// current segment and the one before it, so it never grows past twice this size.
pub const MAX_SESSION_LOG_SEGMENT_BYTES: u64 = 2 * 1024 * 1024;

/// Location of the log of the running session: a current segment plus, once it has been
/// rotated, the segment before it (`<file>.1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionLog {
    path: PathBuf,
}

impl SessionLog {
    /// Uses `path` for the current segment.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Current segment.
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn rotated_path(&self) -> PathBuf {
        let mut name = OsString::from(self.path.as_os_str());
        name.push(".1");
        PathBuf::from(name)
    }

    /// Writes both segments, oldest first, into `destination`. Returns `false`, without creating
    /// `destination`, when there is no log.
    pub fn copy_to(&self, destination: &Path) -> IoResult<bool> {
        let mut segments = Vec::with_capacity(2);
        for path in [self.rotated_path(), self.path.clone()] {
            match File::open(&path) {
                Ok(file) => segments.push(file),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        if segments.is_empty() {
            return Ok(false);
        }
        let mut output = BufWriter::new(File::create(destination)?);
        for mut segment in segments {
            copy(&mut segment, &mut output)?;
        }
        output.flush()?;
        Ok(true)
    }

    /// Moves the log an earlier session left behind into `destination` and deletes its
    /// segments, so the next writer starts empty. A stale `destination` is replaced, or removed
    /// when there is no log. Returns whether a log was moved.
    pub fn retire_to(&self, destination: &Path) -> IoResult<bool> {
        remove_if_present(destination)?;
        let moved = self.copy_to(destination)?;
        remove_if_present(&self.rotated_path())?;
        remove_if_present(&self.path)?;
        Ok(moved)
    }
}

/// Appends lines to a [`SessionLog`], rotating the current segment once it reaches its size
/// limit.
#[derive(Debug)]
pub struct SessionLogWriter {
    log: SessionLog,
    file: BufWriter<File>,
    written: u64,
    segment_limit: u64,
}

impl SessionLogWriter {
    /// Creates the directory when missing and truncates the current segment.
    pub fn create(log: SessionLog) -> IoResult<Self> {
        Self::with_segment_limit(log, MAX_SESSION_LOG_SEGMENT_BYTES)
    }

    fn with_segment_limit(log: SessionLog, segment_limit: u64) -> IoResult<Self> {
        if let Some(parent) = log.path.parent() {
            create_dir_all(parent)?;
        }
        let file = BufWriter::new(File::create(&log.path)?);
        Ok(Self {
            log,
            file,
            written: 0,
            segment_limit,
        })
    }

    /// Log this writer appends to.
    pub fn log(&self) -> &SessionLog {
        &self.log
    }

    /// Appends `line` and a newline. Call [`Self::flush`] to make it visible to readers.
    pub fn write_line(&mut self, line: &str) -> IoResult<()> {
        if self.written >= self.segment_limit {
            self.rotate()?;
        }
        self.file.write_all(line.as_bytes())?;
        self.file.write_all(b"\n")?;
        let length = u64::try_from(line.len()).unwrap_or(u64::MAX);
        self.written = self.written.saturating_add(length).saturating_add(1);
        Ok(())
    }

    /// Writes buffered lines to the file.
    pub fn flush(&mut self) -> IoResult<()> {
        self.file.flush()
    }

    fn rotate(&mut self) -> IoResult<()> {
        self.file.flush()?;
        rename(&self.log.path, self.log.rotated_path())?;
        self.file = BufWriter::new(File::create(&self.log.path)?);
        self.written = 0;
        Ok(())
    }
}

fn remove_if_present(path: &Path) -> IoResult<()> {
    match remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "session log tests fail immediately when temporary files cannot be used"
)]
mod tests {
    use std::fs::read_to_string;

    use super::*;

    #[test]
    fn copy_joins_rotated_and_current_segments_in_order() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let log = SessionLog::new(dir.path().join("logs").join("session.log"));
        let mut writer = SessionLogWriter::with_segment_limit(log.clone(), 8).expect("create");
        for line in ["first line", "second line", "third line"] {
            writer.write_line(line).expect("write");
        }
        writer.flush().expect("flush");

        let copy = dir.path().join("copy.log");
        assert!(log.copy_to(&copy).expect("copy"));
        // The third line rotated "second line" away and "first line" with it: two segments.
        assert_eq!(
            read_to_string(&copy).expect("read"),
            "second line\nthird line\n"
        );
    }

    #[test]
    fn retire_moves_the_log_and_leaves_nothing_behind() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let log = SessionLog::new(dir.path().join("session.log"));
        let previous = dir.path().join("previous-session.log");

        assert!(!log.retire_to(&previous).expect("retire without a log"));
        assert!(!previous.exists());

        let mut writer = SessionLogWriter::create(log.clone()).expect("create");
        writer.write_line("crashed here").expect("write");
        writer.flush().expect("flush");
        drop(writer);

        assert!(log.retire_to(&previous).expect("retire"));
        assert_eq!(read_to_string(&previous).expect("read"), "crashed here\n");
        assert!(!log.path().exists());
        assert!(!log.copy_to(&dir.path().join("none.log")).expect("copy"));

        assert!(!log.retire_to(&previous).expect("retire again"));
        assert!(!previous.exists(), "a stale previous log is removed");
    }
}
