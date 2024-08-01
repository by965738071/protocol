use crate::components::basic::page::ApplicationPage;

#[derive(Clone)]
pub struct UserManager {
    pub user_manager_state: UserManagerState,
}

#[derive(Clone)]
pub enum UserManagerState {
    Add,
    Edit,
    List,
}

impl UserManager {
    pub fn default() -> Self {
        UserManager {
            user_manager_state: UserManagerState::List,
        }
    }
}


impl ApplicationPage for UserManager {
    fn show(&mut self, ctx: &egui::Context) {
        match self.user_manager_state {
            UserManagerState::Add => self.show_add(ctx),
            UserManagerState::Edit => self.show_edit(ctx),
            UserManagerState::List => self.show_list(ctx),
        }
    }
    fn show_list(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            println!("hello");
            ui.vertical_centered(|ui| {
                ui.heading("列表页面");
            });
        });
    }

    fn show_edit(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("编辑页面");
            });
        });
    }

    fn show_add(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("添加页面");
            });
        });
    }
}
