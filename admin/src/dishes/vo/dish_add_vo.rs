use serde::{Deserialize, Serialize};

/// 添加菜品vo
/// dish_name:菜品名称，
/// dish_picture:菜品图片
/// dish_price:菜品价格（单位：分）
/// dish_type_id:菜品分类ID
/// shop_id:店铺ID
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DishAddVo {
    pub dish_name: Option<String>,
    pub dish_picture: Option<String>,
    pub dish_price: Option<i64>,
    pub dish_type_id: Option<i64>,
    pub shop_id: Option<i64>,
}
