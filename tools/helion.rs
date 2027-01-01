// Build with rustc --edition 2024 -O tools/helion.rs -o helion
use std::{env, os::unix::process::CommandExt, process::Command};
fn main() {
    let mut args = env::args_os().skip(1);
    let name = args.next();
    let app = match name.as_ref().and_then(|s| s.to_str()) {
        None | Some("-h" | "--help")
            if name.is_none()
                || matches!(
                    name.as_deref().and_then(|s| s.to_str()),
                    Some("-h" | "--help")
                ) =>
        {
            println!(
                "helion <docs|slides|sheets|notes> <new OUTPUT | info INPUT | text INPUT | convert INPUT OUTPUT> [--index N]\nRun helion APP --help for formats."
            );
            return;
        }
        Some(s @ ("docs" | "slides" | "sheets" | "notes")) => format!("helion-{s}"),
        _ => {
            eprintln!("Expected docs, slides, sheets or notes");
            std::process::exit(2)
        }
    };
    let sibling = env::current_exe().unwrap().with_file_name(&app);
    let mut cmd = if sibling.is_file() {
        Command::new(sibling)
    } else {
        Command::new(&app)
    };
    let err = cmd.arg("--headless").args(args).exec();
    eprintln!("{app}: {err}");
    std::process::exit(127)
}
