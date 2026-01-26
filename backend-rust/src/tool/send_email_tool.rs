

use lettre::transport::smtp::authentication::Credentials;

use lettre::Message;
use lettre::AsyncSmtpTransport;
use lettre::AsyncTransport;
use lettre::Tokio1Executor;


pub async fn send_email(target_email : &str, code : &str) -> bool{

    let smtp = "smtp.163.com";
    let from = std::env::var("EMAIL").unwrap();
    let pd = std::env::var("EMAIL_CODE").unwrap();

    let email = Message::builder()
    .from(from.parse().unwrap())
    .to(target_email.parse().unwrap())
    .subject("[LosTrans] 您的注册验证码")
    .body(format!("您好,您的验证码是:{},有效时间1分钟",code))
    .map_err(|_|{
        false
    })
    .unwrap();

    let creds = Credentials::new(from.to_string(), pd.to_string());

    let mailer = AsyncSmtpTransport::<Tokio1Executor>::relay(smtp)
    .unwrap()
    .credentials(creds)
    .build();

    match mailer.send(email).await {
        Ok(_) => true,
        Err(e) => false
    }
}