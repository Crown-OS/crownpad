use anyhow::{Result, bail};
use crownpad::ipc::{self, Request};

const USAGE: &str = "\
usage: crownpad [toggle | show | hide]

Without a command, crownpad starts hidden, for the session startup.
A command goes to the running crownpad. show and toggle start crownpad
shown when it is not running.";

fn main() -> Result<()> {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info,resvg=error,usvg=error,zbus=warn"),
    )
    .init();
    let request = match std::env::args().nth(1).as_deref() {
        None => return crownpad::app(false),
        Some("toggle") => Request::Toggle,
        Some("show") => Request::Show,
        Some("hide") => Request::Hide,
        Some("--help" | "-h") => {
            println!("{USAGE}");
            return Ok(());
        }
        Some(other) => bail!("unknown command `{other}`\n\n{USAGE}"),
    };
    match ipc::send(request) {
        Ok(_) => Ok(()),
        Err(error) if request == Request::Hide => {
            log::debug!("no crownpad to hide: {error}");
            Ok(())
        }
        Err(_) => crownpad::app(true),
    }
}
