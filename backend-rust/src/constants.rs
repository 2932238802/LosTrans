use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

/// const 常量
pub static RE_HAS_LETTER : LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[a-zA-Z]").unwrap()
});

pub static RE_HAS_NUMBER : LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[0-9]").unwrap()
});


/// 语言的转换
/// 翻译语言类型
#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
pub enum Language {
    #[serde(rename = "auto")] 
    Auto,   
    #[serde(rename = "wyw")] 
    Wyw,    
    #[serde(rename = "en")] 
    En,    
    #[serde(rename = "zh")]
    Zh
}


impl Language {
    pub fn as_str(&self) -> &'static str {
        match self {
            Language::Auto => "auto",
            Language::Wyw => "wyw",
            Language::En => "en",
            Language::Zh => "zh"
        }
    }
}
