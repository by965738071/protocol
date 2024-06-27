//隐藏Windows上的控制台窗口
#![windows_subsystem = "windows"]

use egui::Vec2;
use egui_modal::Modal;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::components::login::Login;

mod app;
mod components;
#[cfg(not(target_arch = "wasm32"))]
pub fn start() -> Result<(), eframe::Error> {
     

    let viewport = egui::ViewportBuilder::default()
        .with_title("XXX平台")
        .with_min_inner_size([1500.0, 800.0]);
    // 创建视口选项，设置视口的内部大小为320x240像素
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    
    // 运行egui应用程序
    eframe::run_native(
        "XXX  平台", // 应用程序的标题
        options,       // 视口选项
        Box::new(|cc| {
            //setup_custom_fonts(&cc.egui_ctx);
            // 为我们提供图像支持
           // egui_extras::install_image_loaders(&cc.egui_ctx);
            // 创建并返回一个实现了eframe::App trait的对象
    
            Box::new(MyApp::new(cc))
        }),
    )
}
#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
#[wasm_bindgen]
pub struct WebHandle {
    runner: eframe::WebRunner,
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl WebHandle {
    /// Installs a panic hook, then returns.
    #[allow(clippy::new_without_default)]
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        eframe::WebLogger::init(log::LevelFilter::Debug).ok();

        Self {
            runner: eframe::WebRunner::new(),
        }
    }

    /// Call this once from JavaScript to start your app.
    #[wasm_bindgen]
    pub async fn start(&self, canvas_id: &str) -> Result<(), wasm_bindgen::JsValue> {
        self.runner
            .start(
                canvas_id,
                eframe::WebOptions::default(),
                Box::new(|cc| {
                    setup_custom_fonts(&cc.egui_ctx);
                    Box::new(MyApp::new(cc))
                }),
            )
            .await
    }

    // The following are optional:

    /// Shut down eframe and clean up resources.
    #[wasm_bindgen]
    pub fn destroy(&self) {
        self.runner.destroy();
    }

    /// The JavaScript can check whether or not your app has crashed:
    #[wasm_bindgen]
    pub fn has_panicked(&self) -> bool {
        self.runner.has_panicked()
    }

    #[wasm_bindgen]
    pub fn panic_message(&self) -> Option<String> {
        self.runner.panic_summary().map(|s| s.message())
    }

    #[wasm_bindgen]
    pub fn panic_callstack(&self) -> Option<String> {
        self.runner.panic_summary().map(|s| s.callstack())
    }
}

//导航枚举
enum Page {
    LOGIN,
    Test,
    Settings,
}

//定义 MyApp 结构体
struct MyApp {
    page: Page,
}

//MyApp 结构体 new 函数
impl MyApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // 结构体赋初值
        Self { page: Page::LOGIN }
    }

    fn left_ui(&mut self, ui: &mut egui::Ui) {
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
    }

    fn show_page(&mut self, ui: &mut egui::Ui) {
        match self.page {
            Page::Test => {
                self.test_ui(ui);
            }
            Page::Settings => {
                //...
            }
            Page::LOGIN => {}
        }
    }
    fn test_ui(&mut self, ui: &mut egui::Ui) {}


    fn main_ui(&mut self, ui: &mut egui::Ui) {
        egui::TopBottomPanel::top("top_panel")
            .resizable(true)
            .min_height(32.0)
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("标题栏");
                    });
                });
            });

        egui::SidePanel::left("left_panel")
            .resizable(true)
            .default_width(150.0)
            .width_range(80.0..=200.0)
            .show_inside(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("左导航栏");
                });
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.left_ui(ui);
                });
            });

        egui::SidePanel::right("right_panel")
            .resizable(true)
            .default_width(150.0)
            .width_range(80.0..=200.0)
            .show_inside(ui, |ui| {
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
            .show_inside(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("状态栏");
                });
                ui.vertical_centered(|ui| {
                    ui.label("状态栏内容");
                });
            });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("主面板");
            });
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label("主面板内容");
                self.show_page(ui);
            });
        });
    }

    fn modal(&mut self, ui: &mut egui::Ui) {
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
        /* if ui.button("Open the modal").clicked() {
            // Show the modal
            modal.close();
        } */
    }
}

//实现 eframe::App trait
impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        //设置主题
        let mut username = String::from("hello");
        let mut password = String::from("");
      
        egui::CentralPanel::default().show(&ctx,|ui| {
           
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.label("Advanced usage of ");
                ui.code("TextEdit");
                ui.label(".");
                
            });
           

        });
        
        /* ctx.set_visuals(egui::Visuals::light());
         // 在中央面板上显示egui界面
         egui::CentralPanel::default().show(ctx, |ui| {
             // Login::default().login_ui(ctx);
             let mut update = false;
             egui::CentralPanel::default().show(ctx, |ui| {
                 ui.add_space(ui.available_height() / 3.0);
                 ui.vertical_centered(|ui| {
                     ui.group(|ui| {
                         ui.set_max_width(400f32);
                         ui.spacing_mut().item_spacing = Vec2 { x: 30f32, y: 30f32 };
                         ui.heading(egui::RichText::new("XXX系统平台"));
 
                         ui.label("用 户 名 称:");
                         let username_text_edit = egui::TextEdit::multiline(&mut username);
                         let username_ouput = username_text_edit.show(ui);
 
                         ui.label("密 码:");
                         let password_text_edit = egui::TextEdit::singleline(&mut  password).password(true);
                         let password_output = password_text_edit.show(ui);
 
 
                         if ui.button("登 录").clicked() {
                             update = true;
                         };
                         ui.add_space(30f32);
                     });
                 });
             });
             
         });*/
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
