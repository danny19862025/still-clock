//! One clock per user. Starting Still again asks the running clock to unlock and open Settings.
//! The lock and socket are the ones the C# edition uses, so the two never run together.
use std::{fs::{self, File}, io::{Read, Write}, os::unix::{fs::PermissionsExt, net::{UnixListener, UnixStream}}, path::{Path, PathBuf}, time::Duration};

pub fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|d| d.is_dir()).unwrap_or_else(std::env::temp_dir)
}

/// Holds the lock while the clock runs; the system releases it even after a crash.
pub struct Instance {
    lock: File,
    socket: PathBuf,
}

pub fn acquire(dir: &Path) -> Option<Instance> {
    let lock = File::options().read(true).write(true).create(true).truncate(false).open(dir.join("still.lock")).ok()?;
    lock.try_lock().ok()?;
    Some(Instance { lock, socket: dir.join("still.sock") })
}

impl Instance {
    /// Calls `f` for each message from a second launch.
    pub fn listen(&self, f: impl Fn(&str) + Send + 'static) {
        let _ = fs::remove_file(&self.socket); // left behind by a crash
        let Ok(listener) = UnixListener::bind(&self.socket) else { return };
        let _ = fs::set_permissions(&self.socket, fs::Permissions::from_mode(0o600));
        let _ = crate::small_thread("instance", move || {
            for mut client in listener.incoming().flatten() {
                let _ = client.set_read_timeout(Some(Duration::from_secs(1)));
                let mut buffer = [0; 64];
                let read = client.read(&mut buffer).unwrap_or(0);
                let message = String::from_utf8_lossy(&buffer[..read]).trim().to_string();
                if !message.is_empty() { f(&message); }
            }
        });
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.socket);
        // Closing the file is not enough: a program being started at this moment briefly shares it.
        let _ = self.lock.unlock();
    }
}

/// Tells the running clock something; false if none answers.
pub fn signal(dir: &Path, message: &str) -> bool {
    UnixStream::connect(dir.join("still.sock")).and_then(|mut s| s.write_all(format!("{message}\n").as_bytes())).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("still-instance-{name}-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn only_one_clock_and_a_second_launch_reaches_it() {
        let d = dir("one");
        let first = acquire(&d).unwrap();
        assert!(acquire(&d).is_none());
        let (tx, rx) = mpsc::channel();
        first.listen(move |m| tx.send(m.to_string()).unwrap());
        assert!(signal(&d, "show"));
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), "show");
        drop(first);
        assert!(!d.join("still.sock").exists() && acquire(&d).is_some());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_socket_left_by_a_crash_is_replaced() {
        let d = dir("stale");
        drop(UnixListener::bind(d.join("still.sock")).unwrap());
        assert!(!signal(&d, "show"));
        let (tx, rx) = mpsc::channel();
        let clock = acquire(&d).unwrap();
        clock.listen(move |m| tx.send(m.to_string()).unwrap());
        assert!(signal(&d, "show") && rx.recv_timeout(Duration::from_secs(2)).is_ok());
        drop(clock);
        fs::remove_dir_all(d).unwrap();
    }
}
