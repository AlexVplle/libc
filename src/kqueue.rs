use crate::types::{c_int, c_long, c_void, uintptr_t, intptr_t, time_t};

pub const EVFILT_READ: i16 = -1;
pub const EVFILT_WRITE: i16 = -2;
pub const EVFILT_TIMER: i16 = -7;
pub const EVFILT_SIGNAL: i16 = -6;
pub const EVFILT_PROC: i16 = -5;

pub const EV_ADD: u16 = 0x0001;
pub const EV_DELETE: u16 = 0x0002;
pub const EV_ENABLE: u16 = 0x0004;
pub const EV_DISABLE: u16 = 0x0008;
pub const EV_ONESHOT: u16 = 0x0010;
pub const EV_CLEAR: u16 = 0x0020;
pub const EV_EOF: u16 = 0x8000;
pub const EV_ERROR: u16 = 0x4000;

#[repr(C)]
pub struct kevent {
    pub ident: uintptr_t,
    pub filter: i16,
    pub flags: u16,
    pub fflags: u32,
    pub data: intptr_t,
    pub udata: *mut c_void,
}

#[repr(C)]
pub struct timespec {
    pub tv_sec: time_t,
    pub tv_nsec: c_long,
}

unsafe extern "C" {
    pub fn kqueue() -> c_int;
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
