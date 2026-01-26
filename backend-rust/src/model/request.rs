

use serde::Deserialize;

use crate::constants::Language;
use validator::Validate;
use validator::ValidationError;
use validator::ValidationErrors;
use regex::Regex;
use crate::constants;


//////////////////////////////////////////////////////
/// 翻译的请求结构
/// 26_1_23
#[derive(Deserialize)]
pub struct TranslationRequest{
    pub text: String,
    pub from: Language,
    pub to: Language,
}
//////////////////////////////////////////////////////




//////////////////////////////////////////////////////
/// 注册的请求结构
// {
//     username : "123",
//     password : "1234asdf",
//     code : "qwer",
// }
/// 验证密码
fn validate_password(password:&String) -> Result<(),ValidationError>{
    if !constants::RE_HAS_NUMBER.is_match(&password){
        return Err(ValidationError::new("密码必须有数字"));
    }
    if !constants::RE_HAS_LETTER.is_match(&password){
        return Err(ValidationError::new("密码必须有字母"));
    }
    Ok(())
}


/// 注册的请求体
#[derive(Deserialize,Validate)]
pub struct  RegisterRequest{

    // 账号 就用邮箱
    #[validate(email(message="账号得是邮箱!"))]
    pub username:String,
    
    // 密码
     #[validate(
        length(min = 8, message = "至少得有八位"),
        custom(function = "validate_password")
    )]
    pub password:String,

    // 验证码
    #[validate(length(min = 4 , message = "验证码为4位"))]
    pub code : String,
}
//////////////////////////////////////////////////////



//////////////////////////////////////////////////////
/// 登陆的请求体
#[derive(serde::Deserialize)] 
pub struct LoginRequest{
    pub username : String,
    pub password : String
}
//////////////////////////////////////////////////////

#[derive(serde::Deserialize)] 
pub struct  EmailRequest{
    pub email :String
}