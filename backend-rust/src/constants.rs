use serde::{Deserialize, Serialize};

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
