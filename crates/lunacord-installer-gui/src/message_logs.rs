//! Read-only viewer for MessageLogger's append-only archive.
use eframe::egui::{self, Color32, RichText};
use serde_json::Value;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::{Duration, Instant};

struct Logs {
    path: PathBuf,
    offset: u64,
    rows: Vec<Value>,
    oldest: bool,
    tab: usize,
    filter: String,
    error: Option<String>,
    checked: Instant,
}

impl Logs {
    fn read(&mut self) {
        let file = match std::fs::File::open(&self.path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(e) => {
                self.error = Some(e.to_string());
                return;
            }
        };
        let mut reader = BufReader::new(file);
        if let Err(e) = reader.seek(SeekFrom::Start(self.offset)) {
            self.error = Some(e.to_string());
            return;
        }
        // Read in batches to keep the window responsive when opening a large archive.
        for _ in 0..2000 {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) if !line.ends_with('\n') => break, // retry an in-flight append later
                Ok(n) => {
                    self.offset += n as u64;
                    if let Ok(row) = serde_json::from_str(&line) {
                        self.rows.push(row);
                    }
                }
                Err(e) => {
                    self.error = Some(e.to_string());
                    break;
                }
            }
        }
    }
}

impl eframe::App for Logs {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.checked.elapsed() >= Duration::from_secs(1) {
            self.read();
            self.checked = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (i, label) in ["Deleted", "Edited", "Ghost Pinged"].iter().enumerate() {
                    ui.selectable_value(&mut self.tab, i, *label);
                }
            });
            ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .hint_text("Filter Messages")
                    .desired_width(f32::INFINITY),
            );
            if let Some(error) = &self.error {
                ui.colored_label(Color32::RED, error);
            }
        });
        egui::TopBottomPanel::bottom("sort").show(ctx, |ui| {
            let label = if self.oldest {
                "Sort Newest First"
            } else {
                "Sort Oldest First"
            };
            if ui
                .add_sized([ui.available_width(), 44.0], egui::Button::new(label))
                .clicked()
            {
                self.oldest = !self.oldest;
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let filter = self.filter.to_lowercase();
            let mut rows: Vec<_> = self
                .rows
                .iter()
                .filter(|row| {
                    let kind = row["kind"].as_str().unwrap_or("");
                    let matches_tab = match self.tab {
                        0 => kind == "deleted",
                        1 => kind == "edited",
                        _ => {
                            row["kind"] == "deleted" && row["ghost_pinged"].as_bool() == Some(true)
                        }
                    };
                    matches_tab
                        && (filter.is_empty() || row.to_string().to_lowercase().contains(&filter))
                })
                .collect();
            rows.sort_by(|a, b| a["time"].as_str().cmp(&b["time"].as_str()));
            if !self.oldest {
                rows.reverse();
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                if rows.is_empty() {
                    ui.label("No saved messages in this view yet.");
                }
                for row in rows {
                    ui.group(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}  {}",
                                row["author"].as_str().unwrap_or("Unknown"),
                                row["time"].as_str().unwrap_or("")
                            ))
                            .strong(),
                        );
                        ui.weak(format!(
                            "Channel {} · Message {}",
                            row["channel"].as_str().unwrap_or(""),
                            row["id"].as_str().unwrap_or("")
                        ));
                        if let Some(was) = row["was"].as_str() {
                            ui.label(format!("Before: {was}"));
                        }
                        let content = row["content"].as_str().unwrap_or("");
                        ui.label(RichText::new(content).color(if row["kind"] == "deleted" {
                            Color32::from_rgb(242, 63, 67)
                        } else {
                            Color32::WHITE
                        }));
                        if let Some(attachments) = row["attachments"].as_array() {
                            for url in attachments.iter().filter_map(Value::as_str) {
                                let path = url.split('?').next().unwrap_or(url).to_lowercase();
                                if [".png", ".jpg", ".jpeg", ".gif", ".webp"]
                                    .iter()
                                    .any(|ext| path.ends_with(ext))
                                {
                                    let tint = if row["kind"] == "deleted" {
                                        Color32::from_rgb(255, 135, 135)
                                    } else {
                                        Color32::WHITE
                                    };
                                    ui.add(
                                        egui::Image::new(url)
                                            .max_size(egui::vec2(480.0, 320.0))
                                            .tint(tint),
                                    );
                                }
                                ui.hyperlink_to("Open saved attachment", url);
                            }
                        }
                        if let Some(embeds) = row["message"]["embeds"].as_array() {
                            for embed in embeds {
                                if let Some(title) = embed["title"].as_str() {
                                    ui.strong(title);
                                }
                                if let Some(description) = embed["description"].as_str() {
                                    ui.label(description);
                                }
                                if let Some(url) = embed["url"].as_str() {
                                    ui.hyperlink(url);
                                }
                            }
                        }
                    });
                    ui.add_space(8.0);
                }
            });
        });
    }
}

pub fn run() -> eframe::Result<()> {
    let path = lunacord_proxy::config::Paths::resolve()
        .plugin_dir("message_logger")
        .join("messages.jsonl");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([760.0, 740.0])
            .with_min_inner_size([480.0, 400.0])
            .with_icon(crate::theme::icon_data()),
        ..Default::default()
    };
    eframe::run_native(
        "Lunacord Phoenix — Message Logs",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            egui_extras::install_image_loaders(&cc.egui_ctx);
            let mut logs = Logs {
                path,
                offset: 0,
                rows: Vec::new(),
                oldest: false,
                tab: 0,
                filter: String::new(),
                error: None,
                checked: Instant::now(),
            };
            logs.read();
            Ok(Box::new(logs))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn viewer(path: PathBuf) -> Logs {
        Logs {
            path,
            offset: 0,
            rows: Vec::new(),
            oldest: false,
            tab: 0,
            filter: String::new(),
            error: None,
            checked: Instant::now(),
        }
    }

    #[test]
    fn archive_survives_reopening_and_partial_appends_are_retried() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        std::fs::write(
            &path,
            "{\"kind\":\"deleted\",\"content\":\"kept\"}\n{\"kind\":",
        )
        .unwrap();
        let mut logs = viewer(path.clone());
        logs.read();
        assert_eq!(logs.rows.len(), 1);
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        writeln!(file, "\"edited\",\"content\":\"new version\"}}").unwrap();
        logs.read();
        assert_eq!(logs.rows.len(), 2);
        logs.read();
        assert_eq!(logs.rows.len(), 2, "refresh must not duplicate entries");
        let mut reopened = viewer(path);
        reopened.read();
        assert_eq!(reopened.rows, logs.rows);
    }
}
