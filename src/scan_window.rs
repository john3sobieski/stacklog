//! Scanner window: QR code with the address and the list of scanned codes.

use std::sync::mpsc::Receiver;
use std::time::Duration;

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};

use crate::models::Category;
use crate::scan::{Barcode, CodeKind, ScanEvent, ScanServer};
use crate::theme;

pub enum ScanAction {
    None,
    Close,
    Add(Barcode, Category),
}

pub struct ScanPanel {
    /// (barcode, title) of the items already in the library.
    pub known: Vec<(String, String)>,
    server: ScanServer,
    events: Receiver<ScanEvent>,
    codes: Vec<Barcode>,
    failed: bool,
    self_test: String,
    stopped: Option<String>,
}

impl ScanPanel {
    pub fn start() -> Result<Self, String> {
        let (server, events) = ScanServer::start()?;
        Ok(Self { known: Vec::new(), server, events, codes: Vec::new(), failed: false, self_test: "Self-test: running".into(), stopped: None })
    }

    /// Draws the window and reports what the user picked.
    pub fn show(&mut self, ctx: &egui::Context, accent: Color32) -> ScanAction {
        for event in self.events.try_iter() {
            match event {
                ScanEvent::Found(code) => {
                    self.failed = false;
                    if !self.codes.contains(&code) {
                        self.codes.push(code);
                    }
                }
                ScanEvent::NotRecognized => self.failed = true,
                ScanEvent::SelfTest(Ok(())) => self.self_test = "Self-test: OK".into(),
                ScanEvent::SelfTest(Err(e)) => self.self_test = format!("Self-test failed: {e}"),
                ScanEvent::Stopped(e) => self.stopped = Some(format!("Server stopped: {e}")),
            }
        }
        // Server events do not wake egui, so poll.
        ctx.request_repaint_after(Duration::from_millis(200));
        let mut close = false;
        let mut add = None;
        egui::Window::new("phone_scanner")
            .title_bar(false)
            .frame(theme::window_frame())
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(360.0);
                close = theme::window_header(ui, "Phone scanner", accent);
                ui.label("Scan with your phone (same Wi-Fi). Home networks only: no encryption.");
                ui.label("Page does not open? Set this PC's network to Private and allow Stacklog in the firewall.");
                qr_ui(ui, &self.server.url);
                ui.add(egui::Label::new(&self.server.url).wrap());
                ui.label(&self.self_test);
                if let Some(error) = &self.stopped {
                    ui.label(error);
                }
                if self.failed {
                    ui.label("Last photo was not recognized.");
                }
                egui::ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
                    for (index, code) in self.codes.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.monospace(code.as_str());
                            // A barcode cannot tell a CD from a DVD, so the user picks.
                            let choices: &[(&str, Category)] = match code.kind() {
                                CodeKind::Book => &[("Add book", Category::Book)],
                                CodeKind::Disc => &[("CD", Category::Music), ("DVD / Blu-ray", Category::Movie)],
                            };
                            for &(label, category) in choices {
                                if ui.button(label).clicked() {
                                    add = Some((index, category));
                                }
                            }
                        });
                        if let Some((_, title)) = self.known.iter().find(|(stored, _)| code.matches(stored)) {
                            ui.label(format!("Already in library: {title}"));
                        }
                    }
                });
            });
        match add {
            Some((index, category)) => ScanAction::Add(self.codes.remove(index), category),
            None if close => ScanAction::Close,
            None => ScanAction::None,
        }
    }
}

fn qr_ui(ui: &mut egui::Ui, text: &str) {
    let Ok(code) = qrcode::QrCode::new(text.as_bytes()) else { return };
    let width = code.width();
    let module = 5.0_f32;
    // Four white modules around the code are required for scanning.
    let side = (width + 8) as f32 * module;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
    for (i, color) in code.to_colors().into_iter().enumerate() {
        if color == qrcode::Color::Dark {
            let cell = Pos2::new((i % width + 4) as f32, (i / width + 4) as f32);
            let min = rect.min + cell.to_vec2() * module;
            ui.painter().rect_filled(Rect::from_min_size(min, Vec2::splat(module)), 0.0, Color32::BLACK);
        }
    }
}
