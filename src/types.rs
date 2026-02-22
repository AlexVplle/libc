/// Equivalent of C `int`.
pub type c_int = i32;

/// Equivalent of C `long`.
pub type c_long = i64;

/// Equivalent of C `void`.
pub type c_void = std::ffi::c_void;

/// Equivalent of C `uintptr_t` — unsigned integer the size of a pointer.
pub type uintptr_t = usize;

/// Equivalent of C `intptr_t` — signed integer the size of a pointer.
pub type intptr_t = isize;

/// Equivalent of C `time_t` — seconds since the Unix epoch.
pub type time_t = i64;
