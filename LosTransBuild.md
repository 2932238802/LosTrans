
# LosTrans

## 项目简介
- 项目名字
  - LosTrans
- 工作室
  - Losangelous


## 采用技术

- 技术栈
  - sqlite
  - C++
  - Qt
  - rust
  - json

## 项目结构
LosTrans/ 
├── .gitignore            
├── README.md              # 项目说明和接口文档
│
├── backend/               # Rust
│   ├── src/               
│   ├── Cargo.toml        
│   └── ...
│
├── frontend/              # Qt/C++ 前端项目
│   ├── src/               # C++ 源代码
│   ├── ui/                # .ui
│   ├── resources/         # 图标等
│   ├── main.cpp
│   ├── CMakeLists.txt
│   
│
└── docs/                  # 存放 API 接口定义
    └── api_spec.md        # 定义前端如何调用后端

## 业务图
![alt text](./assets/data.png)
