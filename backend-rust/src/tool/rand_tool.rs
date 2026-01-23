
use rand;


/// 生成 一个 六位数的数字 字符串
/// 26_1_23 创建
pub fn rand_bd_salt() -> String{
    let salt = rand::random_range(100000..999999);
    salt.to_string()
}