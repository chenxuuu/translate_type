use crate::config::{ApiConfig, TargetLanguage, TranslateProvider};
use md5;
use sha2::{Sha256, Digest};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct TranslateResult {
    pub success: bool,
    pub translated_text: String,
    pub error_message: Option<String>,
}

pub struct Translator {
    client: reqwest::blocking::Client,
}

impl Translator {
    pub fn new() -> Self {
        Translator {
            client: reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .expect("Failed to create HTTP client"),
        }
    }

    pub fn translate(
        &self,
        text: &str,
        provider: &TranslateProvider,
        target_lang: &TargetLanguage,
        api_config: &ApiConfig,
    ) -> TranslateResult {
        match provider {
            TranslateProvider::Baidu => self.translate_baidu(text, target_lang, api_config),
            TranslateProvider::Youdao => self.translate_youdao(text, target_lang, api_config),
            TranslateProvider::DeepL => self.translate_deepl(text, target_lang, api_config),
        }
    }

    fn translate_baidu(
        &self,
        text: &str,
        target_lang: &TargetLanguage,
        api_config: &ApiConfig,
    ) -> TranslateResult {
        if api_config.baidu_app_id.is_empty() || api_config.baidu_secret_key.is_empty() {
            return TranslateResult {
                success: false,
                translated_text: String::new(),
                error_message: Some("百度翻译API未配置".to_string()),
            };
        }

        let salt: u32 = rand_u32();
        let sign_str = format!(
            "{}{}{}{}",
            api_config.baidu_app_id, text, salt, api_config.baidu_secret_key
        );
        let sign = format!("{:x}", md5::compute(sign_str.as_bytes()));

        let url = "https://fanyi-api.baidu.com/api/trans/vip/translate";
        let params = [
            ("q", text),
            ("from", "auto"),
            ("to", target_lang.baidu_code()),
            ("appid", &api_config.baidu_app_id),
            ("salt", &salt.to_string()),
            ("sign", &sign),
        ];

        match self.client.post(url).form(&params).send() {
            Ok(response) => {
                match response.json::<serde_json::Value>() {
                    Ok(json) => {
                        if let Some(error_code) = json.get("error_code") {
                            let error_msg = json.get("error_msg")
                                .and_then(|v| v.as_str())
                                .unwrap_or("未知错误");
                            return TranslateResult {
                                success: false,
                                translated_text: String::new(),
                                error_message: Some(format!("百度翻译错误 {}: {}", error_code, error_msg)),
                            };
                        }

                        if let Some(results) = json.get("trans_result").and_then(|v| v.as_array()) {
                            let translated: Vec<String> = results
                                .iter()
                                .filter_map(|r| r.get("dst").and_then(|v| v.as_str()))
                                .map(|s| s.to_string())
                                .collect();
                            
                            return TranslateResult {
                                success: true,
                                translated_text: translated.join("\n"),
                                error_message: None,
                            };
                        }

                        TranslateResult {
                            success: false,
                            translated_text: String::new(),
                            error_message: Some("解析翻译结果失败".to_string()),
                        }
                    }
                    Err(e) => TranslateResult {
                        success: false,
                        translated_text: String::new(),
                        error_message: Some(format!("解析响应失败: {}", e)),
                    },
                }
            }
            Err(e) => TranslateResult {
                success: false,
                translated_text: String::new(),
                error_message: Some(format!("请求失败: {}", e)),
            },
        }
    }

    fn translate_youdao(
        &self,
        text: &str,
        target_lang: &TargetLanguage,
        api_config: &ApiConfig,
    ) -> TranslateResult {
        if api_config.youdao_app_key.is_empty() || api_config.youdao_app_secret.is_empty() {
            return TranslateResult {
                success: false,
                translated_text: String::new(),
                error_message: Some("有道翻译API未配置".to_string()),
            };
        }

        let curtime = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .to_string();
        let salt = uuid::Uuid::new_v4().to_string();
        
        // 计算input
        let input = if text.len() > 20 {
            let chars: Vec<char> = text.chars().collect();
            let len = chars.len();
            format!("{}{}{}", 
                chars[..10].iter().collect::<String>(),
                len,
                chars[len-10..].iter().collect::<String>()
            )
        } else {
            text.to_string()
        };

        // 计算签名 SHA256(应用ID+input+salt+curtime+应用密钥)
        let sign_str = format!(
            "{}{}{}{}{}",
            api_config.youdao_app_key, input, salt, curtime, api_config.youdao_app_secret
        );
        let mut hasher = Sha256::new();
        hasher.update(sign_str.as_bytes());
        let sign = hex::encode(hasher.finalize());

        let url = "https://openapi.youdao.com/api";
        let params = [
            ("q", text),
            ("from", "auto"),
            ("to", target_lang.youdao_code()),
            ("appKey", &api_config.youdao_app_key),
            ("salt", &salt),
            ("sign", &sign),
            ("signType", "v3"),
            ("curtime", &curtime),
        ];

        match self.client.post(url).form(&params).send() {
            Ok(response) => {
                match response.json::<serde_json::Value>() {
                    Ok(json) => {
                        let error_code = json.get("errorCode")
                            .and_then(|v| v.as_str())
                            .unwrap_or("0");
                        
                        if error_code != "0" {
                            return TranslateResult {
                                success: false,
                                translated_text: String::new(),
                                error_message: Some(format!("有道翻译错误: {}", error_code)),
                            };
                        }

                        if let Some(results) = json.get("translation").and_then(|v| v.as_array()) {
                            let translated: Vec<String> = results
                                .iter()
                                .filter_map(|r| r.as_str())
                                .map(|s| s.to_string())
                                .collect();
                            
                            return TranslateResult {
                                success: true,
                                translated_text: translated.join("\n"),
                                error_message: None,
                            };
                        }

                        TranslateResult {
                            success: false,
                            translated_text: String::new(),
                            error_message: Some("解析翻译结果失败".to_string()),
                        }
                    }
                    Err(e) => TranslateResult {
                        success: false,
                        translated_text: String::new(),
                        error_message: Some(format!("解析响应失败: {}", e)),
                    },
                }
            }
            Err(e) => TranslateResult {
                success: false,
                translated_text: String::new(),
                error_message: Some(format!("请求失败: {}", e)),
            },
        }
    }

    fn translate_deepl(
        &self,
        text: &str,
        target_lang: &TargetLanguage,
        api_config: &ApiConfig,
    ) -> TranslateResult {
        if api_config.deepl_api_key.is_empty() {
            return TranslateResult {
                success: false,
                translated_text: String::new(),
                error_message: Some("DeepL API未配置".to_string()),
            };
        }

        let url = if api_config.deepl_use_free {
            "https://api-free.deepl.com/v2/translate"
        } else {
            "https://api.deepl.com/v2/translate"
        };

        let params = [
            ("text", text),
            ("target_lang", target_lang.deepl_code()),
        ];

        match self
            .client
            .post(url)
            .header("Authorization", format!("DeepL-Auth-Key {}", api_config.deepl_api_key))
            .form(&params)
            .send()
        {
            Ok(response) => {
                if !response.status().is_success() {
                    return TranslateResult {
                        success: false,
                        translated_text: String::new(),
                        error_message: Some(format!("DeepL请求失败: {}", response.status())),
                    };
                }

                match response.json::<serde_json::Value>() {
                    Ok(json) => {
                        if let Some(translations) = json.get("translations").and_then(|v| v.as_array()) {
                            let translated: Vec<String> = translations
                                .iter()
                                .filter_map(|r| r.get("text").and_then(|v| v.as_str()))
                                .map(|s| s.to_string())
                                .collect();
                            
                            return TranslateResult {
                                success: true,
                                translated_text: translated.join("\n"),
                                error_message: None,
                            };
                        }

                        TranslateResult {
                            success: false,
                            translated_text: String::new(),
                            error_message: Some("解析翻译结果失败".to_string()),
                        }
                    }
                    Err(e) => TranslateResult {
                        success: false,
                        translated_text: String::new(),
                        error_message: Some(format!("解析响应失败: {}", e)),
                    },
                }
            }
            Err(e) => TranslateResult {
                success: false,
                translated_text: String::new(),
                error_message: Some(format!("请求失败: {}", e)),
            },
        }
    }
}

fn rand_u32() -> u32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u32
}
