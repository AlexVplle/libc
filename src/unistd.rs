use crate::types::c_int;

unsafe extern "C" {
    /// Close a file descriptor. Returns `0` on success, `-1` on error.
    pub fn close(fd: c_int) -> c_int;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kqueue::kqueue;

    #[test]
    fn close_returns_success() {
        let kqueue_fd: c_int = unsafe { kqueue() };
        assert!(kqueue_fd >= 0);

        let result: c_int = unsafe { close(kqueue_fd) };
        assert_eq!(result, 0);
    }
}
