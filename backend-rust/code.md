- 200 OK
- 201 返回所需要的数据
- 204 资源创建成功
- 206 请求成功 但是 没有返回对应的数据

- 400 客户端错误
- 401 请求格式错误
- 403 没有认证 伙计
- 404 没有找到 
- 405 请求的 url 找不到
- 409 请求超时

- 500 服务器 错误
- 504 服务不可用


---
注册的逻辑

```json
// 发送的请求

{
    "username": "123@163.com",
    "password": "u1dua123",
    "code" : 123
}
```

```json
// 注册成功
{
    "code" : 200,
    "message" : "注册成功",
    "data":
    {
        "token" : "231dashd01hd1h903gh1",
        "userinfo":{
            "id" : 123,
            "username" : "123@163.com",
            "name" : "wjc",
            "avator" : "https:/image..."
        }
    }
}

// 注册失败
{
    "code" : 400,
    "message" : "已经注册过了",
}

// 验证码不对
{
    "code" : 450,
    "message" : "验证码错误"
}

// 注册失败
{
    "code" : 401,
    "message" : "输入格式不正确",
}

// 注册失败
{
    "code" : 500,
    "message" : "服务器崩溃",
}
```

---
- 登录的逻辑

```json
// 发送的请求
{
    "username" : "123@163.com",
    "password" : "1231asdz"
}

// 登录成功
{
    "code" : 200,
    "message" : "登录",
    "data":
    {
        "token" : "231dashd01hd1h903gh1",
        "userinfo":{
            "id" : 123,
            "username" : "123@163.com",
            "name" : "wjc",
            "avator" : "https:/image..."
        }
    }
}

// 登录失败
{
    "code" : 500,
    "message" : "服务器错误"
}
{
    "code" : 404,
    "message" : "密码错误 或者 用户不存在",
}

```


---
- 邮件代码

```json
{
    "email" : "123@163.com"
}


// 邮件发送失败
{
    "code" : 200,
    "message" : "邮件发送成功"
}
{
    "code" : 500,
    "message" : "邮件发送失败"
}

```