
use crate::{constants::Language, tool::rand_tool};
use std::env;
use reqwest::Client;
use md5;
use crate::model::bd_response::BaiduResponse;


/// 调用 百度 api
/// text 就是 传入要翻译的数据
/// from 就是 要 翻译的语言
/// to 是要 翻译成的 语言
pub async fn bd_service(text :String , from : Language, to :Language)-> Result<String, String>
{
    let api_id = env::var("API_ID") .unwrap_or_else(|_| {
        println!("没有找到 api_key");
        String::from(" ")
    });

    let api_secret = env::var("API_SECRET").unwrap_or_else(|_| {
        println!("没有找到 api_url");
        String::from(" ")
    });

    let api_url = env::var("API_URL").unwrap_or_else(|_| {
        println!("url 错误!");
        String::from(" ")
    });

    // 之后 完善这个 
    let salt = rand_tool::rand_bd_salt(); 

    let sign_str = format!("{}{}{}{}", api_id, text, salt, api_secret);
    let sign = format!("{:x}", md5::compute(sign_str));

    let params = [
        ("q", text.as_str()),
        ("from", from.as_str()),
        ("to", to.as_str()),
        ("appid", api_id.as_str()),
        ("salt", &salt),
        ("sign", sign.as_str()),
    ];

    let client = Client::new();

    // 调用 .form(&params)
    // 自动 设置 application/x-www-form-urlencoded
    let response = client.post(api_url).form(&params).send().await.map_err(|e| e.to_string())?;

    let res_body : BaiduResponse = response.json().await.map_err(|e| {
        e.to_string()
    })?;

    if let Some(err_code) = res_body.error_code {
        let code_str = err_code.to_string().replace("\"", ""); 
        if code_str != "52000" && code_str != "0" {
            return Err(format!("百度错误({}): {}", code_str, res_body.error_msg.unwrap_or_default()));
        }
    }

    if let Some(results) = res_body.trans_result {
        if let Some(item) = results.first() {
            return Ok(item.dst.clone());
        }
    }

    Err("未能获得翻译结果".to_string())
}