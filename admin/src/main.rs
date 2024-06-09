use salvo::{conn::TcpListener, Listener, Router, Server, Service};
use salvo::catcher::Catcher;
use salvo::cors::Cors;

use common::{appconfig::CONFIG, dbconfig::build_pool_orm};
use common::logconfig::config_tracing_log;

use crate::config::handler::{catcher_error, claims_auth_handler};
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

#[tokio::main]
pub async fn main() -> anyhow::Result<()> {
    let (_work_guard_1, _work_guard_2) = config_tracing_log()?;

    //init database;
    build_pool_orm().await?;

    let cors_handler = Cors::permissive().into_handler();
    let http_addr = &CONFIG.server.http;
    let acceptor = TcpListener::new(http_addr).bind().await;
    let router = Router::with_hoop(cors_handler)
        .push(Router::with_path("/login").post(control::index_control::login))
        .push(Router::with_path("/logout").post(control::index_control::logout))
        .push(
            Router::new()
                .hoop(claims_auth_handler)
                .push(Router::with_path("/add_user").post(add_user))
                .push(Router::with_path("/del_user").get(del_user))
                .push(Router::with_path("/page_user").post(user_page))
                .push(Router::with_path("/add_role").post(add_role))
                .push(Router::with_path("/del_role").get(del_role))
                .push(Router::with_path("/add_menu").post(add_menu))
                .push(Router::with_path("/del_menu").get(del_menu))
                .push(Router::with_path("/add_org").post(add_org))
                .push(Router::with_path("/org_page").post(org_page)),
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
