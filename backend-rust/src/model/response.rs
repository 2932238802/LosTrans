
use serde::{Serialize};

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