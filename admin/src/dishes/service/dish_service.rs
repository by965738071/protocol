use salvo::{Depot, Request};

use crate::{dishes::{entity::dish::Dish, vo::dish_add_vo::DishAddVo}, service::get_login_user};

pub struct DishService {}

impl DishService {
    pub async fn add(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let user = get_login_user(depot).await?;
        let dish_add_vo = request.parse_json::<DishAddVo>().await?;

        let dish = Dish::new(dish_name, dish_price, dish_picture, dish_type_id, shop_id, org_id).await;
        
        

        Ok(())
    }
    pub async fn edit() -> anyhow::Result<()> {
        Ok(())
    }
}
