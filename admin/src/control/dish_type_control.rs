use salvo::Depot;
use salvo::handler;
use salvo::Request;

use crate::config::api_config::ApiResult;
use crate::entity::dish_type::DishType;
use crate::entity::Page;
use crate::service::dish_type_service::DishTypeService;

/// 添加菜品分类
#[handler]
pub async fn add(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    let result = DishTypeService::add(request, depot).await;
    ApiResult::from(result)
}
/// 编辑菜品分类
#[handler]
pub async fn edit(request: &mut Request, depot: &mut Depot) -> ApiResult<()> {
    let result = DishTypeService::edit(request, depot).await;
    ApiResult::from(result)
}

///查询单个菜品分类
#[handler]
pub async fn query_one(request: &mut Request, depot: &mut Depot) -> ApiResult<Option<DishType>> {
    let result = DishTypeService::query_by_id(request, depot).await;
    ApiResult::from(result)
}
/// 菜品分类分页列表
#[handler]
pub async fn query_page(request: &mut Request, depot: &mut Depot) -> ApiResult<Page<DishType>> {
    let result = DishTypeService::query_page(request, depot).await;
    ApiResult::from(result)
}
