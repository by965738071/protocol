use salvo::{Depot, Request};

use crate::entity::{fetch_page, PaginationOptions};
use crate::entity::sys_org::SysOrg;
use crate::vo::sys_org_vo::OrgPageReq;

pub struct OrgService {}

impl OrgService {
    pub async fn add_org(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        /* let org_req = request.parse_json::<AddSysOrgReq>().await?;
         let org = SysOrg {
             org_id: None,
             org_name: org_req.org_name,
             create_time: Some(Local::now().format(DATE_FORMAT).to_string()),
             remark: None,
         };
         SysOrg::insert(DB.get().unwrap(), &org).await?;*/
        Ok(())
    }
    pub async fn org_page(request: &mut Request, depot: &mut Depot) -> anyhow::Result<crate::entity::Page<SysOrg>> {
        let page_req = request.parse_json::<OrgPageReq>().await?;
       
        let pageinate = PaginationOptions { page_no: Some(1), page_size: Some(10) };
        let pages = fetch_page::<SysOrg>("select * from sys_org", &pageinate).await?;
        Ok(pages)
    }
}