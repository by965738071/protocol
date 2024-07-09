use salvo::{handler, Depot, Request};

use crate::{
    config::api_config::ApiResult,
    entity::{dish::Dish, Page},
    service::dish_service::DishService,
    vo::dish_vo::DishQueryPageRet,
};
/// 添加菜品
#[handler]
pub async fn add(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    let result = DishService::add(request, depot).await;
    ApiResult::from(result)
}

/// 编辑菜品
#[handler]
pub async fn edit(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    let result = DishService::edit(request, depot).await;
    ApiResult::from(result)
}

/// 单个查询菜品
#[handler]
pub async fn query_by_id(request: &mut Request) -> ApiResult<Option<Dish>> {
    let result = DishService::query_by_dish_id(request).await;
    ApiResult::from(result)
}

/// 分页查询菜品
#[handler]
pub async fn query_page(
    request: &mut Request,
    depot: &mut Depot,
) -> ApiResult<Page<DishQueryPageRet>> {
    let result = DishService::query_page(request, depot).await;
    ApiResult::from(result)
}
