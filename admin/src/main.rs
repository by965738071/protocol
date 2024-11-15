use crate::config::app_config::CONFIG;
use crate::config::handler_config::catcher_error;
use crate::config::log_config::config_tracing_log;
use std::time::Duration;

use salvo::catcher::Catcher;
use salvo::cors::Cors;

use salvo::prelude::StaticDir;

use salvo::{conn::TcpListener, Listener, Router, Server, Service};

use sqlx::sqlite::SqliteSynchronous;
use sqlx::{ConnectOptions, Sqlite};

use crate::control::login_control::{login, logout, user_tree_menu};
use crate::control::menu_control::{add_menu, del_menu};
use crate::control::org_control::{add_org, org_page};
use crate::control::role_control::{add_role, del_role};
use crate::control::user_control::{add_user, del_user, user_page};
use crate::control::wx_callback_control::wx_call_back;
use crate::wechat::control::wechat_controller::{cursor, page};
use std::path::{MAIN_SEPARATOR};
use std::sync::OnceLock;

mod config;
mod control;
mod entity;
mod service;
mod util;
mod vo;
mod wechat;

mod boss;
mod wcferry;
//mod endpoints;
//mod http_server;

pub static SQLX: OnceLock<sqlx::Pool<Sqlite>> = OnceLock::new();
pub static WCFERRY: OnceLock<wcferry::WeChat> = OnceLock::new();
// #[global_allocator]
// static GLOBAL: MiMalloc = MiMalloc;

#[tokio::main]
pub async fn main() -> anyhow::Result<()> {
    let envs = &CONFIG.log.env;
    let level = envs
        .iter()
        .map(|p| format!("{}={}", p.name, p.level))
        .collect::<Vec<String>>()
        .join(",");
    std::env::set_var("RUST_LOG", level);
    let (_work_guard_1, _work_guard_2) = config_tracing_log()?;
    let db_path = &CONFIG.database.sqlite.url;
    let sqlite_connect = sqlx::sqlite::SqliteConnectOptions::new()
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5))
        .synchronous(SqliteSynchronous::Off)
        .page_size(32768)
        .pragma("cache_size", "100000")
        .pragma("temp_store", "memory")
        .foreign_keys(true)
        .log_statements(log::LevelFilter::Debug)
        .filename(db_path.replace("sqlite://", ""));

    let sqlx_pool = sqlx::sqlite::SqlitePoolOptions::new()
        .connect_with(sqlite_connect)
        .await?;
    SQLX.get_or_init(|| sqlx_pool);

    // let wcferry = wcferry::WeChat::new(true, "http://localhost:4200/wx_call_back".into())?;
    //
    // WCFERRY.get_or_init(|| { wcferry });

    let cors_handler = Cors::permissive().into_handler();
    let http_addr = &CONFIG.server.http;
    let file_path = &CONFIG.server.file.path;
    let static_file_path = format!(
        "{}{}{}",
        std::env::current_dir()?.as_path().to_str().unwrap(),
        MAIN_SEPARATOR,
        file_path
    );

    let acceptor = TcpListener::new(http_addr).bind().await;
    let router = Router::with_hoop(cors_handler)
        .push(Router::with_path("<**path>").get(StaticDir::new([static_file_path]).auto_list(true)))
        .push(Router::with_path("/login").post(login))
        .push(Router::with_path("/logout").post(logout))
        .push(Router::with_path("callback").post(wx_call_back))
        .push(
            Router::new()
                //.hoop(handler_auth)
                //.hoop(handler_permission)
                .push(Router::with_path("/user/tree_menu").post(user_tree_menu))
                .push(Router::with_path("/user/add_user").post(add_user))
                .push(Router::with_path("/user/del_user").get(del_user))
                .push(Router::with_path("/user/page_user").post(user_page))
                .push(Router::with_path("/role/add_role").post(add_role))
                .push(Router::with_path("/role/del_role").get(del_role))
                .push(Router::with_path("/menu/add_menu").post(add_menu))
                .push(Router::with_path("/menu/del_menu").get(del_menu))
                .push(Router::with_path("/org/add_org").post(add_org))
                .push(Router::with_path("/org/page_org").post(org_page))
                .push(Router::with_path("/wechat_user/page").post(page))
                .push(Router::with_path("/wechat_user/cursor").post(cursor)),
        );

    let service = Service::new(router).catcher(Catcher::default().hoop(catcher_error));
    let handler = Server::new(acceptor);
    let handle = handler.handle();
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        handle.stop_graceful(None);
    });
    handler.serve(service).await;
    Ok(())
}
// /*
// struct TokenCenter<T> {
//     value: RefCell<Option<(u64, T)>>, // (last_update time, value)
//     producer: fn() -> T,
// }

// impl<T> TokenCenter<T> {
//     fn get(&self) -> Ref<T> {
//         let value = self.value.borrow();
//         let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
//         if value.is_none() || now - value.as_ref().unwrap().0 > 1000 {
//             let new_value = (self.producer)();
//             *self.value.borrow_mut() = Some((now, new_value));
//         }
//         Ref::map(self.value.borrow(), |v| v.as_ref().unwrap().1)
//     }
// }

// struct TokenCenter1<T> {
//     value: UnsafeCell<Option<(u64, T)>>, // (last_update time, value)
//     producer: fn() -> T,
// }

// impl<T> TokenCenter1<T> {
//     fn get(&self) -> &T {
//         let value_ptr = self.value.get();
//         let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
//         let value_ref = unsafe { &mut *value_ptr };
//         //let value_ref = unsafe { &mut *value_ptr };
//         if value_ref.is_none() || now - value_ref.as_ref().unwrap().0 > 1000 {
//             let value = (self.producer)();
//             *value_ref = Some((now, value));
//         }
//         &value_ref.as_ref().unwrap().1
//     }
// }*/
