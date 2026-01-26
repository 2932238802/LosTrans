
use axum::Json;

use crate::model::request;
use crate::model::response;
use crate::service::bd_api_service;
use crate::AppState; 

use axum::extract::State; 

// 处理 百度的 翻译的请求
pub async fn bd_trans_handle(State(state) :State<AppState>, Json(req):Json<request::TranslationRequest>) -> Json<response::TranslationResponse>
{
    let res = bd_api_service::bd_service(
        req.text,
        req.from,
        req.to
    ).await;

    match res {
        Ok(data) =>{
            Json(response::TranslationResponse::success(data))
        }
        Err(e) => {
            Json(response::TranslationResponse::error(e))
        }
    }
}