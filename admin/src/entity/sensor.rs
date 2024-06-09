use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sensor {
    pub sensor_id: Option<i64>,
    pub sensor_name: Option<String>,
    pub sensor_no: Option<String>,
    pub sensor_type: Option<i32>,
    pub min_threshold: Option<f64>,
    pub max_threshold: Option<f64>,
    pub picture: Option<String>,
    pub device_id: Option<i64>,
    pub state: Option<i8>,
    
}
rbatis::crud!(Sensor{});