use serde::Deserialize;


////////////////////////////////////////
/// 百度翻译的 结果
#[derive(Deserialize, Debug)]
pub struct BaiduResult {
    pub src: String,
    pub dst: String,
}

#[derive(Deserialize, Debug)]
pub struct BaiduResponse {
    pub from: Option<String>,
    pub to: Option<String>,
    pub trans_result: Option<Vec<BaiduResult>>,
    
    pub error_code: Option<serde_json::Value>, 
    pub error_msg: Option<String>,
}
////////////////////////////////////////


