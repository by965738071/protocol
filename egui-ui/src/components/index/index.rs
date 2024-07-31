#[derive(Clone)]
pub struct Index {}

impl Index {
    pub fn new() -> Self {
        Index {}
    }

    pub fn ui(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_panel")
            .resizable(true)
            .min_height(32.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.heading("标题栏111");
                        });
                        ui.heading("标题栏");
                    });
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
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // self.left_ui(ui);
                });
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
                ui.vertical(|ui| {
                    for i in 0..10 {
                        ui.horizontal(|ui| {
                            ui.label(i.to_string());
                            if ui.button("删除").clicked() {
                                // 删除按钮的逻辑
                            
                            }
                        });
                    }
                });

                //ui.label("主面板内容");
                //self.show_page(ui);
            });
        });
    }
}
