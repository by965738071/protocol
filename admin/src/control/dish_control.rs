use salvo::{handler, Depot, Request};

use crate::{
    config::api_config::ApiResult, entity::Page, service::dish_service::DishService,
    vo::dish_vo::DishQueryPageRet,
};

#[handler]
pub async fn add(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    let result = DishService::add(request, depot).await;
    ApiResult::from(result)
}

#[handler]
pub async fn edit(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    let result = DishService::edit(request,depot).await;
    ApiResult::from(result)
}

#[handler]
pub async fn query_page(
    request: &mut Request,
    depot: &mut Depot,
) -> ApiResult<Page<DishQueryPageRet>> {
    let result = DishService::query_page(request, depot).await;
    ApiResult::from(result)
}
