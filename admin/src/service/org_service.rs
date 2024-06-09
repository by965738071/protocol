use chrono::Local;
use rbatis::{Page, PageRequest};
use salvo::{Depot, Request};

use common::dbconfig::DB;

use crate::entity::sys_org::SysOrg;
use crate::vo::sys_org_vo::{AddSysOrgReq, OrgPageReq};

pub struct OrgService {}

impl OrgService {
    pub async fn add_org(request: &mut Request, depot: &mut Depot) -> anyhow::Result<()> {
        let org_req = request.parse_json::<AddSysOrgReq>().await?;
        let org = SysOrg {
            org_id: None,
            org_name: org_req.org_name,
            create_time: Some(Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
            remark: None,
        };
        SysOrg::insert(DB.get().unwrap(), &org).await?;
        Ok(())
    }
    pub async fn org_page(request: &mut Request, depot: &mut Depot) -> anyhow::Result<Page<SysOrg>> {
        let page_req = request.parse_json::<OrgPageReq>().await?;
        let req_page = PageRequest::new(page_req.page_no.unwrap_or(1), page_req.page_size.unwrap_or(10));
        let page = SysOrg::org_page(DB.get().unwrap(), &req_page, page_req.org_name).await?;
        Ok(page)
    }
}