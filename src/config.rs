use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

//设置配置文件名
const CONFIG_FILENAME: &str = "oj-auto.toml";

///获取默认oj系统基础url.
fn default_oj_base_url() -> String {
    "http://49.122.2.99".to_string()
}

/// OJ登录账号配置.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AccountConfig {
    pub username: String,
    pub password: String,
    #[serde(default = "default_oj_base_url")]
    pub base_url: String,
}

impl Default for AccountConfig {
    fn default() -> Self {
        Self {
            username: String::new(),
            password: String::new(),
            base_url: default_oj_base_url(),
        }
    }
}

/// 当前工作目录下的配置文件路径.
pub fn config_path() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(CONFIG_FILENAME)
}

/// 单条 OpenAI 兼容模型配置.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AiModelProfile {
    /// 唯一标识，用于 `active` 与菜单选择
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    /// 供应商 API 中的模型名，如 `deepseek-chat`、`gpt-4o-mini`
    pub model: String,
    #[serde(default = "default_temperature")]
    pub temperature: f64,
}

///默认模型temperature
fn default_temperature() -> f64 {
    0.3
}

/// 旧版单段 `[ai]`，用于迁移。
#[derive(Debug, Clone, Deserialize, Serialize)]
struct AiLegacy {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    #[serde(default = "default_temperature")]
    pub temperature: f64,
}

#[derive(Debug, Deserialize)]
struct RawToml {
    #[serde(default)]
    account: Option<AccountConfig>,
    active: Option<String>,
    #[serde(default)]
    models: Vec<AiModelProfile>,
    ai: Option<AiLegacy>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub account: AccountConfig,
    pub active: String,
    pub models: Vec<AiModelProfile>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            account: AccountConfig::default(),
            active: "default".to_string(),
            models: vec![AiModelProfile {
                name: "default".to_string(),
                base_url: "https://api.deepseek.com/v1".to_string(),
                api_key: String::new(),
                model: "deepseek-chat".to_string(),
                temperature: default_temperature(),
            }],
        }
    }
}

impl AppConfig {
    /// 当前选中的模型配置；无模型或名称无效时返回错误（加载后应已 `normalize`）。
    pub fn active_model(&self) -> Result<&AiModelProfile, String> {
        if self.models.is_empty() {
            return Err("未配置任何模型：请在 oj-auto.toml 中添加。".into());
        }
        let key = self.active.trim();
        self.models
            .iter()
            .find(|m| m.name == key)
            .or_else(|| self.models.first())
            .ok_or_else(|| "模型列表异常".to_string())
    }

    /// 若 `active` 不存在于列表中，则改为第一个模型的 `name`。
    pub fn normalize(&mut self) {
        if self.models.is_empty() {
            return;
        }
        let active_ok = self.models.iter().any(|m| m.name == self.active.trim());
        if !active_ok {
            self.active = self.models[0].name.clone();
        }
    }
}

pub fn load_config(path: &Path) -> Result<AppConfig, Box<dyn std::error::Error>> {
    let raw = fs::read_to_string(path)?;
    let parsed: RawToml = toml::from_str(&raw)?;

    let account = parsed.account.unwrap_or_default();

    let mut cfg = if !parsed.models.is_empty() {
        AppConfig {
            account,
            active: parsed
                .active
                .unwrap_or_else(|| parsed.models[0].name.clone()),
            models: parsed.models,
        }
    } else if let Some(legacy) = parsed.ai {
        AppConfig {
            account,
            active: parsed.active.unwrap_or_else(|| "default".to_string()),
            models: vec![AiModelProfile {
                name: "default".to_string(),
                base_url: legacy.base_url,
                api_key: legacy.api_key,
                model: legacy.model,
                temperature: legacy.temperature,
            }],
        }
    } else {
        let mut d = AppConfig::default();
        d.account = account;
        d
    };

    cfg.normalize();
    Ok(cfg)
}

pub fn save_config(path: &Path, cfg: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    let s = toml::to_string_pretty(cfg)?;
    fs::write(path, s)?;
    Ok(())
}

pub fn load_or_create_config(path: &Path) -> Result<AppConfig, Box<dyn std::error::Error>> {
    if !path.exists() {
        let cfg = AppConfig::default();
        save_config(path, &cfg)?;
        println!("已创建默认配置文件：{}", path.display());
        println!(
            "请编辑 [account] 中的 username、password，以及 [[models]] 中的 api_key，或通过菜单管理。"
        );
        return Ok(cfg);
    }
    load_config(path)
}

pub fn mask_api_key(key: &str) -> String {
    let t = key.trim();
    if t.len() <= 8 {
        return if t.is_empty() {
            "（未设置）".to_string()
        } else {
            "***".to_string()
        };
    }
    format!("{}...{}", &t[..4], &t[t.len() - 4..])
}
