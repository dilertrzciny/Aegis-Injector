use iced::widget::{button, column, container, row, text, text_input, scrollable, Column, Space, horizontal_rule};
use iced::{executor, Application, Command, Element, Length, Settings, Theme, Color};
use rfd::FileDialog;
use std::process::{Command as Cmd, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq)]
enum TargetGame {
    CS2,
    CSGO,
}

impl Default for TargetGame {
    fn default() -> Self {
        TargetGame::CS2
    }
}

impl TargetGame {
    fn label(&self) -> &str {
        match self {
            TargetGame::CS2 => "Counter-Strike 2",
            TargetGame::CSGO => "CS:GO",
        }
    }

    fn short_label(&self) -> &str {
        match self {
            TargetGame::CS2 => "CS2",
            TargetGame::CSGO => "CS:GO",
        }
    }

    fn process_pattern(&self) -> &str {
        match self {
            TargetGame::CS2 => "linuxsteamrt64/cs2",
            TargetGame::CSGO => "csgo_linux64",
        }
    }
}

#[derive(Default)]
struct AegisInjector {
    lib_path: String,
    logs: Vec<String>,
    status: String,
    status_color: Color,
    is_injecting: bool,
    target_game: TargetGame,
}

#[derive(Debug, Clone)]
enum Message {
    BrowseFile,
    Inject,
    InjectionDone(bool, Vec<String>),
    SelectGame(TargetGame),
}

impl Application for AegisInjector {
    type Executor = executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        (
            AegisInjector {
                status: "Ready - select a .so file".to_string(),
                status_color: Color::from_rgb(0.5, 0.5, 0.5),
                ..Default::default()
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        String::from("Aegis Injector v3.1")
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::SelectGame(game) => {
                if !self.is_injecting {
                    self.target_game = game;
                    self.add_log(&format!("[*] Target changed to: {}", game.label()));
                }
            }
            Message::BrowseFile => {
                if self.is_injecting {
                    return Command::none();
                }
                let path = FileDialog::new()
                    .add_filter("Shared Library (.so)", &["so"])
                    .set_title("Select .so file to inject")
                    .pick_file();

                if let Some(path) = path {
                    let path_str = path.display().to_string();
                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                    if ext.to_lowercase() != "so" {
                        self.add_log(&format!("[-] Invalid file type: .{} (only .so allowed)", ext));
                        self.status = "Error: Only .so files allowed".to_string();
                        self.status_color = Color::from_rgb(1.0, 0.3, 0.3);
                        return Command::none();
                    }
                    self.lib_path = path_str.clone();
                    self.status = format!("Ready: {}", path_str.split('/').last().unwrap_or("unknown"));
                    self.status_color = Color::from_rgb(0.3, 0.9, 0.4);
                    self.add_log(&format!("[+] Selected: {}", path_str));
                }
            }
            Message::Inject => {
                if self.is_injecting {
                    return Command::none();
                }
                if self.lib_path.is_empty() {
                    self.add_log("[-] Error: no file selected");
                    self.status = "Error: Select a file first".to_string();
                    self.status_color = Color::from_rgb(1.0, 0.3, 0.3);
                    return Command::none();
                }
                let ext = std::path::Path::new(&self.lib_path)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("");
                if ext.to_lowercase() != "so" {
                    self.add_log("[-] Error: invalid file extension, only .so allowed");
                    self.status = "Error: Invalid file type".to_string();
                    self.status_color = Color::from_rgb(1.0, 0.3, 0.3);
                    return Command::none();
                }
                self.is_injecting = true;
                self.status = format!("Injecting into {}...", self.target_game.label());
                self.status_color = Color::from_rgb(1.0, 0.7, 0.1);
                self.add_log("==================================================");
                self.add_log(&format!("[*] Starting injection into {}", self.target_game.label()));
                self.add_log("==================================================");
                let lib_path = self.lib_path.clone();
                let target = self.target_game;
                return Command::perform(
                    inject_library(lib_path, target),
                    |(success, logs)| Message::InjectionDone(success, logs),
                );
            }
            Message::InjectionDone(success, new_logs) => {
                for log in new_logs {
                    self.add_log(&log);
                }
                self.is_injecting = false;
                if success {
                    self.status = "[OK] SUCCESS - Library injected!".to_string();
                    self.status_color = Color::from_rgb(0.2, 1.0, 0.4);
                    self.add_log("==================================================");
                    self.add_log("[+] INJECTION SUCCESSFUL!");
                    self.add_log("==================================================");
                } else {
                    self.status = "[ERROR] FAILED - Check logs below".to_string();
                    self.status_color = Color::from_rgb(1.0, 0.2, 0.2);
                    self.add_log("==================================================");
                    self.add_log("[-] INJECTION FAILED");
                    self.add_log("==================================================");
                }
            }
        }
        Command::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let bg_dark = Color::from_rgb(0.08, 0.08, 0.10);
        let bg_card = Color::from_rgb(0.12, 0.12, 0.14);
        let border_color = Color::from_rgb(0.20, 0.20, 0.25);
        let accent_blue = Color::from_rgb(0.35, 0.60, 1.0);
        let text_secondary = Color::from_rgb(0.55, 0.55, 0.60);

        let header = column![
            row![
                text("AEGIS INJECTOR")
                    .size(34)
                    .style(iced::theme::Text::Color(accent_blue)),
                Space::with_width(Length::Fill),
                text("by diler_trzciny")
                    .size(12)
                    .style(iced::theme::Text::Color(Color::from_rgb(0.45, 0.45, 0.50))),
            ]
            .width(Length::Fill),
            Space::with_height(Length::Fixed(4.0)),
            text("Counter-Strike Linux Library Injector")
                .size(13)
                .style(iced::theme::Text::Color(text_secondary)),
        ]
        .spacing(0);

        let header_with_line = column![
            header,
            Space::with_height(Length::Fixed(12.0)),
            container(horizontal_rule(2))
                .style(iced::theme::Container::Custom(Box::new(AccentLine { color: accent_blue }))),
        ];

        let cs2_active = self.target_game == TargetGame::CS2;
        let csgo_active = self.target_game == TargetGame::CSGO;

        let cs2_btn = button(
            text("Counter-Strike 2")
                .size(12)
                .horizontal_alignment(iced::alignment::Horizontal::Center)
                .style(iced::theme::Text::Color(if cs2_active { Color::WHITE } else { text_secondary }))
        )
        .padding(10)
        .width(Length::Fill)
        .on_press(Message::SelectGame(TargetGame::CS2))
        .style(if cs2_active { iced::theme::Button::Primary } else { iced::theme::Button::Secondary });

        let csgo_btn = button(
            text("CS:GO")
                .size(12)
                .horizontal_alignment(iced::alignment::Horizontal::Center)
                .style(iced::theme::Text::Color(if csgo_active { Color::WHITE } else { text_secondary }))
        )
        .padding(10)
        .width(Length::Fill)
        .on_press(Message::SelectGame(TargetGame::CSGO))
        .style(if csgo_active { iced::theme::Button::Primary } else { iced::theme::Button::Secondary });

        let target_card = container(
            column![
                text("TARGET GAME").size(11).style(iced::theme::Text::Color(text_secondary)),
                Space::with_height(Length::Fixed(8.0)),
                row![cs2_btn, csgo_btn].spacing(8).width(Length::Fill),
                Space::with_height(Length::Fixed(6.0)),
                text(format!("Pattern: {}", self.target_game.process_pattern()))
                    .size(10).style(iced::theme::Text::Color(Color::from_rgb(0.45, 0.45, 0.50))),
            ].spacing(0)
        ).padding(16).width(Length::Fill)
         .style(iced::theme::Container::Custom(Box::new(CardStyle { bg: bg_card, border: border_color })));

        let file_card = container(
            column![
                row![
                    text("LIBRARY PATH").size(11).style(iced::theme::Text::Color(text_secondary)),
                    Space::with_width(Length::Fill),
                    if self.lib_path.is_empty() {
                        text("Not selected").size(10).style(iced::theme::Text::Color(Color::from_rgb(0.5, 0.5, 0.5)))
                    } else {
                        text("Selected (.so)").size(10).style(iced::theme::Text::Color(Color::from_rgb(0.3, 0.9, 0.4)))
                    }
                ].width(Length::Fill),
                Space::with_height(Length::Fixed(8.0)),
                row![
                    container(text_input("", &self.lib_path).padding(10).size(13)).width(Length::Fill).padding(1),
                    button(text("Browse").horizontal_alignment(iced::alignment::Horizontal::Center).size(13))
                        .padding(10).on_press(Message::BrowseFile).width(Length::Fixed(100.0)).style(iced::theme::Button::Primary),
                ].spacing(8).width(Length::Fill),
                Space::with_height(Length::Fixed(6.0)),
                text("Only .so shared library files are accepted").size(10).style(iced::theme::Text::Color(Color::from_rgb(0.45, 0.45, 0.50))),
            ].spacing(0)
        ).padding(16).width(Length::Fill)
         .style(iced::theme::Container::Custom(Box::new(CardStyle { bg: bg_card, border: border_color })));

        let status_card = container(
            column![
                text("STATUS").size(11).style(iced::theme::Text::Color(text_secondary)),
                Space::with_height(Length::Fixed(8.0)),
                text(&self.status).size(16).style(iced::theme::Text::Color(self.status_color)),
            ].spacing(0)
        ).padding(16).width(Length::Fill)
         .style(iced::theme::Container::Custom(Box::new(CardStyle { bg: bg_card, border: border_color })));

        let inject_text = if self.is_injecting { "INJECTING..." } else { "INJECT" };
        let inject_button = button(
            text(inject_text).size(16).horizontal_alignment(iced::alignment::Horizontal::Center).style(iced::theme::Text::Color(Color::WHITE))
        ).padding(16).width(Length::Fill)
         .on_press(Message::Inject)
         .style(iced::theme::Button::Positive);

        let log_header = row![
            text("INJECTION LOGS").size(11).style(iced::theme::Text::Color(text_secondary)),
            Space::with_width(Length::Fill),
            container(text(format!("{} entries", self.logs.len())).size(10).style(iced::theme::Text::Color(text_secondary)))
                .padding([2, 8]).style(iced::theme::Container::Custom(Box::new(BadgeStyle { bg: bg_card })))
        ].width(Length::Fill);

        let log_content = Column::with_children(
            self.logs.iter().map(|log| {
                let is_error = log.contains("[-]") || log.contains("[ERROR]") || log.contains("FAILED") || log.contains("Invalid");
                let is_success = log.contains("[+]") || log.contains("[OK]") || log.contains("SUCCESS");
                let is_info = log.contains("[*]");
                let color = if is_error {
                    Color::from_rgb(1.0, 0.35, 0.35)
                } else if is_success {
                    Color::from_rgb(0.35, 1.0, 0.5)
                } else if is_info {
                    Color::from_rgb(0.5, 0.7, 1.0)
                } else {
                    Color::from_rgb(0.65, 0.65, 0.7)
                };
                text(log).size(10).style(iced::theme::Text::Color(color)).into()
            }).collect::<Vec<Element<'_, Message>>>()
        ).spacing(3).padding(12).width(Length::Fill);

        let log_scroll = scrollable(log_content).height(Length::Fixed(220.0));

        let logs_card = container(
            column![
                log_header,
                Space::with_height(Length::Fixed(10.0)),
                container(log_scroll).width(Length::Fill)
                    .style(iced::theme::Container::Custom(Box::new(InnerBoxStyle { bg: Color::from_rgb(0.06, 0.06, 0.08) }))),
            ].spacing(0)
        ).padding(16).width(Length::Fill)
         .style(iced::theme::Container::Custom(Box::new(CardStyle { bg: bg_card, border: border_color })));

        let content = column![
            header_with_line,
            Space::with_height(Length::Fixed(16.0)),
            target_card,
            Space::with_height(Length::Fixed(8.0)),
            file_card,
            Space::with_height(Length::Fixed(8.0)),
            status_card,
            Space::with_height(Length::Fixed(8.0)),
            inject_button,
            Space::with_height(Length::Fixed(8.0)),
            logs_card,
        ].spacing(0).padding(20).width(Length::Fill).height(Length::Fill);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(iced::theme::Container::Custom(Box::new(BackgroundStyle { bg: bg_dark })))
            .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

struct BackgroundStyle { bg: Color }
impl container::StyleSheet for BackgroundStyle {
    type Style = Theme;
    fn appearance(&self, _style: &Self::Style) -> container::Appearance {
        container::Appearance { background: Some(iced::Background::Color(self.bg)), ..Default::default() }
    }
}

struct CardStyle { bg: Color, border: Color }
impl container::StyleSheet for CardStyle {
    type Style = Theme;
    fn appearance(&self, _style: &Self::Style) -> container::Appearance {
        container::Appearance {
            background: Some(iced::Background::Color(self.bg)),
            border: iced::Border { color: self.border, width: 1.0, radius: 6.0.into() },
            ..Default::default()
        }
    }
}

struct AccentLine { color: Color }
impl container::StyleSheet for AccentLine {
    type Style = Theme;
    fn appearance(&self, _style: &Self::Style) -> container::Appearance {
        container::Appearance { background: Some(iced::Background::Color(self.color)), ..Default::default() }
    }
}

struct BadgeStyle { bg: Color }
impl container::StyleSheet for BadgeStyle {
    type Style = Theme;
    fn appearance(&self, _style: &Self::Style) -> container::Appearance {
        container::Appearance {
            background: Some(iced::Background::Color(self.bg)),
            border: iced::Border { color: Color::from_rgb(0.25, 0.25, 0.30), width: 1.0, radius: 4.0.into() },
            ..Default::default()
        }
    }
}

struct InnerBoxStyle { bg: Color }
impl container::StyleSheet for InnerBoxStyle {
    type Style = Theme;
    fn appearance(&self, _style: &Self::Style) -> container::Appearance {
        container::Appearance {
            background: Some(iced::Background::Color(self.bg)),
            border: iced::Border { color: Color::from_rgb(0.15, 0.15, 0.18), width: 1.0, radius: 4.0.into() },
            ..Default::default()
        }
    }
}

impl AegisInjector {
    fn add_log(&mut self, message: &str) {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let hours = (timestamp % 86400) / 3600;
        let minutes = (timestamp % 3600) / 60;
        let seconds = timestamp % 60;
        let time_str = format!("[{:02}:{:02}:{:02}]", hours, minutes, seconds);
        self.logs.push(format!("{} {}", time_str, message));
        if self.logs.len() > 1000 {
            self.logs.remove(0);
        }
    }
}

fn find_game_pid(target: TargetGame, logs: &mut Vec<String>) -> Result<u32, String> {
    let output = Cmd::new("pgrep")
        .args(["-f", target.process_pattern()])
        .output()
        .map_err(|e| format!("pgrep failed: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let pids: Vec<&str> = stdout.trim().split('\n').filter(|s| !s.is_empty()).collect();

    if pids.is_empty() {
        return Err(format!("{} not found", target.short_label()));
    }

    let mut candidates: Vec<(u32, f64)> = Vec::new();

    for pid_str in &pids {
        let pid_num: u32 = match pid_str.trim().parse() {
            Ok(p) => p,
            Err(_) => continue,
        };

        let status_path = format!("/proc/{}/status", pid_num);
        if let Ok(status_content) = std::fs::read_to_string(&status_path) {
            if status_content.contains("State:\tZ") {
                logs.push(format!("[*] PID {} is zombie, skipping", pid_num));
                continue;
            }
        }

        if let Ok(exe) = std::fs::read_link(format!("/proc/{}/exe", pid_num)) {
            let exe_str = exe.to_string_lossy();
            if exe_str.contains("bash") || exe_str.ends_with(".sh") {
                logs.push(format!("[*] PID {} is shell wrapper, skipping", pid_num));
                continue;
            }
        }

        let ps_output = Cmd::new("ps")
            .args(["-p", &pid_num.to_string(), "-o", "%cpu="])
            .output();

        if let Ok(ps) = ps_output {
            let cpu_str = String::from_utf8_lossy(&ps.stdout);
            if let Ok(cpu) = cpu_str.trim().parse::<f64>() {
                candidates.push((pid_num, cpu));
            }
        }
    }

    if candidates.is_empty() {
        return Err(format!("No valid {} process found (all zombies or wrappers)", target.short_label()));
    }

    candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let best = candidates[0];
    logs.push(format!("[+] Found {}: PID {} (CPU: {}%)", target.short_label(), best.0, best.1));
    Ok(best.0)
}

async fn inject_library(lib_path: String, target: TargetGame) -> (bool, Vec<String>) {
    let mut logs: Vec<String> = Vec::new();

    logs.push(format!("[*] Target: {}", target.label()));
    logs.push(format!("[*] Library: {}", lib_path));

    if !std::path::Path::new(&lib_path).exists() {
        logs.push(format!("[-] File does not exist: {}", lib_path));
        return (false, logs);
    }
    logs.push("[+] File verified".to_string());

    logs.push(format!("[*] Searching for {} process...", target.short_label()));
    let pid = match find_game_pid(target, &mut logs) {
        Ok(pid) => pid,
        Err(e) => {
            logs.push(format!("[-] {}", e));
            return (false, logs);
        }
    };

    let status_path = format!("/proc/{}/status", pid);
    match std::fs::read_to_string(&status_path) {
        Ok(content) => {
            if content.contains("State:\tZ") {
                logs.push("[-] Process is a zombie".to_string());
                return (false, logs);
            }
            logs.push("[+] Process is still alive".to_string());
        }
                Err(e) => {
            logs.push(format!("[-] Cannot read process status: {}", e));
            return (false, logs);
        }
    };

    logs.push("[*] Calling gdb via pkexec (password prompt will appear)...".to_string());

    let gdb_command = format!("call (void*)dlopen(\"{}\", 2)", lib_path);

    let gdb_result = Cmd::new("pkexec")
        .args([
            "gdb", "-batch",
            "-p", &pid.to_string(),
            "-ex", &gdb_command,
            "-ex", "detach",
            "-ex", "quit",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output();

    let gdb_ok = match gdb_result {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let full = format!("{}{}", stdout, stderr);

            if output.status.success()
                && !full.contains("not being run")
                && !full.contains("ptrace")
            {
                logs.push("[+] gdb call() executed successfully".to_string());
                true
            } else if full.contains("zombie") || full.contains("Program not being run") {
                logs.push("[-] gdb: process is zombie or not running".to_string());
                false
            } else if full.contains("ptrace: Operation not permitted")
                || full.contains("ptrace: Operacja niedozwolona")
            {
                logs.push("[-] gdb: ptrace permission denied".to_string());
                false
            } else if !output.status.success() {
                logs.push(format!(
                    "[-] gdb exited with code: {}",
                    output.status.code().unwrap_or(-1)
                ));
                logs.push(format!("    stderr: {}", stderr.trim()));
                false
            } else {
                logs.push("[+] gdb call() executed".to_string());
                true
            }
        }
        Err(e) => {
            logs.push(format!("[-] pkexec/gdb failed: {}", e));
            logs.push("[!] Ensure pkexec is installed: sudo apt install policykit-1".to_string());
            false
        }
    };

    if !gdb_ok {
        return (false, logs);
    }

    logs.push(format!("[*] Verifying injection in /proc/{}/maps...", pid));
    std::thread::sleep(std::time::Duration::from_secs(2));

    let maps_path = format!("/proc/{}/maps", pid);
    match std::fs::read_to_string(&maps_path) {
        Ok(maps_content) => {
            let lib_name = lib_path.split('/').last().unwrap_or("library.so");
            let mut found = false;
            for line in maps_content.lines() {
                if line.contains(lib_name) {
                    logs.push("[+] Library found in memory!".to_string());
                    logs.push(format!("    {}", line.trim()));
                    found = true;
                    break;
                }
            }
            if !found {
                logs.push("[-] Library not found in /proc/pid/maps".to_string());
                logs.push("[!] Possible causes:".to_string());
                logs.push("    - dlopen returned NULL (check library dependencies)".to_string());
                logs.push("    - Library crashed on load (check constructor)".to_string());
                logs.push("    - Wrong architecture (must be 64-bit x86_64)".to_string());
                return (false, logs);
            }
        }
        Err(e) => {
            logs.push(format!("[-] Cannot read {}: {}", maps_path, e));
            logs.push("[!] Process may have crashed during injection".to_string());
            return (false, logs);
        }
    }

    (true, logs)
}

fn main() -> iced::Result {
    AegisInjector::run(Settings::default())
}
            