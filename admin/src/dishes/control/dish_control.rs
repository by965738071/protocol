use salvo::{handler, Depot, Request};

use crate::{config::api_config::ApiResult, dishes::service::dish_service::DishService};

#[handler]
pub async fn add(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    let result = DishService::add(request,depot).await;
    ApiResult::from(result)
}

#[handler]
pub async fn edit() -> anyhow::Result<()> {
    let result = DishService::edit().await;
    ApiResult::from(result)
}
