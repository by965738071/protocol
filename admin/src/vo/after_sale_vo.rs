use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AfterSalePageReq {
    pub page_no: Option<u64>,
    pub page_size: Option<u64>,
    pub start_after_time: Option<String>,
    pub end_after_time: Option<String>,
    pub state: Option<i8>,
}