use egui_extras::Column;

#[derive(Debug, Clone)]
pub enum IndexState {
    Index,
    UserManager,
    ResourceManager,
}

#[derive(Clone)]
pub struct Index {
    index_state: IndexState,
}

#[allow(clippy::new_without_default)]
impl Index {
    pub fn new() -> Self {
        Index {
            index_state: IndexState::Index,
        }
    }

    pub fn show(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_panel")
            .resizable(true)
            .min_height(32.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let button_size = egui::vec2(50.0, 50.0);
                    let button_style = egui::Button::new("用户管理")
                        .fill(egui::Color32::from_rgb(100, 150, 240)) // 背景颜色
                        .stroke(egui::Stroke::new(
                            2.0,
                            egui::Color32::from_rgb(50, 100, 200),
                        ));
                    if ui.add_sized(button_size, button_style).clicked() {
                        self.index_state = IndexState::UserManager;
                    }
                });
            });

        egui::SidePanel::left("left_panel")
            .resizable(true)
            .default_width(150.0)
            .width_range(80.0..=200.0)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("左导航栏");
                });
                egui::ScrollArea::vertical().show(ui, |ui| {});
            });

        egui::SidePanel::right("right_panel")
            .resizable(true)
            .default_width(150.0)
            .width_range(80.0..=200.0)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("右导航栏");
                });
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label("右导航栏内容");
                });
            });

        egui::TopBottomPanel::bottom("bottom_panel")
            .resizable(false)
            .min_height(0.0)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("状态栏");
                });
                ui.vertical_centered(|ui| {
                    ui.label("状态栏内容");
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("主面板");
            });
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui_extras::TableBuilder::new(ui)
                    .columns(Column::auto().resizable(true), 3)
                    .header(20.0, |mut header| {
                        header.col(|ui| {
                            ui.label("第一列");
                        });
                        header.col(|ui| {
                            ui.label("第二列");
                        });
                        header.col(|ui| {
                            ui.label("第三列");
                        });
                    })
                    .body(|mut body| {
                        for i in 0..100 {
                            body.row(30., |mut table_row| {
                                table_row.col(|cell| {
                                    cell.horizontal(|cell_horizontal| {
                                        cell_horizontal.label(i.to_string());
                                    });
                                });

                                table_row.col(|cell| {
                                    cell.horizontal(|cell_horizontal| {
                                        cell_horizontal.label((i * 5).to_string());
                                    });
                                });
                                table_row.col(|cell| {
                                    cell.horizontal(|cell_horizontal| {
                                        cell_horizontal.label(i.to_string());
                                    });
                                });
                            });
                        }
                    });
            });
        });
    }
}
