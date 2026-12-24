//! `terka-launcher`: locate a Terraria installation, check layout markers,
//! extract assets locally, build the client and launch it from a small window.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::ExitCode;

use terka_launcher::{build, detect, extract, launch};

mod app;

#[derive(Debug, Default)]
struct Args {
    install: Option<PathBuf>,
    source: Option<PathBuf>,
    check: bool,
    extract_to: Option<PathBuf>,
    build: bool,
    launch_world: Option<PathBuf>,
    launch_seed: Option<u64>,
    report: Option<PathBuf>,
}

fn parse_args() -> Args {
    let mut args = Args::default();
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--install" => args.install = iter.next().map(PathBuf::from),
            "--source" => args.source = iter.next().map(PathBuf::from),
            "--check" => args.check = true,
            "--extract" => args.extract_to = iter.next().map(PathBuf::from),
            "--build" => args.build = true,
            "--launch-world" => args.launch_world = iter.next().map(PathBuf::from),
            "--launch-seed" => args.launch_seed = iter.next().and_then(|value| value.parse().ok()),
            "--report" => args.report = iter.next().map(PathBuf::from),
            _ => {}
        }
    }
    args
}

fn main() -> ExitCode {
    let args = parse_args();
    let headless = args.check
        || args.extract_to.is_some()
        || args.build
        || args.launch_world.is_some()
        || args.launch_seed.is_some();
    if headless {
        return run_headless(&args);
    }
    run_gui(&args)
}

fn run_headless(args: &Args) -> ExitCode {
    let mut lines: Vec<String> = Vec::new();
    let mut ok = true;
    let detected = if let Some(path) = &args.install {
        match detect::check_install(path) {
            Ok(detected) => {
                lines.extend(detected.report.lines());
                Some(detected)
            }
            Err(err) => {
                lines.push(format!("installation check failed: {err}"));
                ok = false;
                None
            }
        }
    } else if let Some(detected) = detect::auto_detect() {
        lines.extend(detected.report.lines());
        Some(detected)
    } else {
        lines.push("no Terraria installation found".to_owned());
        ok = false;
        None
    };
    let mut client_exe = None;
    let source_root = args
        .source
        .clone()
        .or_else(|| build::find_source_root(None));
    if let (Some(detected), Some(out_dir)) = (&detected, &args.extract_to) {
        let cancel = std::sync::atomic::AtomicBool::new(false);
        match extract::extract_assets(&detected.install, out_dir, &cancel, &mut |_| {}) {
            Ok(report) => lines.push(report.summary()),
            Err(err) => {
                lines.push(format!("extract failed: {err}"));
                ok = false;
            }
        }
    }
    if args.build {
        if let Some(root) = &source_root {
            match build::build_client(root, &mut |line| lines.push(line)) {
                Ok(exe) => {
                    lines.push(format!("built {}", exe.display()));
                    client_exe = Some(exe);
                }
                Err(err) => {
                    lines.push(format!("build failed: {err}"));
                    ok = false;
                }
            }
        } else {
            lines.push("source checkout not found".to_owned());
            ok = false;
        }
    }
    if let (Some(detected), Some(root)) = (&detected, &source_root) {
        let exe = client_exe.unwrap_or_else(|| build::client_executable(root));
        let selection = if let Some(world) = &args.launch_world {
            Some(launch::WorldSelection::World(world.clone()))
        } else {
            args.launch_seed.map(launch::WorldSelection::Generate)
        };
        if let Some(selection) = selection {
            match launch::launch_client(&exe, detected.install.root(), &selection) {
                Ok(launched) => lines.push(format!(
                    "launched client pid {} (log {})",
                    launched.pid,
                    launched.log_path.display()
                )),
                Err(err) => {
                    lines.push(format!("launch failed: {err}"));
                    ok = false;
                }
            }
        }
    }
    if args.check && ok {
        lines.push("installation detected; ownership not independently verified".to_owned());
    }
    if let Some(report) = &args.report {
        let _ = std::fs::write(report, lines.join("\n"));
    }
    {
        use std::io::Write;
        let mut stdout = std::io::stdout().lock();
        for line in &lines {
            let _ = writeln!(stdout, "{line}");
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run_gui(args: &Args) -> ExitCode {
    let install_path = args.install.clone();
    let source_path = args.source.clone();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([820.0, 720.0])
            .with_min_inner_size([700.0, 560.0])
            .with_title("Terka-RS Launcher"),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Terka-RS Launcher",
        options,
        Box::new(move |cc| {
            let mut app = app::LauncherApp::new(cc);
            app.apply_cli_paths(install_path, source_path);
            Ok(Box::new(app))
        }),
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("launcher error: {err}");
            ExitCode::FAILURE
        }
    }
}
