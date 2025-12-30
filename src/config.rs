use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::i18n::UiLanguage;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TranslateProvider {
    Baidu,
    Youdao,
    DeepL,
}

impl Default for TranslateProvider {
    fn default() -> Self {
        TranslateProvider::Baidu
    }
}

impl TranslateProvider {
    pub fn display_name(&self) -> &'static str {
        match self {
            TranslateProvider::Baidu => "百度翻译",
            TranslateProvider::Youdao => "有道翻译",
            TranslateProvider::DeepL => "DeepL翻译",
        }
    }

    pub fn all() -> Vec<TranslateProvider> {
        vec![
            TranslateProvider::Baidu,
            TranslateProvider::Youdao,
            TranslateProvider::DeepL,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TargetLanguage {
    Chinese,
    ChineseTraditional,
    English,
    Japanese,
    Korean,
    French,
    German,
    Spanish,
    Russian,
    Vietnamese,
    Thai,
    Indonesian,
    Malay,
    Portuguese,
    Italian,
    Dutch,
    Polish,
    Arabic,
    Hindi,
}

impl Default for TargetLanguage {
    fn default() -> Self {
        TargetLanguage::English
    }
}

impl TargetLanguage {
    pub fn display_name(&self) -> &'static str {
        match self {
            TargetLanguage::Chinese => "简体中文",
            TargetLanguage::ChineseTraditional => "繁体中文",
            TargetLanguage::English => "英语",
            TargetLanguage::Japanese => "日语",
            TargetLanguage::Korean => "韩语",
            TargetLanguage::French => "法语",
            TargetLanguage::German => "德语",
            TargetLanguage::Spanish => "西班牙语",
            TargetLanguage::Russian => "俄语",
            TargetLanguage::Vietnamese => "越南语",
            TargetLanguage::Thai => "泰语",
            TargetLanguage::Indonesian => "印尼语",
            TargetLanguage::Malay => "马来语",
            TargetLanguage::Portuguese => "葡萄牙语",
            TargetLanguage::Italian => "意大利语",
            TargetLanguage::Dutch => "荷兰语",
            TargetLanguage::Polish => "波兰语",
            TargetLanguage::Arabic => "阿拉伯语",
            TargetLanguage::Hindi => "印地语",
        }
    }

    pub fn all() -> Vec<TargetLanguage> {
        vec![
            TargetLanguage::Chinese,
            TargetLanguage::ChineseTraditional,
            TargetLanguage::English,
            TargetLanguage::Japanese,
            TargetLanguage::Korean,
            TargetLanguage::Vietnamese,
            TargetLanguage::Thai,
            TargetLanguage::Indonesian,
            TargetLanguage::Malay,
            TargetLanguage::French,
            TargetLanguage::German,
            TargetLanguage::Spanish,
            TargetLanguage::Portuguese,
            TargetLanguage::Italian,
            TargetLanguage::Dutch,
            TargetLanguage::Polish,
            TargetLanguage::Russian,
            TargetLanguage::Arabic,
            TargetLanguage::Hindi,
        ]
    }

    // 百度翻译语言代码
    pub fn baidu_code(&self) -> &'static str {
        match self {
            TargetLanguage::Chinese => "zh",
            TargetLanguage::ChineseTraditional => "cht",
            TargetLanguage::English => "en",
            TargetLanguage::Japanese => "jp",
            TargetLanguage::Korean => "kor",
            TargetLanguage::French => "fra",
            TargetLanguage::German => "de",
            TargetLanguage::Spanish => "spa",
            TargetLanguage::Russian => "ru",
            TargetLanguage::Vietnamese => "vie",
            TargetLanguage::Thai => "th",
            TargetLanguage::Indonesian => "id",
            TargetLanguage::Malay => "may",
            TargetLanguage::Portuguese => "pt",
            TargetLanguage::Italian => "it",
            TargetLanguage::Dutch => "nl",
            TargetLanguage::Polish => "pl",
            TargetLanguage::Arabic => "ara",
            TargetLanguage::Hindi => "hi",
        }
    }

    // 有道翻译语言代码
    pub fn youdao_code(&self) -> &'static str {
        match self {
            TargetLanguage::Chinese => "zh-CHS",
            TargetLanguage::ChineseTraditional => "zh-CHT",
            TargetLanguage::English => "en",
            TargetLanguage::Japanese => "ja",
            TargetLanguage::Korean => "ko",
            TargetLanguage::French => "fr",
            TargetLanguage::German => "de",
            TargetLanguage::Spanish => "es",
            TargetLanguage::Russian => "ru",
            TargetLanguage::Vietnamese => "vi",
            TargetLanguage::Thai => "th",
            TargetLanguage::Indonesian => "id",
            TargetLanguage::Malay => "ms",
            TargetLanguage::Portuguese => "pt",
            TargetLanguage::Italian => "it",
            TargetLanguage::Dutch => "nl",
            TargetLanguage::Polish => "pl",
            TargetLanguage::Arabic => "ar",
            TargetLanguage::Hindi => "hi",
        }
    }

    // DeepL翻译语言代码
    pub fn deepl_code(&self) -> &'static str {
        match self {
            TargetLanguage::Chinese => "ZH",
            TargetLanguage::ChineseTraditional => "ZH",
            TargetLanguage::English => "EN",
            TargetLanguage::Japanese => "JA",
            TargetLanguage::Korean => "KO",
            TargetLanguage::French => "FR",
            TargetLanguage::German => "DE",
            TargetLanguage::Spanish => "ES",
            TargetLanguage::Russian => "RU",
            TargetLanguage::Vietnamese => "VI",
            TargetLanguage::Thai => "TH",
            TargetLanguage::Indonesian => "ID",
            TargetLanguage::Malay => "MS",
            TargetLanguage::Portuguese => "PT",
            TargetLanguage::Italian => "IT",
            TargetLanguage::Dutch => "NL",
            TargetLanguage::Polish => "PL",
            TargetLanguage::Arabic => "AR",
            TargetLanguage::Hindi => "HI",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: String,
    #[serde(default)]
    pub double_tap: bool,  // 双击触发
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        HotkeyConfig {
            ctrl: true,
            alt: true,
            shift: false,
            key: "T".to_string(),
            double_tap: false,
        }
    }
}

impl HotkeyConfig {
    pub fn display(&self) -> String {
        self.display_with_text("双击")
    }
    
    pub fn display_with_text(&self, double_tap_text: &str) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(&self.key);
        let base = parts.join(" + ");
        if self.double_tap && !self.ctrl && !self.alt && !self.shift {
            format!("{} ({})", base, double_tap_text)
        } else {
            base
        }
    }
    
    pub fn has_modifier(&self) -> bool {
        self.ctrl || self.alt || self.shift
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    // 百度翻译配置
    pub baidu_app_id: String,
    pub baidu_secret_key: String,
    
    // 有道翻译配置
    pub youdao_app_key: String,
    pub youdao_app_secret: String,
    
    // DeepL配置
    pub deepl_api_key: String,
    pub deepl_use_free: bool, // 是否使用免费API
}

impl Default for ApiConfig {
    fn default() -> Self {
        ApiConfig {
            baidu_app_id: String::new(),
            baidu_secret_key: String::new(),
            youdao_app_key: String::new(),
            youdao_app_secret: String::new(),
            deepl_api_key: String::new(),
            deepl_use_free: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub provider: TranslateProvider,
    pub target_language: TargetLanguage,
    pub hotkey: HotkeyConfig,
    pub api: ApiConfig,
    pub always_on_top: bool,
    #[serde(default)]
    pub ui_language: Option<UiLanguage>,  // None表示自动检测
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            provider: TranslateProvider::default(),
            target_language: TargetLanguage::default(),
            hotkey: HotkeyConfig::default(),
            api: ApiConfig::default(),
            always_on_top: false,
            ui_language: None,  // 默认自动检测
        }
    }
}

impl AppConfig {
    fn config_path() -> PathBuf {
        let config_dir = directories::ProjectDirs::from("com", "translatetype", "TranslateType")
            .map(|dirs| dirs.config_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        
        config_dir.join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            match fs::read_to_string(&path) {
                Ok(content) => {
                    serde_json::from_str(&content).unwrap_or_default()
                }
                Err(_) => Self::default(),
            }
        } else {
            Self::default()
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        
        // 确保目录存在
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("创建配置目录失败: {}", e))?;
        }
        
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| format!("序列化配置失败: {}", e))?;
        
        fs::write(&path, content)
            .map_err(|e| format!("写入配置文件失败: {}", e))?;
        
        Ok(())
    }
}
