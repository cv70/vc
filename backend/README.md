# VC Backend in Rust

这是一个风险投资情报系统的后端服务，使用 Rust 编写，主要技术栈包括：

- Web 框架：Axum
- 配置管理：Config
- 日志：Tracing

## 运行方式

```bash
cd backend
cargo run
```

默认会加载 `backend/config.yaml`。

如需指定配置文件路径：

```bash
cd backend
cargo run -- --config /path/to/config.yaml
```

## config.yaml 示例

```yaml
server:
  env: dev
  host: 0.0.0.0
  port: 8888

database:
  host: localhost
  user: root
  pass: pass
  db_name: vc_backend

redis:
  host: localhost
  port: 6379
  pass: null

vector:
  host: localhost
  api_key: ""

scylla:
  host: localhost
  user: scylla
  pass: scylla

llm:
  base_url: http://localhost:11434
  model: qwen2
  timeout: 30
  max_tokens: 2048

text_embedding:
  base_url: http://localhost:11434

browser:
  url: http://localhost:9222
```

## 项目结构

```
backend/
├── Cargo.toml          # 项目配置和依赖
├── src/
│   └── main.rs         # 主入口
├── config/             # 配置文件
├── domain/             # 领域模型
├── datasource/         # 数据访问层
├── infra/             # 基础设施层
├── sdk/               # SDK 层
└── utils/             # 工具函数
