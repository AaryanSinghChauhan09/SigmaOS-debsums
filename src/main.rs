//! debsums — verify installed package files against dpkg md5sums metadata.
#![forbid(unsafe_code)]

use sigmaos_debsums::{parse_args, run, usage, version_info, ArgError};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let prog = std::env::args()
        .next()
        .and_then(|a| {
            std::path::Path::new(&a)
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "debsums".to_string());
    match parse_args(&args) {
        Ok(opts) => {
            let code = run(&opts);
            let _ = std::io::stdout().flush();
            std::process::exit(code);
        }
        Err(ArgError::Help) => {
            print!("{}", usage(&prog));
            let _ = std::io::stdout().flush();
        }
        Err(ArgError::Version) => {
            print!("{}", version_info(&prog));
            let _ = std::io::stdout().flush();
        }
        Err(ArgError::Usage(msg)) => {
            eprintln!("{msg}");
            eprintln!("Try '{prog} --help' for more information.");
            std::process::exit(255);
        }
    }
}
