/// Restore the default SIGPIPE behavior so `clearsys ... | head` exits cleanly
/// instead of panicking when stdout is closed early.
pub fn reset_sigpipe() {
    // SAFETY: installing SIG_DFL for SIGPIPE has no memory-safety preconditions.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}
