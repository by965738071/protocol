use eframe::egui::{self};
use egui::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Login {
    pub username: String,
    pub password: String,
}

impl Login {
    pub fn login_ui(&mut self, ctx: &egui::Context) -> bool {
        let mut update = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(ui.available_height() / 3.0);
            ui.vertical_centered(|ui| {
                ui.group(|ui| {
                    ui.set_max_width(400f32);
                    ui.spacing_mut().item_spacing = Vec2 { x: 30f32, y: 30f32 };
                    ui.heading(egui::RichText::new("XXX系统平台"));

                    ui.label("用 户 名 称:");
                    let username_text_edit = egui::TextEdit::singleline(&mut self.username);
                    let username_ouput = username_text_edit.show(ui);

                    ui.label("密 码:");
                    let password_text_edit = egui::TextEdit::singleline(&mut self.password).password(true);
                    let password_output = password_text_edit.show(ui);


                    if ui.button("登 录").clicked() {
                        update = true;
                    };
                    ui.add_space(30f32);
                });
            });
        });
        update
    }
}
