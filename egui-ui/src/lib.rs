//隐藏Windows上的控制台窗口
#![windows_subsystem = "windows"]

use crate::components::index::index::Index;
use crate::components::login::login::Login;

// mod app;

mod components;

#[cfg(not(target_arch = "wasm32"))]
pub fn start() -> Result<(), eframe::Error> {
    let viewport = egui::ViewportBuilder::default()
        .with_title("XXX平台")
        .with_min_inner_size([200.0, 300.0]);
    // 创建视口选项，设置视口的内部大小为320x240像素
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    // 运行egui应用程序
    eframe::run_native(
        "XXX  平台", // 应用程序的标题
        options,     // 视口选项
        Box::new(|cc| {
            setup_custom_fonts(&cc.egui_ctx);
            Ok(Box::new(Application::new(cc)))
        }),
    )
}
#[derive(Clone)]
pub enum ApplicationState {
    LOGIN(Login),
    INDEX(Index),
}
//定义 MyApp 结构体
#[derive(Clone)]
struct Application {
    state: ApplicationState,
}

//MyApp 结构体 new 函数
impl Application {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            state: ApplicationState::LOGIN(Login {
                username: String::new(),
                password: String::new(),
            }),
        }
    }
}

/*fn left_ui(&mut self, ui: &mut egui::Ui) {
    ui.vertical_centered_justified(|ui| {
        ui.add_space(20.0f32);

        if ui.button("测试").clicked() {
            self.page = Page::Test;
        }

        ui.add_space(20.0f32);
        if ui.button("设置").clicked() {
            self.page = Page::Settings;
        }
    });
}*/

/*fn show_page(&mut self, ui: &mut egui::Ui) {
    match self.page {
        Page::Test => {
            self.test_ui(ui);
        }
        Page::Settings => {
            //...
        }
        Page::LOGIN => {}
    }
}*/

/*fn modal(&mut self, ui: &mut egui::Ui) {
    let ctx = ui.ctx();
    let modal = Modal::new(ctx, "init_modal");
    modal.show(|ui| {
        modal.title(ui, "Hello world!");
        modal.frame(ui, |ui| {
            modal.body(ui, "This is a modal.");
        });
        modal.buttons(ui, |ui| {
            // After clicking, the modal is automatically closed
            if modal.button(ui, "close").clicked() {
                println!("Hello world!")
            };
        });
    });

    modal.open();
    if ui.button("Open the modal").clicked() {
        // Show the modal
        modal.close();
    }
}
}*/

//实现 eframe::App trait
impl eframe::App for Application {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut transition_to_index = false;
        match &mut self.state {
            ApplicationState::LOGIN(login) => {
                login.login_ui(ctx, |success: bool| {
                    transition_to_index = success;
                });
                if transition_to_index {
                    self.state = ApplicationState::INDEX(Index::new());
                }
            }
            ApplicationState::INDEX(index) => {
                index.ui(ctx);
            }
        }
    }
}

//自定义字体
fn setup_custom_fonts(ctx: &egui::Context) {
    // 创建一个默认的字体定义对象
    let mut fonts = egui::FontDefinitions::default();

    //安装的字体支持.ttf和.otf文件
    //文件放在main.rs的同级目录下（可以自定义到其它目录）
    fonts.font_data.insert(
        "my_font".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/simsun.ttc")),
    );

    // 将字体添加到 Proportional 字体族的第一个位置
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "my_font".to_owned());

    // 将字体添加到 Monospace 字体族的末尾
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("my_font".to_owned());

    // 将加载的字体设置到 egui 的上下文中
    ctx.set_fonts(fonts);
}
