#![windows_subsystem = "windows"]

mod api;
mod auth;
mod diagnose;
mod localization;
mod models;
mod native_interop;
mod poller;
mod providers;
mod theme;
mod tray_icon;
mod updater;
mod window;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Always initialize diagnostic logging so we can troubleshoot issues
    // by reading %TEMP%\kimi-code-usage-monitor.log after the app runs.
    match diagnose::init() {
        Ok(path) => diagnose::log(format!(
            "startup args={args:?} log_path={}",
            path.display()
        )),
        Err(error) => {
            // Logging may not be available yet, but keep startup behavior unchanged.
            let _ = error;
        }
    }

    if let Some(exit_code) = updater::handle_cli_mode(&args) {
        diagnose::log(format!("cli mode exited with code {exit_code}"));
        std::process::exit(exit_code);
    }

    diagnose::log("entering window::run");
    window::run();
}
