

use axum::Json;
use axum::extract::State;

use crate::model::{request, response};
use crate::service::lo_api_service::*;
use crate::AppState;
/// 登陆 
pub async fn lo_handle(
    State(state) : State<AppState> , 
    Json(lo_request) : Json<request::LoginRequest>
) -> Json<response::LoResponse>
{
    let user_name =  lo_request.username.clone(); 
    let res = lo_service(&state.pool,lo_request).await;
    match res{
        Ok(lo_service_suc_data)=>
        {
            Json(response::LoResponse::success(
                lo_service_suc_data.token, 
                lo_service_suc_data.id, 
                user_name, 
                lo_service_suc_data.name,
                lo_service_suc_data.avatar
            ))
        }
        Err(code) =>{
            match code{
                500u16 =>{
                    Json(response::LoResponse::error_by_server("服务器内部错误"))
                }
                404u16 =>{
                    Json(response::LoResponse::error_by_err("密码错误或用户已经存在"))
                }
                _ =>{
                    Json(response::LoResponse::error_by_server("服务器内部错误"))
                }
            }
        }
    }
}

