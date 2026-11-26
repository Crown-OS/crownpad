use std::process::ExitCode;

use crownpad::ipc::{self, Request};

const USAGE: &str = "\
control the CrownOS launchpad

usage: crownpadctl <show|hide|toggle|status>

exits 0 if the launchpad ends up visible, 1 if hidden, 2 on error.";

fn main() -> ExitCode {
    let Some(request) = std::env::args().nth(1).as_deref().and_then(Request::parse) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match ipc::send(request) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("crownpadctl: {error}");
            ExitCode::from(2)
        }
    }
}
