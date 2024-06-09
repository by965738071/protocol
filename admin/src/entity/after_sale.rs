use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AfterSale {
    pub after_id: Option<i64>,
    pub user_id: Option<i64>,
    pub device_id: Option<i64>,
    pub after_time: Option<String>,
    pub device_detail: Option<String>,
    pub factory_address: Option<String>,
    pub factory_contacts: Option<String>,
    pub factory_phone: Option<String>,
    pub customer_address: Option<String>,
    pub customer_contacts: Option<String>,
    pub customer_phone: Option<String>,
    pub state: Option<i8>,
}

pub enum AfterSaleEnum {
    APPLY = 1,
    Finished = 0,
}
rbatis::impl_select_page!(AfterSale{page(state:Option<i8>,start_after_time:Option<String>,end_after_time:Option<String>) => "
    `where 1=1`
    if state !=null:
        and state = #{state}
    if start_after_time !=null:
        and after_time >=#{start_after_time}
    if end_after_time !=null:
        and after_time <= #{end_after_time}
"});

rbatis::crud!(AfterSale{});
rbatis::impl_select!(AfterSale{query_by_state_user(user_id:i64,device_id:i64) =>
    "`where user_id = #{user_id} and device_id = #{device_id}`"
});
rbatis::impl_update!(AfterSale{update_state(after_id:i64,state:i64) => "
    `update state = #{state}`
    `where sale_id = #{sale_id}`
"});