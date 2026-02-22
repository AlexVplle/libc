use crate::types::{c_int, c_long, c_void, uintptr_t, intptr_t, time_t};

/// Returns when data is available to read.
pub const EVFILT_READ: i16 = -1;

/// Returns when it is possible to write data.
pub const EVFILT_WRITE: i16 = -2;

/// Fires after a timeout expressed in milliseconds (`data` field).
pub const EVFILT_TIMER: i16 = -7;

/// Returns when the process receives a signal.
pub const EVFILT_SIGNAL: i16 = -6;

/// Returns on process state changes (exit, fork, exec).
pub const EVFILT_PROC: i16 = -5;

/// Add the event to the kqueue.
pub const EV_ADD: u16 = 0x0001;

/// Remove the event from the kqueue.
pub const EV_DELETE: u16 = 0x0002;

/// Enable the event so it can be returned by `kevent`.
pub const EV_ENABLE: u16 = 0x0004;

/// Disable the event without removing it.
pub const EV_DISABLE: u16 = 0x0008;

/// Fire once then automatically remove the event.
pub const EV_ONESHOT: u16 = 0x0010;

/// Reset the event state after it is returned (edge-triggered).
pub const EV_CLEAR: u16 = 0x0020;

/// The other end of the connection was closed.
pub const EV_EOF: u16 = 0x8000;

/// An error occurred — the errno is stored in `data`.
pub const EV_ERROR: u16 = 0x4000;

/// A kernel event. Passed to and returned from `kevent`.
#[repr(C)]
pub struct kevent {
    /// Identifier for the event.
    pub ident: uintptr_t,
    /// Filter type (`EVFILT_READ`, `EVFILT_WRITE`, `EVFILT_TIMER`, `EVFILT_SIGNAL`, `EVFILT_PROC`).
    pub filter: i16,
    /// Action flags (`EV_ADD`, `EV_DELETE`, `EV_ENABLE`, `EV_DISABLE`, `EV_ONESHOT`, `EV_CLEAR`).
    pub flags: u16,
    /// Filter-specific flags.
    pub fflags: u32,
    /// Filter-specific data.
    pub data: intptr_t,
    /// Token associated with this event.
    pub udata: *mut c_void,
}

/// A time interval split into seconds and nanoseconds.
#[repr(C)]
pub struct timespec {
    /// Seconds.
    pub tv_sec: time_t,
    /// Nanoseconds.
    pub tv_nsec: c_long,
}

unsafe extern "C" {
    /// Create a new kernel event queue. Returns a file descriptor or `-1` on error.
    pub fn kqueue() -> c_int;

    /// Register events and/or retrieve pending events from a kqueue.
    /// Returns the number of events placed in `eventlist`, or `-1` on error.
    pub fn kevent(
        kq: c_int,
        changelist: *const kevent,
        nchanges: c_int,
        eventlist: *mut kevent,
        nevents: c_int,
        timeout: *const timespec,
    ) -> c_int;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unistd::close;

    #[test]
    fn kqueue_returns_valid_fd() {
        let kqueue_fd: c_int = unsafe { kqueue() };
        assert!(kqueue_fd >= 0);
        unsafe { close(kqueue_fd) };
    }

    #[test]
    fn kevent_registers_timer_without_error() {
        let kqueue_fd: c_int = unsafe { kqueue() };
        assert!(kqueue_fd >= 0);

        let change: kevent = kevent {
            ident: 1,
            filter: EVFILT_TIMER,
            flags: EV_ADD | EV_ONESHOT,
            fflags: 0,
            data: 1,
            udata: std::ptr::null_mut(),
        };

        let result: c_int = unsafe {
            kevent(kqueue_fd, &change, 1, std::ptr::null_mut(), 0, std::ptr::null())
        };
        assert!(result >= 0);

        unsafe { close(kqueue_fd) };
    }
}
