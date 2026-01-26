
use crate::model::request::RegisterRequest;
use crate::tool::rand_tool;

use bcrypt::DEFAULT_COST;
use bcrypt::hash;

use sqlx::SqlitePool;

use validator::Validate;

use crate::tool::jwt_tool;

pub struct ReServiceSucData{
    pub token :String,
    pub id : u16,
}

pub async fn re_service(pool : &SqlitePool, request : RegisterRequest) -> Result<ReServiceSucData,u16>{

    request.validate().map_err(|_|{
        401u16
    })?;

    // 先哈希加密
    let hash_password_res = hash(&request.password,DEFAULT_COST);
    let hash_password = match hash_password_res {
        Ok(string) =>{
            string
        }
        Err(e) =>{
            println!("{}",e);
            return Err(500);
        }
    };

    let name:String = format!("losname_{}",&rand_tool::rand_name(4));

    // 插入数据库
    let insert_res = sqlx::query(
        "INSERT INTO users (username,password,name) VALUES (?1,?2,?3)"
    ).bind(&request.username).bind(hash_password).bind(name).execute(pool).await;

    match insert_res {
        Ok(res) =>{
            let new_id = res.last_insert_rowid() as u16;
            let token = jwt_tool::get_new_jwt(&request.username);
            Ok(ReServiceSucData {
                token,
                id: new_id as u16,
            })
        },
        Err(e) =>{
            println!("数据库错误: {}", e);
            if e.to_string().contains("UNIQUE") {
                Err(400) 
            } else {
                Err(500)
            }
        }
    }
    
}

