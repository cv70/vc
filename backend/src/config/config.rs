// Application configuration
use serde::{Deserialize, Serialize};
use anyhow::Result;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub vector: VectorConfig,
    pub scylla: ScyllaConfig,
    pub llm: LLMConfig,
    pub text_embedding: EmbeddingConfig,
    pub browser: BrowserConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ServerConfig {
    pub env: String,
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub host: String,
    pub user: String,
    pub pass: String,
    pub db_name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RedisConfig {
    pub host: String,
    pub port: u16,
    pub pass: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VectorConfig {
    pub host: String,
    pub api_key: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScyllaConfig {
    pub host: String,
    pub user: String,
    pub pass: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LLMConfig {
    pub base_url: String,
    pub model: String,
    pub timeout: u64,
    pub max_tokens: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EmbeddingConfig {
    pub base_url: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BrowserConfig {
    pub url: String,
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        Ok(AppConfig {
            server: ServerConfig {
                env: "dev".to_string(),
                host: "0.0.0.0".to_string(),
                port: 8888,
            },
            database: DatabaseConfig {
                host: "localhost".to_string(),
                user: "root".to_string(),
                pass: "pass".to_string(),
                db_name: "vc_backend".to_string(),
            },
            redis: RedisConfig {
                host: "localhost".to_string(),
                port: 6379,
                pass: None,
            },
            vector: VectorConfig {
                host: "localhost".to_string(),
                api_key: "".to_string(),
            },
            scylla: ScyllaConfig {
                host: "localhost".to_string(),
                user: "scylla".to_string(),
                pass: "scylla".to_string(),
            },
            llm: LLMConfig {
                base_url: "http://localhost:11434".to_string(),
                model: "qwen2".to_string(),
                timeout: 30,
                max_tokens: Some(2048),
            },
            text_embedding: EmbeddingConfig {
                base_url: "http://localhost:11434".to_string(),
            },
            browser: BrowserConfig {
                url: "http://localhost:9222".to_string(),
            },
        })
    }
}
