use crate::{
    entity::{fetch_page, PaginationOptions},
    service::DATE_FORMAT,
    SQLX,
};
use anyhow::anyhow;
use chrono::Local;
use ormlite::{model::ModelBuilder, Model};
use salvo::Request;
use serde::{Deserialize, Serialize};

use super::Page;

pub enum ExperimentTaskStatusEnum {
    //准备阶段
    Prepartion = 0,
    //初始化阶段
    Initialization = 1,
    //运行阶段
    Running = 2,
    //停止阶段
    Shutdown = 3,
    //分析阶段
    Analysis = 4,
}

#[derive(Debug, Serialize, Deserialize, Model)]
pub struct ExperimentTask {
    //任务id
    #[ormlite(primary_key)]
    pub task_id: Option<i64>,
    //任务名称
    pub task_name: Option<String>,
    //任务类型
    pub task_type: Option<String>,
    //任务所在测控厅
    pub task_hall: Option<String>,
    //任务开始时间
    pub start_time: Option<String>,
    //任务结束时间
    pub end_time: Option<String>,
    //创建时间
    pub create_time: Option<String>,
    //状态
    pub status: Option<u8>,
}

impl ExperimentTask {
    pub fn new(
        task_name: String,
        task_type: String,
        task_hall: String,
        start_time: String,
        end_time: String,
        status: u8,
    ) -> ExperimentTask {
        ExperimentTask {
            task_id: None,
            task_name: Some(task_name),
            task_type: Some(task_type),
            task_hall: Some(task_hall),
            start_time: Some(start_time),
            end_time: Some(end_time),
            create_time: Some(Local::now().format(DATE_FORMAT).to_string()),
            status: Some(status),
        }
    }

    pub async fn query_task() -> anyhow::Result<Vec<ExperimentTask>> {
        let sqlx = SQLX.get().ok_or(anyhow!("db error"))?;
        let mut acquire = sqlx.acquire().await?;
        let result = ExperimentTask::select().fetch_all(&mut *acquire).await?;
        Ok(result)
    }

    pub async fn query_task_by_id(id: i64) -> anyhow::Result<Option<ExperimentTask>> {
        let sqlx = SQLX.get().ok_or(anyhow!("db error"))?;
        let mut acquire = sqlx.acquire().await?;
        let result = ExperimentTask::select()
            .where_bind("id", id)
            .fetch_optional(&mut *acquire)
            .await?;
        Ok(result)
    }

    pub async fn query_task_page(
        page_no: Option<i64>,
        page_size: Option<i64>,
    ) -> anyhow::Result<Page<ExperimentTask>> {
        let sql = "select * from experiment_task";
        let page =
            fetch_page::<ExperimentTask>(sql, &PaginationOptions { page_no, page_size }).await?;
        Ok(page)
    }

    pub async fn update_status(request: &mut Request) -> anyhow::Result<ExperimentTask> {
        let experiment_task_status = request.parse_json::<ExperimentTask>().await?;

        let db = SQLX.get().ok_or(anyhow!("db error"))?;
        let result = ExperimentTaskBuilder::default()
            .status(experiment_task_status.status)
            .build()
            .update_partial()
            .update(db)
            .await?;
        Ok(result)
    }
}
