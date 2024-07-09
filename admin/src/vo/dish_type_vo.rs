use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DishTypeAddReq {
    pub dish_type_name: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DishTypeEditReq {
    pub dish_type_name: Option<String>,
    pub dish_type_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DishTypeQueryPageReq {
    pub dish_type_name: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub page_no: Option<i64>,
    pub page_size: Option<i64>,
}
