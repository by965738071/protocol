use std::time::Duration;

use once_cell::sync::OnceCell;
use salvo::{conn::TcpListener, Listener, Router, Server, Service};
use salvo::catcher::Catcher;
use salvo::cors::Cors;
use salvo::prelude::StaticDir;
use sqlx::{ConnectOptions, Sqlite};
use sqlx::sqlite::SqliteSynchronous;

use control::dish_control;

use crate::config::app_config::CONFIG;
use crate::config::handler_config::{catcher_error, handler_auth, handler_permission};
use crate::config::log_config::config_tracing_log;
use crate::control::dish_type_control;
use crate::control::login_control::{login, logout, user_tree_menu};
use crate::control::menu_control::{add_menu, del_menu};
use crate::control::org_control::{add_org, org_page};
use crate::control::role_control::{add_role, del_role};
use crate::control::user_control::{add_user, del_user, user_page};

mod config;
mod control;
mod entity;
mod service;
mod vo;
mod wechat;

pub static SQLX: OnceCell<sqlx::Pool<Sqlite>> = OnceCell::new();

// #[global_allocator]
// static GLOBAL: MiMalloc = MiMalloc;

#[tokio::main]
pub async fn main() -> anyhow::Result<()> {
    std::env::set_var(
        "RUST_LOG",
        "tower_http=debug,sqlx=debug,salvo=debug,tokio=debug",
    );

    //console_subscriber::Builder::default().init();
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

    let cors_handler = Cors::permissive().into_handler();
    let http_addr = &CONFIG.server.http;
    let file_path = &CONFIG.server.file.path;
    let static_file_path = format!(
        "{}\\{}",
        std::env::current_dir()?.as_path().to_str().unwrap(),
        file_path
    );

    let acceptor = TcpListener::new(http_addr).bind().await;
    let router = Router::with_hoop(cors_handler)
        .push(Router::with_path("<**path>").get(StaticDir::new([static_file_path]).auto_list(true)))
        .push(Router::with_path("/login").post(login))
        .push(Router::with_path("/logout").post(logout))
        .push(
            Router::new()
                .hoop(handler_auth)
                .hoop(handler_permission)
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
                // 菜品
                .push(Router::with_path("/dish/add").post(dish_control::add))
                .push(Router::with_path("/dish/edit").post(dish_control::edit))
                .push(Router::with_path("/dish/query_page").post(dish_control::query_page))
                //菜品分类
                .push(Router::with_path("/dish_type/add").post(dish_type_control::add))
                .push(Router::with_path("/dish_type/edit").post(dish_type_control::edit))
                .push(Router::with_path("/dish_type/query_page").post(dish_type_control::query_page))
        );

    let service = Service::new(router).catcher(Catcher::default().hoop(catcher_error));
    let handler = Server::new(acceptor);
    let handle = handler.handle();
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.unwrap();
        handle.stop_graceful(None);
    });
    handler.serve(service).await;
    Ok(())
}
