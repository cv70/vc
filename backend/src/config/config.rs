// Application configuration
use std::fs;

use anyhow::Result;
use serde::{Deserialize, Serialize};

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
    pub fn load_from_path(path: &str) -> Result<Self> {
        let raw = fs::read_to_string(path)?;
        let config: AppConfig = serde_yaml::from_str(&raw)?;
        Ok(config)
    }

    pub fn load() -> Result<Self> {
        Self::load_from_path("config.yaml")
    }
}

pub fn parse_config_path_from_args<I>(args: I) -> Option<String>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        if arg == "--config" {
            return iter.next();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{AppConfig, parse_config_path_from_args};

    fn unique_temp_path() -> String {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();
        format!("/tmp/vc-config-test-{ts}.yaml")
    }

    #[test]
    fn load_from_yaml_file_reads_values() {
        let path = unique_temp_path();
        let body = r#"
server:
  env: test
  host: 127.0.0.1
  port: 9999
database:
  host: db
  user: u
  pass: p
  db_name: d
redis:
  host: redis
  port: 6379
  pass: null
vector:
  host: vector
  api_key: key
scylla:
  host: scylla
  user: su
  pass: sp
llm:
  base_url: http://llm
  model: qwen
  timeout: 42
  max_tokens: 1024
text_embedding:
  base_url: http://embed
browser:
  url: http://browser
"#;
        fs::write(&path, body).expect("should write temp yaml");

        let config = AppConfig::load_from_path(&path).expect("should parse yaml");
        fs::remove_file(&path).expect("should clean temp yaml");

        assert_eq!(config.server.env, "test");
        assert_eq!(config.server.port, 9999);
        assert_eq!(config.database.db_name, "d");
        assert_eq!(config.llm.timeout, 42);
    }

    #[test]
    fn parse_config_path_from_args_supports_long_flag() {
        let args = vec![
            "vc-backend".to_string(),
            "--config".to_string(),
            "/tmp/a.yaml".to_string(),
        ];
        let path = parse_config_path_from_args(args);
        assert_eq!(path.as_deref(), Some("/tmp/a.yaml"));
    }

    #[test]
    fn parse_config_path_from_args_defaults_when_flag_absent() {
        let args = vec!["vc-backend".to_string()];
        let path = parse_config_path_from_args(args);
        assert_eq!(path, None);
    }
}
