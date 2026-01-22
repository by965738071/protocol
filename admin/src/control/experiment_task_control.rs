use salvo::{handler, Request};

use crate::{config::api_config::ApiResult, entity::experiment_task::ExperimentTask};

#[handler]
pub async fn task_list() -> ApiResult<Vec<ExperimentTask>> {
    let result = ExperimentTask::query_task().await;
    ApiResult::from(result)
}

#[handler]
pub async fn update_status(request: &mut Request) -> ApiResult<ExperimentTask> {
    let result = ExperimentTask::update_status(request).await;
    ApiResult::from(result)
}
