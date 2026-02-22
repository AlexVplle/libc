use crate::types::c_int;

/// Read the file descriptor flags.
pub const F_GETFD: c_int = 1;

/// Set the file descriptor flags.
pub const F_SETFD: c_int = 2;

/// Close the file descriptor on exec.
pub const FD_CLOEXEC: c_int = 1;

unsafe extern "C" {
    /// Manipulate a file descriptor. Returns `-1` on error.
    pub fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kqueue::kqueue;
    use crate::unistd::close;

    #[test]
    fn fcntl_getfd_returns_flags() {
        let kqueue_fd: c_int = unsafe { kqueue() };
        assert!(kqueue_fd >= 0);

        let fd_flags: c_int = unsafe { fcntl(kqueue_fd, F_GETFD) };
        assert!(fd_flags >= 0);

        unsafe { close(kqueue_fd) };
    }

    #[test]
    fn fcntl_setfd_cloexec() {
        let kqueue_fd: c_int = unsafe { kqueue() };
        assert!(kqueue_fd >= 0);

        let fd_flags: c_int = unsafe { fcntl(kqueue_fd, F_GETFD) };
        let result: c_int = unsafe { fcntl(kqueue_fd, F_SETFD, fd_flags | FD_CLOEXEC) };
        assert_eq!(result, 0);

        let fd_flags_after: c_int = unsafe { fcntl(kqueue_fd, F_GETFD) };
        assert_eq!(fd_flags_after & FD_CLOEXEC, FD_CLOEXEC);

        unsafe { close(kqueue_fd) };
    }
}
