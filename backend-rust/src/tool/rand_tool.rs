
use rand::{self, Rng};


/// 生成 一个 六位数的数字 字符串
/// 26_1_23 创建
pub fn rand_bd_salt() -> String{
    let salt = rand::random_range(100000..999999);
    salt.to_string()
}

pub fn rand_name(len: usize) -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                             abcdefghijklmnopqrstuvwxyz\
                             0123456789";
    let mut rng = rand::rng();
    (0..len)
        .map(|_| {
            let idx = rng.random_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

pub fn rand_code() -> String {
    let code = rand::random_range(1000..9999);
    code.to_string()
}