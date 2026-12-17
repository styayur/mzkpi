//! Coordinate only authorized Jamendo playback. No library, URL, or key on disk.
use crate::Result;
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

fn root() -> Option<PathBuf> {
    let absolute = |key| {
        env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    #[cfg(windows)]
    let base = absolute("LOCALAPPDATA");
    #[cfg(not(windows))]
    let base =
        absolute("XDG_STATE_HOME").or_else(|| absolute("HOME").map(|p| p.join(".local/state")));
    base.map(|p| p.join("mzkpi"))
}

fn millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

// Never truncate an existing file. The OS closes the lock on process exit.
pub struct Permit {
    _lock: File,
    deadline: PathBuf,
}
impl Permit {
    pub fn enter() -> Result<Option<Self>> {
        match root() {
            Some(path) => Self::acquire(&path, millis()),
            None => Ok(None),
        }
    }
    fn acquire(dir: &Path, now: u128) -> Result<Option<Self>> {
        if fs::create_dir_all(dir).is_err() || !fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir())
        {
            return Ok(None);
        }
        let path = dir.join("jamendo.lock");
        if fs::symlink_metadata(&path).is_ok_and(|m| !m.is_file()) {
            return Ok(None);
        }
        let Ok(file) = OpenOptions::new()
            .read(true)
            .write(true)
            .truncate(false)
            .create(true)
            .open(path)
        else {
            return Ok(None);
        };
        match file.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => return Err("Jamendo request already in progress"),
            Err(fs::TryLockError::Error(_)) => return Ok(None),
        }
        let deadline = dir.join("jamendo.until");
        if fs::symlink_metadata(&deadline).is_ok_and(|m| m.is_file() && m.len() <= 32)
            && let Ok(f) = File::open(&deadline)
        {
            let mut data = String::new();
            if f.take(33).read_to_string(&mut data).is_ok()
                && let Ok(end) = data.parse::<u128>()
                && (1..=60_000).contains(&end.saturating_sub(now))
            {
                return Err(
                    "Jamendo cooling down after network failure or rate limit, try local playback",
                );
            }
        }
        // Ignore invalid and implausibly distant timestamps, including clock rollback.
        let _ = fs::remove_file(&deadline);
        Ok(Some(Self {
            _lock: file,
            deadline,
        }))
    }
    pub fn hold(&self, seconds: u64) {
        self.record(millis() + u128::from(seconds) * 1000)
    }
    fn record(&self, end: u128) {
        if let Ok(mut f) = File::create_new(&self.deadline) {
            let _ = write!(f, "{end}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exclusive_until_exit_then_expire_and_recover() {
        let d = tempfile::tempdir().unwrap();
        let open = |t| Permit::acquire(d.path(), t);
        let guard = open(100).unwrap().unwrap();
        assert!(open(100).is_err());
        guard.record(60_100);
        drop(guard);
        assert!(open(100).is_err());
        assert!(open(60_099).is_err());
        drop(open(60_100).unwrap().unwrap());
        for invalid in ["broken", "999999999999999999999999999999", "0"] {
            fs::write(d.path().join("jamendo.until"), invalid).unwrap();
            drop(open(100).unwrap().unwrap());
        }
    }
}
