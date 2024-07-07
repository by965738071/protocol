use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

/// 添加菜品参数
///
/// dish_name:菜品名称，
///
/// dish_picture:菜品图片
///
/// dish_price:菜品价格（单位：分）
///
/// dish_type_id:菜品分类ID
///
/// shop_id:店铺ID
///
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DishAddReq {
    pub dish_name: Option<String>,
    pub dish_picture: Option<String>,
    pub dish_price: Option<i64>,
    pub dish_type_id: Option<i64>,
    pub shop_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DishEditReq {
    pub dish_id: Option<i64>,
    pub dish_name: Option<String>,
    pub dish_picture: Option<String>,
    pub dish_price: Option<i64>,
    pub dish_type_id: Option<i64>,
}

/// 菜品分页查询参数
///
/// dish_name: 菜品名称
///
/// dish_price: 菜品加个  单位：分
///
/// dish_type_name:菜品类型
///
/// shop_name:店铺名称
///
/// page_no: 页数
///
/// page_size: 条数
///
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DishQueryPageReq {
    pub dish_name: Option<String>,
    pub dish_price: Option<i64>,
    pub dish_type_name: Option<i64>,
    pub shop_name: Option<i64>,
    pub page_no: Option<i64>,
    pub page_size: Option<i64>,
}

/// 菜品分页对象
///
/// dish_name: 菜品名称
///
/// dish_price:菜品加个 单位：分
///
/// dish_type_id: 菜品类型Id
///
/// dish_type_name:菜品类型名称
///
/// dish_picture: 菜品图片
///
/// shop_id: 店铺Id
///
/// shop_name:店铺名称
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DishQueryPageRet {
    pub dish_name: Option<String>,
    pub dish_price: Option<i64>,
    pub dish_type_id: Option<i64>,
    pub dish_type_name: Option<String>,
    pub dish_picture: Option<String>,
    pub shop_id: Option<i64>,
    pub shop_name: Option<String>,
}
