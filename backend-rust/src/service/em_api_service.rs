

use crate::tool::send_email_tool;

/// 发送邮件
pub async fn em_service(email : &str,code :&str) -> bool{
    send_email_tool::send_email(&email,&code).await
}