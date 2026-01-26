use redis::AsyncCommands; 

use crate::AppState;

pub async fn save_code_redis(state : &AppState, email: &str, code: &str)
    -> Result<(),String>
{
    let mut conn = state
        .redis_pool
        .get()
        .await
        .map_err(|e|
            e.to_string()
        )?;

    let key = format!("code:{}",email);

     let _: () = conn
        .set_ex(key, code, 60)
        .await
        .map_err(|e| format!("Redis 写入失败: {}", e))?;

    Ok(())
}


pub async fn get_code_redis(state: &AppState, email: &str) -> Option<String> {
    let mut conn = state.redis_pool.get().await.ok()?;
    let key = format!("code:{}", email);
    
    conn
        .get(key)
        .await
        .ok()
}