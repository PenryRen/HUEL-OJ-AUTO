# 一.项目介绍
HUEL的OJ系统自动刷题工具,支持所有兼容openai api的模型.

# 二.快速开始

## 0.准备编译环境
- **Rust 工具链版本**：1.95.0 或更高
  - 推荐使用 `rustup` 安装和管理工具链：https://rustup.rs/
- **Rust Edition**：2024
- **Cargo 版本**：随 Rust 工具链 1.95.0 自带
- **必需组件**：
  - rustfmt
  - clippy
  - cargo-watch（可选，用于开发自动构建）

## 1.准备项目代码
使用git拉取项目仓库代码
```bash
git clone https://github.com/PenryRen/HUEL-OJ-AUTO.git master
```

在项目目录`./HUEL-OJ-AUTO`下创建名为`oj-auto.toml`的配置文件

在配置文件中配置用户信息和
```toml
#oj-auto.toml配置文件
active = "xxx"                                 #当前激活模型

[account]                                       #OJ系统配置
username = ""                                   #oj系统账号名
password = ""                                   #oj系统密码
base_url = "http://49.122.2.99"                 #oj系统基础网址

[[models]]                                      #模型配置
name = "deepseek"                               #模型配置名
base_url = "https://api.deepseek.com/v1"        #模型api地址(仅支持openai格式api)
api_key = "*****************************"       #模型api_key
model = "deepseek-chat"                         #使用的模型名
temperature = 0.3                               #模型温度,写代码建议调低以提高答案准确率,部分模型不支持此参数.

[[models]]
#......可配置多个模型
```

## 2.编译运行
在项目根目录下运行
```bash
cargo run
```