#![cfg_attr(feature = "bundle", windows_subsystem = "windows")]

use dioxus::prelude::*;
use dioxus_router::prelude::*;
use layout::Wrapper;

mod index;
mod layout;

fn main() {
    dioxus_logger::init(log::LevelFilter::Debug).unwrap();
    //#[cfg(target_arch = "wasm32")]
    dioxus_web::launch(app);

    //#[cfg(not(target_arch = "wasm32"))]
    // dioxus_desktop::launch(app);
    // dioxus_desktop::launch_cfg(
    //     app,
    //     dioxus_desktop::Config::new()
    //         .with_custom_head(r#"<link rel="stylesheet" href="public/tailwind.css">"#.to_string()),
    // )
}

fn app(cx: Scope) -> Element {
    cx.render(rsx! { Router::<MyRoute> {} })
}

#[derive(Routable, Clone, Debug)]
pub enum MyRoute {
    #[route("/", index::login::Login)]
    Login,

    #[layout(Wrapper)]
    #[route("/home", index::home::Home)]
    Home,

    #[route("/first", index::first::First)]
    First,
    #[route("/second", index::second::Second)]
    Second,
}
