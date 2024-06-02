use serde::Serialize;

pub mod menu;
pub mod role;
pub mod role_menu;
pub mod user;
pub mod user_role;

const DEFAULT_PAGE_SIZE: i64 = 10;

#[derive(Serialize, Debug)]
pub struct Paginate<T> {
    pub total: i64,
    pub total_page: i64,
    pub last_id: i64,
    pub page_size: i64,
    pub data: Vec<T>,
}

impl<T: Serialize> Paginate<T> {
    pub fn new(total: i64, last_id: i64, data: Vec<T>) -> Self {
        let total_page = f64::ceil(total as f64 / DEFAULT_PAGE_SIZE as f64) as i64;
        Self {
            total,
            last_id,
            total_page,
            page_size: DEFAULT_PAGE_SIZE,
            data,
        }
    }
    pub fn has_prev(&self) -> bool {
        self.last_id > 0
    }
    pub fn has_next(&self) -> bool {
        self.last_id < self.last_page()
    }
    pub fn last_page(&self) -> i64 {
        self.total_page - 1
    }
}
