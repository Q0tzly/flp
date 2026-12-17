//! The libc-less linux build of flp.
//!
//! No std, no libc, no crt: the binary's entry point is our own `_start`,
//! arguments are read straight off the initial stack, canonicalization is
//! `openat(O_PATH)` plus a readlink of `/proc/self/fd`, and output is a
//! raw `write(2)`. Everything the portable implementation gets from the
//! Rust runtime and the C library is reimplemented here — argument
//! parsing, the help text, tty detection, NO_COLOR, errno strings.

#![no_std]
#![no_main]

use core::arch::asm;

const AT_FDCWD: usize = -100isize as usize;
const O_PATH: usize = 0o10000000;
const O_CLOEXEC: usize = 0o2000000;
const TCGETS: usize = 0x5401;

const NAME: &str = "flp";
const VERSION: &str = env!("CARGO_PKG_VERSION");

// ---------------------------------------------------------------- syscalls

#[cfg(target_arch = "x86_64")]
mod sys {
    use core::arch::asm;

    pub const WRITE: usize = 1;
    pub const IOCTL: usize = 16;
    pub const OPENAT: usize = 257;
    pub const READLINKAT: usize = 267;

    #[inline(always)]
    pub unsafe fn syscall3(n: usize, a1: usize, a2: usize, a3: usize) -> isize {
        let ret: isize;
        unsafe {
            asm!("syscall", inlateout("rax") n => ret, in("rdi") a1, in("rsi") a2,
                 in("rdx") a3, out("rcx") _, out("r11") _,
                 options(nostack, preserves_flags));
        }
        ret
    }

    #[inline(always)]
    pub unsafe fn syscall4(n: usize, a1: usize, a2: usize, a3: usize, a4: usize) -> isize {
        let ret: isize;
        unsafe {
            asm!("syscall", inlateout("rax") n => ret, in("rdi") a1, in("rsi") a2,
                 in("rdx") a3, in("r10") a4, out("rcx") _, out("r11") _,
                 options(nostack, preserves_flags));
        }
        ret
    }

    core::arch::global_asm!(
        ".global _start",
        "_start:",
        "mov rdi, rsp",
        "xor ebp, ebp",
        "call flp_start",
    );
}

#[cfg(target_arch = "aarch64")]
mod sys {
    use core::arch::asm;

    pub const WRITE: usize = 64;
    pub const IOCTL: usize = 29;
    pub const OPENAT: usize = 56;
    pub const READLINKAT: usize = 78;

    #[inline(always)]
    pub unsafe fn syscall3(n: usize, a1: usize, a2: usize, a3: usize) -> isize {
        let ret: isize;
        unsafe {
            asm!("svc #0", inlateout("x8") n => _, inlateout("x0") a1 => ret,
                 in("x1") a2, in("x2") a3, options(nostack, preserves_flags));
        }
        ret
    }

    #[inline(always)]
    pub unsafe fn syscall4(n: usize, a1: usize, a2: usize, a3: usize, a4: usize) -> isize {
        let ret: isize;
        unsafe {
            asm!("svc #0", inlateout("x8") n => _, inlateout("x0") a1 => ret,
                 in("x1") a2, in("x2") a3, in("x3") a4,
                 options(nostack, preserves_flags));
        }
        ret
    }

    core::arch::global_asm!(".global _start", "_start:", "mov x0, sp", "bl flp_start",);
}

// ------------------------------------------------------------ byte strings

fn strlen(mut p: *const u8) -> usize {
    let start = p;
    unsafe {
        while *p != 0 {
            p = p.add(1);
        }
    }
    p as usize - start as usize
}

fn bytes_eq(a: *const u8, b: &[u8]) -> bool {
    unsafe {
        for (i, &want) in b.iter().enumerate() {
            if *a.add(i) != want {
                return false;
            }
        }
        *a.add(b.len()) == 0
    }
}

// ------------------------------------------------------------------ output

struct Out {
    buf: [u8; 4608],
    len: usize,
}

impl Out {
    fn new() -> Self {
        Out {
            buf: [0; 4608],
            len: 0,
        }
    }
    fn push(&mut self, s: &[u8]) {
        self.buf[self.len..self.len + s.len()].copy_from_slice(s);
        self.len += s.len();
    }
    fn push_str(&mut self, s: &str) {
        self.push(s.as_bytes());
    }
    fn push_cstr(&mut self, p: *const u8) {
        let len = strlen(p);
        unsafe { self.push(core::slice::from_raw_parts(p, len)) };
    }
    fn push_usize(&mut self, mut n: usize) {
        let mut digits = [0u8; 20];
        let mut i = digits.len();
        loop {
            i -= 1;
            digits[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        self.push(&digits[i..]);
    }
    fn flush(&self, fd: usize) {
        let mut written = 0;
        while written < self.len {
            let n = unsafe {
                sys::syscall3(
                    sys::WRITE,
                    fd,
                    self.buf[written..].as_ptr() as usize,
                    self.len - written,
                )
            };
            if n <= 0 {
                break;
            }
            written += n as usize;
        }
    }
}

// ------------------------------------------------------------------ errors

fn errno_text(n: usize) -> &'static str {
    match n {
        2 => "No such file or directory",
        13 => "Permission denied",
        20 => "Not a directory",
        21 => "Is a directory",
        36 => "File name too long",
        40 => "Too many levels of symbolic links",
        _ => "Unknown error",
    }
}

// --------------------------------------------------------------------- tty

fn is_terminal(fd: usize) -> bool {
    let mut termios = [0u8; 64];
    unsafe { sys::syscall3(sys::IOCTL, fd, TCGETS, termios.as_mut_ptr() as usize) == 0 }
}

// ------------------------------------------------------------------- usage

fn write_usage(out: &mut Out, color: bool) {
    let (u, c, r) = if color {
        ("\x1b[1m\x1b[32m", "\x1b[36m", "\x1b[0m")
    } else {
        ("", "", "")
    };
    out.push_str(u);
    out.push_str("Usage:");
    out.push_str(r);
    out.push_str("\n  ");
    out.push_str(c);
    out.push_str(NAME);
    out.push_str(" -h, --help     ");
    out.push_str(r);
    out.push_str("Show help\n  ");
    out.push_str(c);
    out.push_str(NAME);
    out.push_str(" -v, --version  ");
    out.push_str(r);
    out.push_str("Show version\n  ");
    out.push_str(c);
    out.push_str(NAME);
    out.push_str("                ");
    out.push_str(r);
    out.push_str("Show working directory\n  ");
    out.push_str(c);
    out.push_str(NAME);
    out.push_str(" <PATH>         ");
    out.push_str(r);
    out.push_str("Show full path of file or directory");
}

// -------------------------------------------------------------- resolution

/// Canonicalize by letting the kernel do it: open the path with O_PATH
/// (no permissions needed on the target itself) and read the resolved
/// location back out of /proc/self/fd.
/// Fast path for the no-argument case: the kernel already tracks the
/// canonical working directory as a symlink, so one readlink does the
/// whole job with no openat at all.
fn resolve_cwd(buf: &mut [u8; 4096]) -> Result<usize, usize> {
    let len = unsafe {
        sys::syscall4(
            sys::READLINKAT,
            AT_FDCWD,
            "/proc/self/cwd\0".as_ptr() as usize,
            buf.as_mut_ptr() as usize,
            buf.len(),
        )
    };
    if len < 0 {
        return Err(-len as usize);
    }
    Ok(len as usize)
}

fn resolve(path: *const u8, buf: &mut [u8; 4096]) -> Result<usize, usize> {
    let fd = unsafe { sys::syscall4(sys::OPENAT, AT_FDCWD, path as usize, O_PATH | O_CLOEXEC, 0) };
    if fd < 0 {
        return Err(-fd as usize);
    }
    let mut procfd = *b"/proc/self/fd/\0\0\0\0\0\0\0\0\0\0";
    // "/proc/self/fd/" is 14 bytes; decimal digits go from index 14.
    let mut digits = [0u8; 10];
    let mut nd = 0usize;
    let mut n = fd as usize;
    loop {
        digits[nd] = b'0' + (n % 10) as u8;
        nd += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    for k in 0..nd {
        procfd[14 + k] = digits[nd - 1 - k];
    }
    let len = unsafe {
        sys::syscall4(
            sys::READLINKAT,
            AT_FDCWD,
            procfd.as_ptr() as usize,
            buf.as_mut_ptr() as usize,
            buf.len(),
        )
    };
    if len < 0 {
        return Err(-len as usize);
    }
    Ok(len as usize)
}

// -------------------------------------------------------------------- main

fn env_no_color(envp: *const *const u8) -> bool {
    // Matches the portable implementation: color stays on when NO_COLOR
    // is absent or set to the empty string.
    unsafe {
        let mut i = 0;
        loop {
            let entry = *envp.add(i);
            if entry.is_null() {
                return false;
            }
            if bytes_eq_prefix(entry, b"NO_COLOR=") {
                return *entry.add(9) != 0;
            }
            i += 1;
        }
    }
}

fn bytes_eq_prefix(p: *const u8, prefix: &[u8]) -> bool {
    unsafe {
        for (i, &want) in prefix.iter().enumerate() {
            if *p.add(i) != want {
                return false;
            }
        }
    }
    true
}

#[no_mangle]
unsafe extern "C" fn flp_start(sp: *const usize) -> ! {
    let argc = unsafe { *sp };
    let argv = unsafe { sp.add(1) as *const *const u8 };
    let envp = unsafe { argv.add(argc).add(1) };

    // Like the portable build, the first decisive argument wins and
    // stops parsing entirely: `flp -x --help` is an error while
    // `flp --help -x` prints help.
    let mut path: *const u8 = core::ptr::null();
    let mut path_count = 0usize;
    let mut literal = false;
    let mut action: u8 = 0; // 0=resolve, 1=help, 2=version, 3=unknown option
    let mut unknown: *const u8 = core::ptr::null();

    let mut i = 1;
    while i < argc {
        let arg = unsafe { *argv.add(i) };
        if literal {
            path_count += 1;
            if path_count == 1 {
                path = arg;
            }
        } else if bytes_eq(arg, b"--") {
            literal = true;
        } else if bytes_eq(arg, b"-h") || bytes_eq(arg, b"--help") {
            action = 1;
            break;
        } else if bytes_eq(arg, b"-v") || bytes_eq(arg, b"--version") {
            action = 2;
            break;
        } else if unsafe { *arg } == b'-' && unsafe { *arg.add(1) } != 0 {
            action = 3;
            unknown = arg;
            break;
        } else {
            path_count += 1;
            if path_count == 1 {
                path = arg;
            }
        }
        i += 1;
    }
    let too_many = action == 0 && path_count > 1;

    let mut out = Out::new();
    if action == 1 {
        let color = is_terminal(1) && !env_no_color(envp);
        out.push_str("Get the full path of a file or the current working directory.\n\n");
        write_usage(&mut out, color);
        out.push_str("\n");
        out.flush(1);
        exit(0);
    }
    if action == 2 {
        out.push_str(NAME);
        out.push_str(" ");
        out.push_str(VERSION);
        out.push_str("\n");
        out.flush(1);
        exit(0);
    }

    let usage_error = action == 3 || too_many;
    if !usage_error {
        let target = if path.is_null() {
            b".\0".as_ptr()
        } else {
            path
        };
        let mut buf = [0u8; 4096];
        let resolved = if path.is_null() {
            resolve_cwd(&mut buf)
        } else {
            resolve(target, &mut buf)
        };
        match resolved {
            Ok(len) => {
                out.push(&buf[..len]);
                out.push_str("\n");
                out.flush(1);
                exit(0);
            }
            Err(errno) => {
                let color = is_terminal(2) && !env_no_color(envp);
                error_prefix(&mut out, color);
                out.push_cstr(target);
                out.push_str(": ");
                out.push_str(errno_text(errno));
                out.push_str(" (os error ");
                out.push_usize(errno);
                out.push_str(")\n");
                out.flush(2);
                exit(1);
            }
        }
    }

    let color = is_terminal(2) && !env_no_color(envp);
    error_prefix(&mut out, color);
    if action == 3 {
        out.push_str("unrecognized option: ");
        out.push_cstr(unknown);
    } else {
        out.push_str("too many arguments provided");
    }
    out.push_str("\n\n");
    write_usage(&mut out, color);
    out.push_str("\n");
    out.flush(2);
    exit(2);
}

fn error_prefix(out: &mut Out, color: bool) {
    if color {
        out.push_str("\x1b[31m\x1b[1mError:\x1b[0m ");
    } else {
        out.push_str("Error: ");
    }
}

fn exit(code: usize) -> ! {
    unsafe {
        #[cfg(target_arch = "x86_64")]
        asm!("syscall", in("rax") 60usize, in("rdi") code,
             out("rcx") _, out("r11") _, options(nostack, preserves_flags));
        #[cfg(target_arch = "aarch64")]
        asm!("svc #0", in("x8") 93usize, in("x0") code,
             options(nostack, preserves_flags));
        core::hint::unreachable_unchecked()
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    exit(127)
}
