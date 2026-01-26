
use axum::Json;

use axum::extract::State;

use crate::model::{request, response};

use crate::service::re_api_service;
use crate::service::redis_service;


use crate::AppState;
use crate::tool::rand_tool;

/// 账号和密码的注册
pub async fn re_handle(
    State(state): State<AppState>,
    Json(re_request): Json<request::RegisterRequest>,
) -> Json<response::ReResponse> {
    
    let saved_code = redis_service::get_code_redis(&state, &re_request.username).await;
    match saved_code {
        Some(c) if c == re_request.code => {
            
            let username_copy = re_request.username.clone();

            match re_api_service::re_service(&state.pool, re_request).await {
                Ok(re_service_suc_data) => {
                    let nickname = format!("LosUser_{}", rand_tool::rand_name(4));
                    Json(response::ReResponse::success(
                        re_service_suc_data.token,
                        re_service_suc_data.id,
                        username_copy,
                        nickname,
                        "default.png".to_string(),
                    ))
                }
                Err(code) => {
                    match code {
                        400 => Json(response::ReResponse::error_by_used("该邮箱已被注册")),
                        401 => Json(response::ReResponse::error_by_format("输入格式不正确")),
                        _ => Json(response::ReResponse::error_by_server("服务器内部错误")),
                    }
                }
            }
        }
        _ => {
            Json(response::ReResponse::error_by_format("验证码错误或已过期"))
        }
    }
}



