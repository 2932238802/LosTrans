use axum::Json;
use axum::extract::State;

use crate::model::response;
use crate::model::request;

use crate::AppState;
use crate::tool::rand_tool;

use crate::service::redis_service;
use crate::service::em_api_service;

/// 发送 验证码
pub async fn em_handle(
    State(state) :State<AppState>,
    Json(email) : Json<request::EmailRequest>   
) 
     -> Json<response::EmResponse>
{
    let target = email.email;
    let code = rand_tool::rand_code();

    if let Err(e)= redis_service::save_code_redis(&state, &target, &code)
        .await
        {
            return Json(response::EmResponse::error_by_server(format!("redis 发生错误{}",e).as_str()));
        };

    match em_api_service::em_service(&target, &code).await
    {
        true =>{
            Json(response::EmResponse::success("验证码发送成功"))
        }
        false =>{
            Json(response::EmResponse::error_by_server("邮件发送失败,服务器问题"))
        }
    }
}