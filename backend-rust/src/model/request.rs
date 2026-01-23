

use serde::Deserialize;

use crate::constants::Language;

/// 翻译的请求结构
/// 26_1_23
#[derive(Deserialize)]
pub struct TranslationRequest{
    pub text: String,
    pub from: Language,
    pub to: Language,
}