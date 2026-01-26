
use bcrypt::verify;

use sqlx::SqlitePool;
use sqlx::Row;


use crate::tool::jwt_tool;
use crate::model::request::LoginRequest;
pub struct LoServiceSucData{
    pub token :String,
    pub id : u16,
    pub name : String,
    pub avatar : String
}

pub async fn lo_service(pool : &SqlitePool, request : LoginRequest) -> Result<LoServiceSucData,u16>{

    // 找一下 用户名在不在
    let user_record = sqlx::query("SELECT id, password, name, avatar FROM users WHERE username = ?1")
    .bind(&request.username)
    .fetch_optional(pool)
    .await.map_err(|_|{
        500 as u16
    })?;

    let row = match user_record {
        Some(r) => r,
        None => return Err(404 as u16), 
    };

    // 获取 数据库 里面的值
    let db_password_hash: String = row.get("password");
    let user_id: i64 = row.get("id");
    let name:String = row.get("name");
    let avatar:String = row.get("avatar");

    // 验证对不对 
    let is_valid = verify(&request.password, &db_password_hash).map_err(|_| 500 as u16)?;

    if !is_valid {
        return Err(404 as u16); 
    }

    let token = jwt_tool::get_new_jwt(&request.username);

    Ok(
        LoServiceSucData{
            token,
            id: user_id as u16,
            name,
            avatar
        }
    )
}