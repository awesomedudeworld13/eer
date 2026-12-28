//! Where an editor waits for the program that it debugs.

use std::path::PathBuf;

#[cfg(unix)]
pub struct Listener {
    pub place: PathBuf,
    socket: std::os::unix::net::UnixListener,
}

#[cfg(unix)]
impl Listener {
    pub fn new(name: &str) -> Listener {
        let place = std::env::temp_dir().join(name);
        let _ = std::fs::remove_file(&place);
        let socket = std::os::unix::net::UnixListener::bind(&place).unwrap();
        Listener { place, socket }
    }
    pub fn accept(self) -> std::os::unix::net::UnixStream {
        let (socket, _) = self.socket.accept().unwrap();
        let _ = std::fs::remove_file(&self.place);
        socket.set_read_timeout(Some(std::time::Duration::from_secs(60))).unwrap();
        socket
    }
}

/// A named pipe.
#[cfg(windows)]
pub struct Listener {
    pub place: PathBuf,
    pipe: std::fs::File,
}

#[cfg(windows)]
impl Listener {
    pub fn new(name: &str) -> Listener {
        use std::os::windows::{ffi::OsStrExt, io::FromRawHandle};
        extern "system" {
            fn CreateNamedPipeW(
                name: *const u16, mode: u32, kind: u32, most: u32, out: u32, input: u32, wait: u32, security: *const u8,
            ) -> *mut std::ffi::c_void;
        }
        const BOTH_DIRECTIONS: u32 = 3;
        let place = PathBuf::from(format!(r"\\.\pipe\{name}"));
        let wide: Vec<u16> = place.as_os_str().encode_wide().chain([0]).collect();
        let handle = unsafe { CreateNamedPipeW(wide.as_ptr(), BOTH_DIRECTIONS, 0, 1, 1 << 16, 1 << 16, 0, std::ptr::null()) };
        assert!(handle as isize != -1, "{}", std::io::Error::last_os_error());
        Listener { place, pipe: unsafe { std::fs::File::from_raw_handle(handle) } }
    }
    pub fn accept(self) -> std::fs::File {
        use std::os::windows::io::AsRawHandle;
        extern "system" {
            fn ConnectNamedPipe(pipe: *mut std::ffi::c_void, overlapped: *mut u8) -> i32;
        }
        const ERROR_PIPE_CONNECTED: i32 = 535; // the program was faster
        let ok = unsafe { ConnectNamedPipe(self.pipe.as_raw_handle(), std::ptr::null_mut()) };
        let error = std::io::Error::last_os_error();
        assert!(ok != 0 || error.raw_os_error() == Some(ERROR_PIPE_CONNECTED), "{error}");
        self.pipe
    }
}
