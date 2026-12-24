//! The eframe/egui mini launcher window.

#![allow(
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    clippy::assigning_clones,
    clippy::single_match_else
)]

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use eframe::egui;
use egui::Color32;

use terka_launcher::build::{self, find_source_root, is_source_root};
use terka_launcher::config::{self, LauncherConfig};
use terka_launcher::detect::{self, DetectedInstall};
use terka_launcher::extract;
use terka_launcher::launch::{self, WorldSelection};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaskKind {
    Extract,
    Build,
    Prepare,
}

enum TaskEvent {
    Progress {
        fraction: f32,
        label: String,
    },
    Log(String),
    Done {
        kind: TaskKind,
        result: Result<String, String>,
        client_exe: Option<PathBuf>,
    },
}

/// The launcher application state.
pub struct LauncherApp {
    install_path: String,
    source_root: String,
    extract_dir: String,
    seed: String,
    detected: Option<DetectedInstall>,
    status: String,
    status_ok: bool,
    worlds: Vec<launch::WorldEntry>,
    world_choice: usize,
    logs: Vec<String>,
    progress: f32,
    progress_label: String,
    busy: bool,
    receiver: Option<Receiver<TaskEvent>>,
    client_exe: Option<PathBuf>,
}

impl LauncherApp {
    /// Creates the application, restoring the previous configuration.
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let config = config::load();
        let source_root = config
            .source_root
            .clone()
            .or_else(|| find_source_root(None))
            .unwrap_or_else(|| PathBuf::from("."));
        let extract_dir = config
            .extract_dir
            .clone()
            .unwrap_or_else(|| source_root.join("extracted"));
        let mut app = Self {
            install_path: config
                .install_dir
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            source_root: source_root.display().to_string(),
            extract_dir: extract_dir.display().to_string(),
            seed: if config.seed.is_empty() {
                "123".to_owned()
            } else {
                config.seed
            },
            detected: None,
            status: "Choose the original Terraria installation folder to begin.".to_owned(),
            status_ok: true,
            worlds: Vec::new(),
            world_choice: 0,
            logs: Vec::new(),
            progress: 0.0,
            progress_label: String::new(),
            busy: false,
            receiver: None,
            client_exe: None,
        };
        app.refresh_worlds();
        if let Some(last_world) = config.last_world
            && let Some(index) = app.worlds.iter().position(|entry| entry.path == last_world)
        {
            app.world_choice = index + 1;
        }
        if app.install_path.is_empty() {
            if let Some(found) = detect::auto_detect() {
                app.install_path = found.report.install_dir.display().to_string();
                app.detected = Some(found);
                app.status =
                    "Terraria installation detected. Ownership not independently verified."
                        .to_owned();
                app.status_ok = true;
            }
        } else {
            app.check_path();
        }
        if let Some(exe) = build_client_if_present(&app.source_root) {
            app.client_exe = Some(exe);
        }
        app
    }

    /// Applies `--install` / `--source` paths passed on the command line.
    pub fn apply_cli_paths(&mut self, install: Option<PathBuf>, source: Option<PathBuf>) {
        if let Some(source) = source {
            self.source_root = source.display().to_string();
            self.extract_dir = source.join("extracted").display().to_string();
            self.client_exe = build_client_if_present(&self.source_root);
        }
        if let Some(install) = install {
            self.install_path = install.display().to_string();
            self.check_path();
        }
    }

    fn config(&self) -> LauncherConfig {
        let path = |text: &str| {
            let trimmed = text.trim();
            (!trimmed.is_empty()).then(|| PathBuf::from(trimmed))
        };
        let last_world = if self.world_choice > 0 {
            self.worlds
                .get(self.world_choice - 1)
                .map(|entry| entry.path.clone())
        } else {
            None
        };
        LauncherConfig {
            install_dir: path(&self.install_path),
            source_root: path(&self.source_root),
            extract_dir: path(&self.extract_dir),
            last_world,
            seed: self.seed.clone(),
        }
    }

    fn refresh_worlds(&mut self) {
        self.worlds = launch::list_worlds();
        if self.world_choice > self.worlds.len() {
            self.world_choice = 0;
        }
    }

    fn log(&mut self, line: impl Into<String>) {
        self.logs.push(line.into());
        if self.logs.len() > 400 {
            self.logs.drain(0..100);
        }
    }

    fn check_path(&mut self) {
        let trimmed = self.install_path.trim();
        if trimmed.is_empty() {
            self.detected = None;
            self.status = "Choose the original Terraria installation folder.".to_owned();
            self.status_ok = false;
            return;
        }
        match detect::check_install(Path::new(trimmed)) {
            Ok(detected) => {
                for line in detected.report.lines() {
                    self.log(line);
                }
                self.status = format!(
                    "Installation detected: {} ({} content files). Ownership not independently verified.",
                    detected.report.install_dir.display(),
                    detected.report.content_files
                );
                self.status_ok = true;
                self.detected = Some(detected);
                config::save(&self.config());
            }
            Err(err) => {
                self.detected = None;
                self.status = format!("Installation check failed: {err}");
                self.status_ok = false;
            }
        }
    }

    fn ensure_detected(&mut self) -> Option<DetectedInstall> {
        if self.detected.is_none() {
            self.check_path();
        }
        self.detected.clone()
    }

    fn output_dir(&mut self) -> PathBuf {
        if self.extract_dir.trim().is_empty() {
            self.extract_dir = Path::new(&self.source_root)
                .join("extracted")
                .display()
                .to_string();
        }
        PathBuf::from(self.extract_dir.trim())
    }

    fn start_task(&mut self, kind: TaskKind) {
        if self.busy {
            return;
        }
        let Some(detected) = self.ensure_detected() else {
            return;
        };
        let output_dir = self.output_dir();
        let source_root = PathBuf::from(self.source_root.trim());
        if matches!(kind, TaskKind::Build | TaskKind::Prepare) && !is_source_root(&source_root) {
            self.status =
                "Terka-RS source checkout not found: set the source folder or TERKA_ROOT."
                    .to_owned();
            self.status_ok = false;
            return;
        }
        config::save(&self.config());
        let (sender, receiver) = mpsc::channel();
        self.receiver = Some(receiver);
        self.busy = true;
        self.progress = 0.0;
        self.progress_label = match kind {
            TaskKind::Build => "Building terka-client...".to_owned(),
            TaskKind::Extract | TaskKind::Prepare => "Extracting assets...".to_owned(),
        };
        self.log(format!("--- starting {kind:?} ---"));
        let thread_sender = sender;
        std::thread::spawn(move || {
            let done =
                |kind: TaskKind, result: Result<String, String>, client_exe: Option<PathBuf>| {
                    let _ = thread_sender.send(TaskEvent::Done {
                        kind,
                        result,
                        client_exe,
                    });
                };
            match kind {
                TaskKind::Extract => {
                    let cancel = AtomicBool::new(false);
                    let result = run_extract(&detected, &output_dir, &cancel, &thread_sender);
                    match result {
                        Ok(summary) => done(TaskKind::Extract, Ok(summary), None),
                        Err(err) => done(TaskKind::Extract, Err(err), None),
                    }
                }
                TaskKind::Build => {
                    let result = run_build(&source_root, &thread_sender);
                    match result {
                        Ok((summary, exe)) => done(TaskKind::Build, Ok(summary), Some(exe)),
                        Err(err) => done(TaskKind::Build, Err(err), None),
                    }
                }
                TaskKind::Prepare => {
                    let cancel = AtomicBool::new(false);
                    match run_extract(&detected, &output_dir, &cancel, &thread_sender) {
                        Ok(extract_summary) => {
                            let _ = thread_sender.send(TaskEvent::Log(extract_summary));
                            match run_build(&source_root, &thread_sender) {
                                Ok((build_summary, exe)) => {
                                    done(
                                        TaskKind::Prepare,
                                        Ok(format!(
                                            "Assets extracted and game built. {build_summary}"
                                        )),
                                        Some(exe),
                                    );
                                }
                                Err(err) => done(TaskKind::Prepare, Err(err), None),
                            }
                        }
                        Err(err) => done(TaskKind::Prepare, Err(err), None),
                    }
                }
            }
        });
    }

    fn launch_game(&mut self) {
        if self.busy {
            return;
        }
        let Some(detected) = self.ensure_detected() else {
            return;
        };
        let source_root = PathBuf::from(self.source_root.trim());
        let client_exe = self.client_exe.clone().or_else(|| {
            let exe = build::client_executable(&source_root);
            exe.is_file().then_some(exe)
        });
        let Some(client_exe) = client_exe else {
            self.status =
                "The game is not built yet: click 'Build game' or 'Prepare' first.".to_owned();
            self.status_ok = false;
            return;
        };
        let selection = if self.world_choice == 0 {
            let trimmed = self.seed.trim();
            match trimmed.parse::<u64>() {
                Ok(seed) => WorldSelection::Generate(seed),
                Err(_) => {
                    self.status =
                        "Enter a numeric world seed or choose an existing world.".to_owned();
                    self.status_ok = false;
                    return;
                }
            }
        } else {
            let Some(world) = self.worlds.get(self.world_choice - 1) else {
                self.status = "Refresh the world list and choose a world.".to_owned();
                self.status_ok = false;
                return;
            };
            WorldSelection::World(world.path.clone())
        };
        config::save(&self.config());
        match launch::launch_client(&client_exe, detected.install.root(), &selection) {
            Ok(launched) => {
                let message = format!(
                    "Game launched (pid {}). Log: {}",
                    launched.pid,
                    launched.log_path.display()
                );
                self.log(message.clone());
                self.status = message;
                self.status_ok = true;
            }
            Err(err) => {
                self.status = format!("Launch failed: {err}");
                self.status_ok = false;
            }
        }
    }

    fn poll_events(&mut self) {
        let Some(receiver) = &self.receiver else {
            return;
        };
        let mut events = Vec::new();
        while let Ok(event) = receiver.try_recv() {
            events.push(event);
        }
        let mut finished = false;
        for event in events {
            match event {
                TaskEvent::Progress { fraction, label } => {
                    self.progress = fraction;
                    self.progress_label = label;
                }
                TaskEvent::Log(line) => self.log(line),
                TaskEvent::Done {
                    kind,
                    result,
                    client_exe,
                } => {
                    finished = true;
                    self.busy = false;
                    self.progress = 1.0;
                    match result {
                        Ok(summary) => {
                            self.log(summary.clone());
                            self.status = if kind == TaskKind::Prepare {
                                "Game is ready to launch.".to_owned()
                            } else {
                                summary
                            };
                            self.status_ok = true;
                        }
                        Err(err) => {
                            self.log(format!("error: {err}"));
                            self.status = format!("{kind:?} failed: {err}");
                            self.status_ok = false;
                        }
                    }
                    if let Some(exe) = client_exe {
                        self.client_exe = Some(exe);
                    }
                }
            }
        }
        if finished {
            self.receiver = None;
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Terka-RS Launcher");
        ui.label(
            egui::RichText::new(
                "Unofficial clean-room reimplementation; not affiliated with or endorsed by Re-Logic. Assets are read from your own Terraria installation and never redistributed.",
            )
            .small()
            .weak(),
        );
        ui.add_space(10.0);

        ui.group(|ui| {
            ui.strong("1. Original Terraria installation");
            ui.horizontal(|ui| {
                ui.label("Folder:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.install_path)
                        .hint_text(r"D:\SteamLibrary\steamapps\common\Terraria")
                        .desired_width(430.0),
                );
                if ui.button("Browse...").clicked()
                    && let Some(dir) = rfd::FileDialog::new().pick_folder()
                {
                    self.install_path = dir.display().to_string();
                    self.check_path();
                }
                if ui.button("Auto-detect").clicked() {
                    if let Some(found) = detect::auto_detect() {
                        self.install_path = found.report.install_dir.display().to_string();
                        self.detected = Some(found);
                        self.check_path();
                    } else {
                        self.status =
                            "Terraria installation was not found automatically. Use Browse."
                                .to_owned();
                        self.status_ok = false;
                    }
                }
                if ui.button("Check installation").clicked() {
                    self.check_path();
                }
            });
            if let Some(detected) = &self.detected {
                for line in detected.report.lines() {
                    ui.label(egui::RichText::new(line).monospace().small());
                }
            }
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.strong("2. Extract assets and build");
            ui.horizontal(|ui| {
                ui.label("Extract to:");
                ui.add(egui::TextEdit::singleline(&mut self.extract_dir).desired_width(430.0));
                if ui.button("Browse...").clicked()
                    && let Some(dir) = rfd::FileDialog::new().pick_folder()
                {
                    self.extract_dir = dir.display().to_string();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Source:");
                ui.add(egui::TextEdit::singleline(&mut self.source_root).desired_width(430.0));
                if ui.button("Browse...").clicked()
                    && let Some(dir) = rfd::FileDialog::new().pick_folder()
                {
                    self.source_root = dir.display().to_string();
                    self.client_exe = build_client_if_present(&self.source_root);
                }
            });
            ui.label(
                egui::RichText::new(
                    "Extracted files stay in this local folder (ignored by git). Do not redistribute them.",
                )
                .small()
                .weak(),
            );
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.busy, egui::Button::new("Extract assets"))
                    .clicked()
                {
                    self.start_task(TaskKind::Extract);
                }
                if ui
                    .add_enabled(!self.busy, egui::Button::new("Build game"))
                    .clicked()
                {
                    self.start_task(TaskKind::Build);
                }
                if ui
                    .add_enabled(!self.busy, egui::Button::new("Prepare (extract + build)"))
                    .clicked()
                {
                    self.start_task(TaskKind::Prepare);
                }
            });
            if self.busy || self.progress > 0.0 {
                ui.add(egui::ProgressBar::new(self.progress).show_percentage());
                ui.label(egui::RichText::new(&self.progress_label).small().weak());
            }
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.strong("3. Play");
            ui.horizontal(|ui| {
                ui.label("World:");
                let selected = if self.world_choice == 0 {
                    "Generate new world from seed".to_owned()
                } else {
                    self.worlds.get(self.world_choice - 1).map_or_else(
                        || "Generate new world from seed".to_owned(),
                        |entry| entry.name.clone(),
                    )
                };
                egui::ComboBox::from_id_salt("world-choice")
                    .selected_text(selected)
                    .width(330.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.world_choice,
                            0,
                            "Generate new world from seed",
                        );
                        for (index, entry) in self.worlds.iter().enumerate() {
                            ui.selectable_value(&mut self.world_choice, index + 1, &entry.name);
                        }
                    });
                if ui.button("Refresh worlds").clicked() {
                    self.refresh_worlds();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Seed:");
                ui.add_enabled(
                    self.world_choice == 0,
                    egui::TextEdit::singleline(&mut self.seed).desired_width(140.0),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "{} saved world(s) in {:?}",
                        self.worlds.len(),
                        launch::worlds_directory()
                    ))
                    .small()
                    .weak(),
                );
            });
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.busy, egui::Button::new("Launch game"))
                    .clicked()
                {
                    self.launch_game();
                }
                if let Some(exe) = &self.client_exe {
                    ui.label(
                        egui::RichText::new(format!("client: {}", exe.display()))
                            .small()
                            .weak(),
                    );
                }
            });
        });

        ui.add_space(6.0);
        let color = if self.status_ok {
            Color32::from_rgb(110, 220, 130)
        } else {
            Color32::from_rgb(240, 130, 120)
        };
        ui.colored_label(color, &self.status);
        ui.add_space(6.0);
        ui.strong("Log");
        egui::ScrollArea::vertical()
            .max_height(170.0)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for line in &self.logs {
                    ui.label(egui::RichText::new(line).monospace().small());
                }
            });
    }
}

fn build_client_if_present(source_root: &str) -> Option<PathBuf> {
    let root = PathBuf::from(source_root.trim());
    let exe = build::client_executable(&root);
    exe.is_file().then_some(exe)
}

fn run_extract(
    detected: &DetectedInstall,
    output_dir: &Path,
    cancel: &AtomicBool,
    sender: &mpsc::Sender<TaskEvent>,
) -> Result<String, String> {
    let result = extract::extract_assets(&detected.install, output_dir, cancel, &mut |progress| {
        let fraction = if progress.total == 0 {
            0.0
        } else {
            progress.done as f32 / progress.total as f32
        };
        let label = if progress.current.is_empty() {
            format!("Extracting assets: {}/{}", progress.done, progress.total)
        } else {
            format!(
                "Extracting {} ({}/{})",
                progress.current, progress.done, progress.total
            )
        };
        let _ = sender.send(TaskEvent::Progress { fraction, label });
    });
    result
        .map(|report| report.summary())
        .map_err(|err| err.to_string())
}

fn run_build(
    source_root: &Path,
    sender: &mpsc::Sender<TaskEvent>,
) -> Result<(String, PathBuf), String> {
    let exe = build::build_client(source_root, &mut |line| {
        let _ = sender.send(TaskEvent::Log(line));
    })
    .map_err(|err| err.to_string())?;
    Ok((format!("Built {}", exe.display()), exe))
}

impl eframe::App for LauncherApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_events();
        if self.busy {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.ui(ui);
            });
        });
    }
}
