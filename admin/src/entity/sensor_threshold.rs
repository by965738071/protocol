use serde::{Deserialize, Serialize};

///传感器阈值实体属性
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorThreshold {
    pub sensor_id: Option<i64>,
    pub min_threshold: Option<i64>,
    pub max_threshold: Option<i64>,
    pub min_value: Option<i64>,
    pub max_value: Option<i64>,
}
rbatis::crud!(SensorThreshold{});