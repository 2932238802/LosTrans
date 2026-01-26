use jsonwebtoken::encode;
use jsonwebtoken::Header;
use jsonwebtoken::EncodingKey;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use std::env;

use serde::Deserialize;
use serde::Serialize;


/// 26_1_24
/// 生成 jwt 密钥
#[derive(Debug,Serialize,Deserialize)]
pub struct Cliams{
    sub :String,
    exp :usize
}

pub fn get_new_jwt(username:&str) -> String
{
    let start= SystemTime::now();
    let since_epoch = start.duration_since(UNIX_EPOCH).unwrap();

    let one_day: usize = 24 * 60 * 60 * 2;
    let all_exp = one_day  + since_epoch.as_secs() as usize;

    let new_cliams : Cliams = Cliams { sub: username.to_owned(), exp: all_exp};

    let jwt_key = env::var("JWT_KEY").unwrap();
    let key = EncodingKey::from_secret(jwt_key.as_bytes());

    // 这个 HS256 默认是这个
    encode(&Header::default(), &new_cliams, &key).unwrap()
}