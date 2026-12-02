//! Local, per-user IPC. The OS releases the instance lock when the process exits.
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const MAX_REQUEST: usize = 1024 * 1024;
const MAGIC: &[u8] = b"ArkhPad-IPC-1\0";
const POLL: Duration = Duration::from_millis(200);

pub enum Launch {
    Primary(Instance, Vec<PathBuf>),
    Forwarded,
}

pub struct Instance {
    // Never unlink this file: a second process could otherwise lock a different inode.
    _lock: File,
    dir: PathBuf,
    pending: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    watcher: Option<JoinHandle<()>>,
}

impl Instance {
    pub fn launch(paths: Vec<PathBuf>) -> io::Result<Launch> {
        let config = super::preferences::config_path()
            .ok_or_else(|| io::Error::other("Diretório de configuração indisponível"))?;
        let dir = config.with_file_name("instance-v1");
        Self::launch_at(&dir, paths)
    }

    fn launch_at(dir: &Path, paths: Vec<PathBuf>) -> io::Result<Launch> {
        private_dir(dir)?;
        // Resolve paths in the launching process, not in the existing GUI process.
        let paths = paths
            .into_iter()
            .map(std::path::absolute)
            .collect::<io::Result<Vec<_>>>()?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("instance.lock"))?;
        match lock.try_lock() {
            Ok(()) => return Ok(Launch::Primary(Self::new(dir, lock), paths)),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(error)) => return Err(error),
        }

        let request = publish(dir, &paths)?;
        // Give a closing primary a chance to release its lock. If it does, take
        // over only if our request is still waiting. Otherwise it was received.
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if !request.try_exists()? {
                return Ok(Launch::Forwarded);
            }
            match lock.try_lock() {
                Ok(()) => {
                    if !request.try_exists()? {
                        return Ok(Launch::Forwarded);
                    }
                    // The request is already in the inbox; do not enqueue twice.
                    return Ok(Launch::Primary(Self::new(dir, lock), Vec::new()));
                }
                Err(TryLockError::WouldBlock) => {}
                Err(TryLockError::Error(error)) => return Err(error),
            }
            if Instant::now() >= deadline {
                // A busy primary (e.g. a native save dialog) can receive it later.
                // The complete request remains on disk until acknowledged.
                return Ok(Launch::Forwarded);
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn new(dir: &Path, lock: File) -> Self {
        Self {
            _lock: lock,
            dir: dir.to_owned(),
            pending: Arc::new(AtomicBool::new(false)),
            stop: Arc::new(AtomicBool::new(false)),
            watcher: None,
        }
    }

    // The watcher never reads documents or touches the UI. It only wakes the
    // event loop, including while the main window is minimized or occluded.
    pub fn watch(&mut self, wake: impl Fn() + Send + 'static) -> io::Result<()> {
        let dir = self.dir.clone();
        let pending = Arc::clone(&self.pending);
        let stop = Arc::clone(&self.stop);
        self.watcher = Some(thread::Builder::new().name("arkhpad-ipc".into()).spawn(
            move || {
                while !stop.load(Ordering::Relaxed) {
                    if matches!(request_paths(&dir), Ok(paths) if !paths.is_empty()) {
                        pending.store(true, Ordering::Release);
                        wake();
                    }
                    thread::sleep(POLL);
                }
            },
        )?);
        Ok(())
    }

    pub fn pending(&self) -> bool {
        self.pending.load(Ordering::Acquire)
    }

    pub fn receive(&self) -> io::Result<Vec<(PathBuf, Vec<PathBuf>)>> {
        self.pending.store(false, Ordering::Release);
        let mut requests = Vec::new();
        for request in request_paths(&self.dir)? {
            let result = read_request(&request);
            match result {
                Ok(paths) => requests.push((request, paths)),
                Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                    eprintln!("ArkhPad: solicitação IPC inválida: {error}");
                    // Quarantine malformed input instead of retrying forever.
                    if let Err(error) = fs::rename(&request, request.with_extension("invalid")) {
                        eprintln!("ArkhPad: erro ao isolar solicitação: {error}");
                    }
                }
                Err(error) => eprintln!("ArkhPad: erro ao ler solicitação IPC: {error}"),
            }
        }
        Ok(requests)
    }

    pub fn acknowledge(&self, request: &Path) -> io::Result<()> {
        fs::remove_file(request)
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(watcher) = self.watcher.take() {
            let _ = watcher.join();
        }
        // The OS releases _lock automatically after the watcher has stopped.
    }
}

fn private_dir(dir: &Path) -> io::Result<()> {
    let parent = dir
        .parent()
        .ok_or_else(|| io::Error::other("IPC path inválido"))?;
    fs::create_dir_all(parent)?;
    #[cfg(unix)]
    let builder = {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        builder
    };
    #[cfg(not(unix))]
    let builder = fs::DirBuilder::new();
    match builder.create(dir) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let metadata = fs::symlink_metadata(dir)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(io::Error::other("Diretório IPC inválido"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err(io::Error::other("O diretório IPC deve ter permissão 0700"));
        }
    }
    Ok(())
}

fn request_paths(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "request") && entry.file_type()?.is_file() {
            paths.push(path);
        }
    }
    paths.sort_unstable();
    Ok(paths)
}

fn publish(dir: &Path, paths: &[PathBuf]) -> io::Result<PathBuf> {
    let data = encode(paths)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    for attempt in 0..100 {
        let name = format!("{stamp:039}-{}-{attempt}", std::process::id());
        let temporary = dir.join(format!("{name}.tmp"));
        let request = dir.join(format!("{name}.request"));
        if request.try_exists()? {
            continue;
        }
        let mut file = match File::create_new(&temporary) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        let result = file.write_all(&data).and_then(|()| file.sync_all());
        drop(file);
        // Publish only complete requests; partial .tmp files are never consumed.
        let result = result.and_then(|()| fs::rename(&temporary, &request));
        if let Err(error) = result {
            let _ = fs::remove_file(&temporary);
            return Err(error);
        }
        return Ok(request);
    }
    Err(io::Error::other("Não foi possível criar solicitação IPC"))
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Formato de solicitação IPC inválido",
    )
}

fn encode(paths: &[PathBuf]) -> io::Result<Vec<u8>> {
    let mut data = MAGIC.to_vec();
    for path in paths {
        let bytes = path_bytes(path);
        if bytes.is_empty() || bytes.len() > MAX_REQUEST.saturating_sub(data.len() + 4) {
            return Err(invalid());
        }
        let len = u32::try_from(bytes.len()).map_err(|_| invalid())?;
        data.extend_from_slice(&len.to_le_bytes());
        data.extend_from_slice(&bytes);
    }
    Ok(data)
}

fn decode(data: &[u8]) -> io::Result<Vec<PathBuf>> {
    if data.len() > MAX_REQUEST {
        return Err(invalid());
    }
    let mut bytes = data.strip_prefix(MAGIC).ok_or_else(invalid)?;
    let mut paths = Vec::new();
    while !bytes.is_empty() {
        let length = bytes.get(..4).ok_or_else(invalid)?;
        let length = u32::from_le_bytes(length.try_into().map_err(|_| invalid())?) as usize;
        if length == 0 || length > bytes.len() - 4 {
            return Err(invalid());
        }
        let path = bytes_path(&bytes[4..4 + length])?;
        if !path.is_absolute() {
            return Err(invalid());
        }
        paths.push(path);
        bytes = &bytes[4 + length..];
    }
    Ok(paths)
}

fn read_request(path: &Path) -> io::Result<Vec<PathBuf>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_REQUEST as u64 + 1)
        .read_to_end(&mut bytes)?;
    decode(&bytes)
}

#[cfg(unix)]
fn path_bytes(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().to_vec()
}

#[cfg(unix)]
fn bytes_path(bytes: &[u8]) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    if bytes.contains(&0) {
        return Err(invalid());
    }
    Ok(PathBuf::from(std::ffi::OsString::from_vec(bytes.to_vec())))
}

#[cfg(windows)]
fn path_bytes(path: &Path) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect()
}

#[cfg(windows)]
fn bytes_path(bytes: &[u8]) -> io::Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    let (pairs, []) = bytes.as_chunks::<2>() else {
        return Err(invalid());
    };
    let units: Vec<u16> = pairs.iter().copied().map(u16::from_le_bytes).collect();
    if units.contains(&0) {
        return Err(invalid());
    }
    Ok(PathBuf::from(std::ffi::OsString::from_wide(&units)))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestDir(PathBuf);
    impl TestDir {
        fn new() -> io::Result<Self> {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(io::Error::other)?
                .as_nanos();
            let dir =
                std::env::temp_dir().join(format!("arkhpad-ipc-{}-{stamp}", std::process::id()));
            private_dir(&dir)?;
            Ok(Self(dir))
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn protocol_round_trip_and_rejects_truncation() -> io::Result<()> {
        let paths = vec![
            std::path::absolute("Olá mundo.txt")?,
            std::path::absolute("notas.md")?,
        ];
        let data = encode(&paths)?;
        assert_eq!(decode(&data)?, paths);
        assert!(decode(&data[..data.len() - 1]).is_err());
        assert!(decode(b"wrong").is_err());
        assert!(decode(&encode(&[])?)?.is_empty());
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn windows_path_codec_preserves_wide_units_and_rejects_invalid_bytes() -> io::Result<()> {
        use std::os::windows::ffi::OsStringExt;

        // Include a surrogate pair and an unpaired surrogate (valid in Windows OsString).
        let units = [0x0041, 0xd83d, 0xde00, 0xd800];
        let path = PathBuf::from(std::ffi::OsString::from_wide(&units));
        let bytes = path_bytes(&path);
        assert_eq!(bytes, [0x41, 0, 0x3d, 0xd8, 0, 0xde, 0, 0xd8]);
        assert_eq!(bytes_path(&bytes)?, path);
        assert!(bytes_path(&bytes[..bytes.len() - 1]).is_err());
        assert!(bytes_path(&[0x41, 0, 0, 0]).is_err());
        Ok(())
    }

    #[test]
    fn forwards_to_primary_and_releases_lock_on_exit() -> io::Result<()> {
        let dir = TestDir::new()?;
        let Launch::Primary(primary, _) = Instance::launch_at(&dir.0, Vec::new())? else {
            panic!("first launch must be primary");
        };
        let path = std::path::absolute("Olá mundo.txt")?;
        let thread_dir = dir.0.clone();
        let thread_path = path.clone();
        let client = thread::spawn(move || Instance::launch_at(&thread_dir, vec![thread_path]));
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let requests = primary.receive()?;
            if let Some((request, paths)) = requests.first() {
                assert_eq!(paths.as_slice(), std::slice::from_ref(&path));
                primary.acknowledge(request)?;
                break;
            }
            assert!(Instant::now() < deadline, "IPC request did not arrive");
            thread::sleep(Duration::from_millis(20));
        }
        assert!(matches!(
            client.join().expect("client panicked")?,
            Launch::Forwarded
        ));
        assert!(primary.receive()?.is_empty());
        drop(primary);
        assert!(matches!(
            Instance::launch_at(&dir.0, Vec::new())?,
            Launch::Primary(..)
        ));
        Ok(())
    }

    #[test]
    fn pending_requests_survive_primary_exit_and_ignore_partial_files() -> io::Result<()> {
        let dir = TestDir::new()?;
        let Launch::Primary(primary, _) = Instance::launch_at(&dir.0, Vec::new())? else {
            panic!("first launch must be primary");
        };
        fs::write(dir.0.join("incomplete.tmp"), b"partial")?;
        let path = std::path::absolute("notas.txt")?;
        publish(&dir.0, std::slice::from_ref(&path))?;
        drop(primary);
        let Launch::Primary(primary, _) = Instance::launch_at(&dir.0, Vec::new())? else {
            panic!("lock must be released");
        };
        let requests = primary.receive()?;
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].1, vec![path]);
        primary.acknowledge(&requests[0].0)?;
        assert!(primary.receive()?.is_empty());
        Ok(())
    }
}
