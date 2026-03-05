# Backend Config YAML Loading Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Backend loads runtime configuration from `config.yaml` by default and supports a CLI parameter to override the config file path.

**Architecture:** Keep all configuration parsing in `backend/src/config/config.rs` and expose a small argument parser helper for `main.rs`. `main.rs` resolves `--config <path>` and passes it into config loading. Default path remains `backend/config.yaml` when no CLI path is supplied.

**Tech Stack:** Rust, serde, serde_yaml, anyhow, cargo test

---

### Task 1: Add failing tests for config loading behavior

**Files:**
- Modify: `backend/src/config/config.rs`
- Test: `backend/src/config/config.rs` (inline unit tests)

**Step 1: Write the failing test**

```rust
#[test]
fn load_from_yaml_file_reads_values() {
    // create temp yaml and assert parsed values
}

#[test]
fn parse_config_path_from_args_supports_long_flag() {
    // args: ["bin", "--config", "/tmp/a.yaml"]
}

#[test]
fn parse_config_path_from_args_defaults_when_flag_absent() {
    // args: ["bin"]
}
```

**Step 2: Run test to verify it fails**

Run: `cd backend && cargo test config::config::tests:: -- --nocapture`
Expected: FAIL due to missing `load_from_path` / `parse_config_path_from_args`

**Step 3: Commit**

```bash
git add backend/src/config/config.rs
git commit -m "test: add failing tests for yaml config loading"
```

### Task 2: Implement minimal config file loading and arg parsing

**Files:**
- Modify: `backend/src/config/config.rs`
- Modify: `backend/src/main.rs`

**Step 1: Write minimal implementation**

```rust
impl AppConfig {
    pub fn load_from_path(path: &str) -> Result<Self> {
        // read file then serde_yaml::from_str
    }

    pub fn load() -> Result<Self> {
        Self::load_from_path("config.yaml")
    }
}

pub fn parse_config_path_from_args<I>(args: I) -> Option<String>
where
    I: IntoIterator<Item = String>,
{
    // find --config and return following value
}
```

And in `main.rs`:

```rust
let config_path = parse_config_path_from_args(std::env::args())
    .unwrap_or_else(|| "config.yaml".to_string());
let config = AppConfig::load_from_path(&config_path)?;
```

**Step 2: Run targeted tests to verify they pass**

Run: `cd backend && cargo test config::config::tests:: -- --nocapture`
Expected: PASS

**Step 3: Commit**

```bash
git add backend/src/config/config.rs backend/src/main.rs
git commit -m "feat: load app config from yaml with --config override"
```

### Task 3: Add default config file and verify full build/test

**Files:**
- Create: `backend/config.yaml`

**Step 1: Add YAML config with current defaults**

```yaml
server:
  env: dev
  host: 0.0.0.0
  port: 8888
# ...other required sections
```

**Step 2: Run verification commands**

Run: `cd backend && cargo test`
Expected: PASS

Run: `cd backend && cargo check`
Expected: PASS

**Step 3: Commit**

```bash
git add backend/config.yaml
git commit -m "chore: add default backend config.yaml"
```
