
use serde::{Serialize};
use serde::Deserialize;


////////////////////////////////////////
/// 翻译返回
/// code 500 
#[derive(Serialize)]
pub struct TranslationResponse {
    pub code: u16,
    pub result: String,
    pub data: Option<String>, 
}
impl TranslationResponse {

    /// success
    /// res 就是 api 翻译的结果
    pub fn success(res : String) -> Self {
        TranslationResponse { code: 200 , result: "翻译成功!".to_string(), data: Some(res) }
    }

    /// error
    /// res 就是 错误信息
    pub fn error(res : String) -> Self {
        TranslationResponse { code: 500 , result: "翻译失败!".to_string(), data: Some(res) }
    }
}
////////////////////////////////////////




////////////////////////////////////////
/// 注册的回复结果
// 注册成功
// {
//     "code" : "200",
//     "message" : "注册成功",
//     "data":
//     {
//         "token" : "231dashd01hd1h903gh1",
//         "userinfo":{
//             "id" : "123",
//             "username" : "123@163.com",
//             "name" : "wjc",
//             "avator" : "https:/image..."
//         }
//     }
// }

// // 注册失败
// {
//     "code" : "400",
//     "message" : "已经注册过了",
// }

// // 注册失败
// {
//     "code" : "401",
//     "message" : "输入格式不正确",
// }

// // 注册失败
// {
//     "code" : "500",
//     "message" : "服务器崩溃",
// }
#[derive(Serialize)]
struct ReResponseDataUserInfo{
    id : u16,
    username: String, 
    name : String,
    avatar: String
}

#[derive(Serialize)]
struct ReResponseData{
    token : String,
    userinfo : ReResponseDataUserInfo
}


#[derive(Serialize)]
pub struct ReResponse{
    code : u16,
    message: String,
    data : Option<ReResponseData>
}


impl ReResponse {
    pub fn success(token: String, id: u16, username: String, name: String, avatar: String) -> Self {
        ReResponse {
            code: 200,
            message: "注册成功!".to_string(),
            data: Some(ReResponseData{
                token,
                userinfo: ReResponseDataUserInfo {
                    id,
                    username,
                    name,
                    avatar,
                },
            }),
        }
    }

    // 格式错误
    pub fn error_by_format(err_msg:  &str) -> Self {
        ReResponse {
            code: 400,
            message: err_msg.to_owned(),
            data:None, 
        }
    }

    // 注册过了
    pub fn error_by_used(err_msg: &str) -> Self {
        ReResponse {
            code: 401,
            message: err_msg.to_owned(),
            data: None, 
        }
    }


    // 服务器崩溃
    pub fn error_by_server(err_msg:  &str) -> Self {
        ReResponse {
            code: 500,
            message: err_msg.to_owned(),
            data: None, 
        }
    }


    // 验证码 不对
    pub fn error_by_code(err_msg:  &str) -> Self {
        ReResponse {
            code: 450,
            message: err_msg.to_owned(),
            data: None, 
        }
    }
}

////////////////////////////////////////





////////////////////////////////////////
// 登录的回复结果

#[derive(Serialize)]
struct LoResponseDataUserInfo{
    id : u16,
    username: String, 
    name : String,
    avatar: String
}

#[derive(Serialize)]
struct LoResponseData{
    token : String,
    userinfo : LoResponseDataUserInfo
}


#[derive(Serialize)]
pub struct LoResponse{
    code : u16,
    message: String,
    data : Option<LoResponseData>
}


impl LoResponse {
    pub fn success(token: String, id: u16, username: String, name: String, avatar: String) -> Self {
        LoResponse {
            code: 200,
            message: "登录成功!".to_string(),
            data: Some(LoResponseData {
                token,
                userinfo: LoResponseDataUserInfo {
                    id,
                    username,
                    name,
                    avatar,
                },
            }),
        }
    }

    // 密码错误
    pub fn error_by_err(err_msg:  &str) -> Self {
        LoResponse {
            code: 404,
            message: err_msg.to_owned(),
            data: None, 
        }
    }


    // 服务器崩溃
    pub fn error_by_server(err_msg:  &str) -> Self {
        LoResponse {
            code: 500,
            message: err_msg.to_owned(),
            data: None, 
        }
    }
}

////////////////////////////////////////



////////////////////////////////////////
#[derive(Serialize)]
pub struct EmResponse{
    code : u16,
    message: String
}

impl EmResponse {
    pub fn success(msg :&str) -> Self{
        EmResponse{
            code:200,
            message:msg.to_owned()
        }
    }
    pub fn error_by_err(msg :&str) -> Self {
        EmResponse{
            code:400,
            message:msg.to_owned()
        }
    }
    pub fn error_by_server(msg :&str)-> Self {
        EmResponse{
            code:500,
            message:msg.to_owned()
        }
    }
}
////////////////////////////////////////
