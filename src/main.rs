#![cfg_attr(windows, windows_subsystem = "windows")]
mod copy;
mod settings;
mod tray;

use rfd::{FileDialog, MessageDialog, MessageLevel};
use std::{env, path::PathBuf, time::Instant};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn message(level: MessageLevel, body: &str) {
    MessageDialog::new()
        .set_title("Clean Copy")
        .set_level(level)
        .set_description(body)
        .show();
}

fn launch() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.is_empty() {
        return tray::run();
    }
    if args[0] != "copy" || args.len() > 3 {
        return Err("Usage: clean-copy [copy [SOURCE [DESTINATION]]]".into());
    }
    let source = match args.get(1).map(PathBuf::from).or_else(|| {
        FileDialog::new()
            .set_title("Choose a project to copy")
            .pick_folder()
    }) {
        Some(path) => path,
        None => return Ok(()),
    };
    let dest = match args.get(2).map(PathBuf::from).or_else(|| {
        FileDialog::new()
            .set_title("Copy project into…")
            .pick_folder()
    }) {
        Some(path) => path,
        None => return Ok(()),
    };
    let start = Instant::now();
    let report = copy::run(&source, &dest, &settings::Settings::load()?)?;
    let summary = format!(
        "Copied {} files ({} bytes) in {:.2}s\n{}",
        report.files,
        report.bytes,
        start.elapsed().as_secs_f64(),
        report.output.display()
    );
    if args.len() < 3 {
        message(MessageLevel::Info, &summary);
    } else {
        println!("{summary}");
    }
    Ok(())
}
fn main() {
    if let Err(error) = launch() {
        if env::args_os().len() < 4 {
            message(MessageLevel::Error, &error.to_string());
        }
        eprintln!("{error}");
        std::process::exit(1);
    }
}
