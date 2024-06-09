use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub device_id: Option<i64>,
    pub device_name: Option<String>,
    pub device_no: Option<String>,
    pub device_address: Option<String>,
    pub device_state: Option<i8>,
    pub device_picture: Option<String>,
    pub warranty_start_time: Option<String>,
    pub warranty_end_time: Option<String>,
    pub sim: Option<String>,
    pub sim_start_time: Option<String>,
    pub sim_end_time: Option<String>,
    pub battery: Option<i64>,
    pub user_id: Option<i64>,
}

rbatis::crud!(Device{});
