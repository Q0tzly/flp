use std::env;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::process;

enum Command {
    Output(String),
    Help,
    Version,
}

#[derive(Debug)]
enum AppError {
    TooManyArgs,
    UnknownOption { opt: OsString },
    NotFound { path: OsString, source: io::Error },
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyArgs => write!(f, "too many arguments provided"),
            Self::UnknownOption { opt } => {
                write!(f, "unrecognized option: {}", opt.to_string_lossy())
            }
            Self::NotFound { path, source } => {
                write!(f, "{}: {source}", path.to_string_lossy())
            }
        }
    }
}

fn usage_text(color: bool) -> String {
    let name = env!("CARGO_PKG_NAME");
    let (u, c, r) = if color {
        ("\x1b[1m\x1b[32m", "\x1b[36m", "\x1b[0m")
    } else {
        ("", "", "")
    };
    format!(
        "{u}Usage:{r}\n\
         \x20\x20{c}{name} -h, --help     {r}Show help\n\
         \x20\x20{c}{name} -v, --version  {r}Show version\n\
         \x20\x20{c}{name}                {r}Show working directory\n\
         \x20\x20{c}{name} <PATH>         {r}Show full path of file or directory"
    )
}

fn help_text(color: bool) -> String {
    format!(
        "Get the full path of a file or the current working directory.\n\n{}",
        usage_text(color)
    )
}

fn use_color(is_terminal: bool) -> bool {
    is_terminal && env::var_os("NO_COLOR").is_none_or(|v| v.is_empty())
}

/// On Windows, canonicalize returns verbatim paths (`\\?\C:\...`).
/// They are correct but hostile to downstream tools, so convert back
/// to the familiar form whenever roundtripping proves it lossless —
/// the same trick as the dunce crate, reimplemented because this
/// project does not take dependencies for thirty-line problems.
#[cfg(windows)]
fn simplify_verbatim(path: std::path::PathBuf) -> std::path::PathBuf {
    let bytes = path.as_os_str().as_encoded_bytes();
    let candidate: Vec<u8> = if let Some(rest) = bytes.strip_prefix(b"\\\\?\\UNC\\") {
        let mut v = Vec::with_capacity(rest.len() + 2);
        v.extend_from_slice(b"\\\\");
        v.extend_from_slice(rest);
        v
    } else if let Some(rest) = bytes.strip_prefix(b"\\\\?\\") {
        rest.to_vec()
    } else {
        return path;
    };
    // The stripped form differs only at an ASCII boundary, so the
    // encoded-bytes representation stays valid.
    let candidate_os = unsafe { OsStr::from_encoded_bytes_unchecked(&candidate) };
    let candidate_path = std::path::PathBuf::from(candidate_os);
    if let Ok(roundtrip) = candidate_path.canonicalize() {
        if roundtrip == path {
            return candidate_path;
        }
    }
    path
}

fn resolve_path(input: &OsStr) -> Result<String, AppError> {
    let canonical = Path::new(input)
        .canonicalize()
        .map_err(|source| AppError::NotFound {
            path: input.to_os_string(),
            source,
        })?;
    #[cfg(windows)]
    let canonical = simplify_verbatim(canonical);
    Ok(canonical.to_string_lossy().into_owned())
}

fn run(args: &[OsString]) -> Result<Command, AppError> {
    let mut paths = Vec::new();
    let mut literal = false;
    for arg in args.iter().skip(1) {
        if literal {
            paths.push(arg);
            continue;
        }
        match arg.to_str() {
            Some("--") => literal = true,
            Some("-h") | Some("--help") => return Ok(Command::Help),
            Some("-v") | Some("--version") => return Ok(Command::Version),
            Some(s) if s.starts_with('-') && s.len() > 1 => {
                return Err(AppError::UnknownOption { opt: arg.clone() });
            }
            _ => paths.push(arg),
        }
    }
    match paths.as_slice() {
        [] => resolve_path(OsStr::new(".")).map(Command::Output),
        [path] => resolve_path(path).map(Command::Output),
        _ => Err(AppError::TooManyArgs),
    }
}

fn main() {
    let args: Vec<OsString> = env::args_os().collect();
    match run(&args) {
        Ok(Command::Output(path)) => println!("{path}"),
        Ok(Command::Help) => println!("{}", help_text(use_color(io::stdout().is_terminal()))),
        Ok(Command::Version) => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        }
        Err(e) => {
            let usage_error = matches!(e, AppError::TooManyArgs | AppError::UnknownOption { .. });
            let color = use_color(io::stderr().is_terminal());
            let prefix = if color {
                "\x1b[31m\x1b[1mError:\x1b[0m"
            } else {
                "Error:"
            };
            eprintln!("{prefix} {e}");
            if usage_error {
                eprintln!("\n{}", usage_text(color));
            }
            process::exit(if usage_error { 2 } else { 1 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os_args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn resolve_current_dir() {
        let result = resolve_path(OsStr::new(".")).unwrap();
        let expected = env::current_dir()
            .unwrap()
            .canonicalize()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        assert_eq!(result, expected);
    }

    #[test]
    fn resolve_file_in_dir() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("some file.txt");
        std::fs::write(&file, b"").unwrap();
        let result = resolve_path(file.as_os_str()).unwrap();
        assert_eq!(
            result,
            file.canonicalize().unwrap().to_string_lossy().as_ref()
        );
    }

    #[cfg(unix)]
    #[test]
    fn resolve_symlink_to_target() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        std::fs::create_dir(&target).unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let result = resolve_path(link.as_os_str()).unwrap();
        assert_eq!(
            result,
            target.canonicalize().unwrap().to_string_lossy().as_ref()
        );
    }

    #[test]
    fn resolve_nonexistent() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("nonexistent");
        let result = resolve_path(missing.as_os_str());
        assert!(
            matches!(result, Err(AppError::NotFound { path, .. }) if path.as_os_str() == missing.as_os_str())
        );
    }

    #[test]
    fn run_default() {
        assert!(matches!(run(&os_args(&["flp"])), Ok(Command::Output(_))));
    }

    #[test]
    fn run_help() {
        assert!(matches!(
            run(&os_args(&["flp", "--help"])),
            Ok(Command::Help)
        ));
    }

    #[test]
    fn run_version() {
        assert!(matches!(
            run(&os_args(&["flp", "--version"])),
            Ok(Command::Version)
        ));
    }

    #[test]
    fn run_too_many_args() {
        assert!(matches!(
            run(&os_args(&["flp", "a", "b"])),
            Err(AppError::TooManyArgs)
        ));
    }

    #[test]
    fn run_unknown_option() {
        assert!(matches!(
            run(&os_args(&["flp", "-x"])),
            Err(AppError::UnknownOption { .. })
        ));
    }

    #[test]
    fn run_double_dash_treats_option_as_path() {
        assert!(matches!(
            run(&os_args(&["flp", "--", "-h"])),
            Err(AppError::NotFound { .. })
        ));
    }

    #[test]
    fn run_double_dash_alone_resolves_current_dir() {
        assert!(matches!(
            run(&os_args(&["flp", "--"])),
            Ok(Command::Output(_))
        ));
    }

    #[test]
    fn run_single_dash_is_a_path() {
        assert!(matches!(
            run(&os_args(&["flp", "-"])),
            Err(AppError::NotFound { .. })
        ));
    }

    #[test]
    fn display_error_too_many_args() {
        let err = AppError::TooManyArgs;
        let msg = err.to_string();
        assert!(msg.contains("too many arguments"));
        assert!(!msg.contains("\x1b["));
    }

    #[test]
    fn display_error_not_found() {
        let err = AppError::NotFound {
            path: OsString::from("foo"),
            source: io::Error::new(io::ErrorKind::PermissionDenied, "test"),
        };
        let msg = err.to_string();
        assert!(msg.contains("foo"));
        assert!(msg.contains("test"));
        assert!(!msg.contains("\x1b["));
    }
}
