pub trait ApplicationPage {
    fn show(&mut self, ctx: &egui::Context);
    fn show_list(&mut self, ctx: &egui::Context);
    fn show_edit(&mut self, ctx: &egui::Context);
    fn show_add(&mut self, ctx: &egui::Context);
}
