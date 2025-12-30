use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum UiLanguage {
    Chinese,
    English,
    French,
    Portuguese,
    Japanese,
}

impl Default for UiLanguage {
    fn default() -> Self {
        Self::detect_system_language()
    }
}

impl UiLanguage {
    /// 检测系统语言
    pub fn detect_system_language() -> Self {
        #[cfg(windows)]
        {
            use windows::Win32::Globalization::GetUserDefaultUILanguage;
            let lang_id = unsafe { GetUserDefaultUILanguage() };
            // 提取主语言ID (低10位)
            let primary_lang = lang_id & 0x3FF;
            
            match primary_lang {
                0x04 => UiLanguage::Chinese,      // Chinese
                0x09 => UiLanguage::English,      // English
                0x0C => UiLanguage::French,       // French
                0x16 => UiLanguage::Portuguese,   // Portuguese
                0x11 => UiLanguage::Japanese,     // Japanese
                _ => UiLanguage::English,         // 默认英语
            }
        }
        
        #[cfg(not(windows))]
        {
            UiLanguage::English
        }
    }
    
    /// 获取语言显示名称（用本地语言显示）
    pub fn display_name(&self) -> &'static str {
        match self {
            UiLanguage::Chinese => "简体中文",
            UiLanguage::English => "English",
            UiLanguage::French => "Français",
            UiLanguage::Portuguese => "Português",
            UiLanguage::Japanese => "日本語",
        }
    }
    
    /// 获取所有支持的语言
    pub fn all() -> Vec<UiLanguage> {
        vec![
            UiLanguage::Chinese,
            UiLanguage::English,
            UiLanguage::French,
            UiLanguage::Portuguese,
            UiLanguage::Japanese,
        ]
    }
}

/// 国际化文本管理器
pub struct I18n {
    lang: UiLanguage,
}

impl I18n {
    pub fn new(lang: UiLanguage) -> Self {
        I18n { lang }
    }
    
    pub fn set_language(&mut self, lang: UiLanguage) {
        self.lang = lang;
    }
    
    pub fn language(&self) -> UiLanguage {
        self.lang
    }
    
    // ========== 应用标题 ==========
    pub fn app_title(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "翻译输入助手",
            UiLanguage::English => "Translate Type",
            UiLanguage::French => "Assistant de Traduction",
            UiLanguage::Portuguese => "Assistente de Tradução",
            UiLanguage::Japanese => "翻訳入力アシスタント",
        }
    }
    
    // ========== 选项卡 ==========
    pub fn tab_main(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "主页",
            UiLanguage::English => "Home",
            UiLanguage::French => "Accueil",
            UiLanguage::Portuguese => "Início",
            UiLanguage::Japanese => "ホーム",
        }
    }
    
    pub fn tab_settings(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "设置",
            UiLanguage::English => "Settings",
            UiLanguage::French => "Paramètres",
            UiLanguage::Portuguese => "Configurações",
            UiLanguage::Japanese => "設定",
        }
    }
    
    pub fn tab_api_config(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "API配置",
            UiLanguage::English => "API Config",
            UiLanguage::French => "Config API",
            UiLanguage::Portuguese => "Config API",
            UiLanguage::Japanese => "API設定",
        }
    }
    
    pub fn tab_about(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "关于",
            UiLanguage::English => "About",
            UiLanguage::French => "À propos",
            UiLanguage::Portuguese => "Sobre",
            UiLanguage::Japanese => "について",
        }
    }
    
    // ========== 主页 ==========
    pub fn main_title(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "翻译输入助手",
            UiLanguage::English => "Translation Input Assistant",
            UiLanguage::French => "Assistant de Saisie Traduction",
            UiLanguage::Portuguese => "Assistente de Entrada de Tradução",
            UiLanguage::Japanese => "翻訳入力アシスタント",
        }
    }
    
    pub fn current_hotkey(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "当前热键:",
            UiLanguage::English => "Current Hotkey:",
            UiLanguage::French => "Raccourci actuel:",
            UiLanguage::Portuguese => "Atalho atual:",
            UiLanguage::Japanese => "現在のホットキー:",
        }
    }
    
    pub fn translate_engine(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "翻译引擎:",
            UiLanguage::English => "Translation Engine:",
            UiLanguage::French => "Moteur de traduction:",
            UiLanguage::Portuguese => "Motor de tradução:",
            UiLanguage::Japanese => "翻訳エンジン:",
        }
    }
    
    pub fn target_language(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "目标语言:",
            UiLanguage::English => "Target Language:",
            UiLanguage::French => "Langue cible:",
            UiLanguage::Portuguese => "Idioma destino:",
            UiLanguage::Japanese => "翻訳先言語:",
        }
    }
    
    pub fn usage_instructions(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "使用说明:",
            UiLanguage::English => "Instructions:",
            UiLanguage::French => "Instructions:",
            UiLanguage::Portuguese => "Instruções:",
            UiLanguage::Japanese => "使用方法:",
        }
    }
    
    pub fn instruction_1(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "1. 在任意文本框中输入文字",
            UiLanguage::English => "1. Type text in any text box",
            UiLanguage::French => "1. Tapez du texte dans n'importe quelle zone",
            UiLanguage::Portuguese => "1. Digite texto em qualquer caixa de texto",
            UiLanguage::Japanese => "1. 任意のテキストボックスにテキストを入力",
        }
    }
    
    pub fn instruction_2(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "2. 按下设置的快捷键触发翻译",
            UiLanguage::English => "2. Press the hotkey to trigger translation",
            UiLanguage::French => "2. Appuyez sur le raccourci pour traduire",
            UiLanguage::Portuguese => "2. Pressione o atalho para traduzir",
            UiLanguage::Japanese => "2. ホットキーを押して翻訳を開始",
        }
    }
    
    pub fn instruction_3(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "3. 文本将自动被翻译并替换",
            UiLanguage::English => "3. Text will be translated and replaced",
            UiLanguage::French => "3. Le texte sera traduit et remplacé",
            UiLanguage::Portuguese => "3. O texto será traduzido e substituído",
            UiLanguage::Japanese => "3. テキストが翻訳されて置き換えられます",
        }
    }
    
    pub fn test_translation(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "手动测试翻译",
            UiLanguage::English => "Test Translation",
            UiLanguage::French => "Tester la traduction",
            UiLanguage::Portuguese => "Testar tradução",
            UiLanguage::Japanese => "翻訳テスト",
        }
    }
    
    // ========== 设置页 ==========
    pub fn basic_settings(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "基本设置",
            UiLanguage::English => "Basic Settings",
            UiLanguage::French => "Paramètres de base",
            UiLanguage::Portuguese => "Configurações básicas",
            UiLanguage::Japanese => "基本設定",
        }
    }
    
    pub fn hotkey_settings(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "快捷键设置",
            UiLanguage::English => "Hotkey Settings",
            UiLanguage::French => "Paramètres raccourci",
            UiLanguage::Portuguese => "Configurações de atalho",
            UiLanguage::Japanese => "ホットキー設定",
        }
    }
    
    pub fn window_settings(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "窗口设置",
            UiLanguage::English => "Window Settings",
            UiLanguage::French => "Paramètres fenêtre",
            UiLanguage::Portuguese => "Configurações de janela",
            UiLanguage::Japanese => "ウィンドウ設定",
        }
    }
    
    pub fn language_settings(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "语言设置",
            UiLanguage::English => "Language Settings",
            UiLanguage::French => "Paramètres de langue",
            UiLanguage::Portuguese => "Configurações de idioma",
            UiLanguage::Japanese => "言語設定",
        }
    }
    
    pub fn ui_language(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "界面语言:",
            UiLanguage::English => "UI Language:",
            UiLanguage::French => "Langue interface:",
            UiLanguage::Portuguese => "Idioma da interface:",
            UiLanguage::Japanese => "表示言語:",
        }
    }
    
    pub fn always_on_top(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "窗口置顶显示",
            UiLanguage::English => "Always on Top",
            UiLanguage::French => "Toujours au premier plan",
            UiLanguage::Portuguese => "Sempre no topo",
            UiLanguage::Japanese => "常に最前面に表示",
        }
    }
    
    pub fn apply_hotkey(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "应用快捷键",
            UiLanguage::English => "Apply Hotkey",
            UiLanguage::French => "Appliquer raccourci",
            UiLanguage::Portuguese => "Aplicar atalho",
            UiLanguage::Japanese => "ホットキーを適用",
        }
    }
    
    pub fn save_settings(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "保存设置",
            UiLanguage::English => "Save Settings",
            UiLanguage::French => "Enregistrer",
            UiLanguage::Portuguese => "Salvar",
            UiLanguage::Japanese => "設定を保存",
        }
    }
    
    pub fn double_tap(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "双击触发",
            UiLanguage::English => "Double-tap",
            UiLanguage::French => "Double-clic",
            UiLanguage::Portuguese => "Duplo clique",
            UiLanguage::Japanese => "ダブルタップ",
        }
    }
    
    pub fn double_tap_hint(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "(没有修饰键时建议启用，避免误触发)",
            UiLanguage::English => "(Recommended when no modifier key is set)",
            UiLanguage::French => "(Recommandé sans touche de modification)",
            UiLanguage::Portuguese => "(Recomendado sem tecla modificadora)",
            UiLanguage::Japanese => "(修飾キーなしの場合は有効にすることをお勧めします)",
        }
    }
    
    pub fn space_key(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "空格",
            UiLanguage::English => "Space",
            UiLanguage::French => "Espace",
            UiLanguage::Portuguese => "Espaço",
            UiLanguage::Japanese => "スペース",
        }
    }
    
    // ========== API配置页 ==========
    pub fn api_config_title(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "API配置",
            UiLanguage::English => "API Configuration",
            UiLanguage::French => "Configuration API",
            UiLanguage::Portuguese => "Configuração API",
            UiLanguage::Japanese => "API設定",
        }
    }
    
    pub fn baidu_translate(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "百度翻译",
            UiLanguage::English => "Baidu Translate",
            UiLanguage::French => "Baidu Traduction",
            UiLanguage::Portuguese => "Baidu Tradução",
            UiLanguage::Japanese => "Baidu翻訳",
        }
    }
    
    pub fn youdao_translate(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "有道翻译",
            UiLanguage::English => "Youdao Translate",
            UiLanguage::French => "Youdao Traduction",
            UiLanguage::Portuguese => "Youdao Tradução",
            UiLanguage::Japanese => "有道翻訳",
        }
    }
    
    pub fn deepl_translate(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "DeepL翻译",
            UiLanguage::English => "DeepL Translate",
            UiLanguage::French => "DeepL Traduction",
            UiLanguage::Portuguese => "DeepL Tradução",
            UiLanguage::Japanese => "DeepL翻訳",
        }
    }
    
    pub fn app_id(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "APP ID:",
            UiLanguage::English => "APP ID:",
            UiLanguage::French => "APP ID:",
            UiLanguage::Portuguese => "APP ID:",
            UiLanguage::Japanese => "APP ID:",
        }
    }
    
    pub fn secret_key(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "密钥:",
            UiLanguage::English => "Secret Key:",
            UiLanguage::French => "Clé secrète:",
            UiLanguage::Portuguese => "Chave secreta:",
            UiLanguage::Japanese => "シークレットキー:",
        }
    }
    
    pub fn app_key(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "应用ID:",
            UiLanguage::English => "App Key:",
            UiLanguage::French => "Clé d'app:",
            UiLanguage::Portuguese => "Chave do app:",
            UiLanguage::Japanese => "アプリキー:",
        }
    }
    
    pub fn app_secret(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "应用密钥:",
            UiLanguage::English => "App Secret:",
            UiLanguage::French => "Secret d'app:",
            UiLanguage::Portuguese => "Segredo do app:",
            UiLanguage::Japanese => "アプリシークレット:",
        }
    }
    
    pub fn api_key(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "API密钥:",
            UiLanguage::English => "API Key:",
            UiLanguage::French => "Clé API:",
            UiLanguage::Portuguese => "Chave API:",
            UiLanguage::Japanese => "APIキー:",
        }
    }
    
    pub fn use_free_api(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "使用免费API (api-free.deepl.com)",
            UiLanguage::English => "Use Free API (api-free.deepl.com)",
            UiLanguage::French => "Utiliser l'API gratuite (api-free.deepl.com)",
            UiLanguage::Portuguese => "Usar API gratuita (api-free.deepl.com)",
            UiLanguage::Japanese => "無料APIを使用 (api-free.deepl.com)",
        }
    }
    
    pub fn apply_url(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "申请地址:",
            UiLanguage::English => "Apply URL:",
            UiLanguage::French => "URL d'inscription:",
            UiLanguage::Portuguese => "URL de inscrição:",
            UiLanguage::Japanese => "申請URL:",
        }
    }
    
    pub fn save_api_config(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "保存API配置",
            UiLanguage::English => "Save API Config",
            UiLanguage::French => "Enregistrer config API",
            UiLanguage::Portuguese => "Salvar config API",
            UiLanguage::Japanese => "API設定を保存",
        }
    }
    
    // ========== 关于页 ==========
    pub fn about_title(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "关于",
            UiLanguage::English => "About",
            UiLanguage::French => "À propos",
            UiLanguage::Portuguese => "Sobre",
            UiLanguage::Japanese => "このアプリについて",
        }
    }
    
    pub fn version_info(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "翻译输入助手 v0.1.0",
            UiLanguage::English => "Translate Type v0.1.0",
            UiLanguage::French => "Assistant de Traduction v0.1.0",
            UiLanguage::Portuguese => "Assistente de Tradução v0.1.0",
            UiLanguage::Japanese => "翻訳入力アシスタント v0.1.0",
        }
    }
    
    pub fn description(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "一款便捷的实时翻译工具",
            UiLanguage::English => "A convenient real-time translation tool",
            UiLanguage::French => "Un outil de traduction en temps réel pratique",
            UiLanguage::Portuguese => "Uma ferramenta conveniente de tradução em tempo real",
            UiLanguage::Japanese => "便利なリアルタイム翻訳ツール",
        }
    }
    
    pub fn features(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "功能特点:",
            UiLanguage::English => "Features:",
            UiLanguage::French => "Fonctionnalités:",
            UiLanguage::Portuguese => "Recursos:",
            UiLanguage::Japanese => "機能:",
        }
    }
    
    pub fn feature_1(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "• 支持全局快捷键触发翻译",
            UiLanguage::English => "• Global hotkey translation trigger",
            UiLanguage::French => "• Traduction par raccourci global",
            UiLanguage::Portuguese => "• Tradução por atalho global",
            UiLanguage::Japanese => "• グローバルホットキーで翻訳を開始",
        }
    }
    
    pub fn feature_2(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "• 支持百度翻译、有道翻译、DeepL",
            UiLanguage::English => "• Supports Baidu, Youdao, DeepL",
            UiLanguage::French => "• Prend en charge Baidu, Youdao, DeepL",
            UiLanguage::Portuguese => "• Suporta Baidu, Youdao, DeepL",
            UiLanguage::Japanese => "• Baidu、有道、DeepLに対応",
        }
    }
    
    pub fn feature_3(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "• 支持多种目标语言",
            UiLanguage::English => "• Multiple target languages",
            UiLanguage::French => "• Plusieurs langues cibles",
            UiLanguage::Portuguese => "• Vários idiomas de destino",
            UiLanguage::Japanese => "• 複数の翻訳先言語に対応",
        }
    }
    
    pub fn how_to_use(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "使用方法:",
            UiLanguage::English => "How to Use:",
            UiLanguage::French => "Comment utiliser:",
            UiLanguage::Portuguese => "Como usar:",
            UiLanguage::Japanese => "使い方:",
        }
    }
    
    pub fn step_1(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "1. 配置翻译API密钥",
            UiLanguage::English => "1. Configure translation API keys",
            UiLanguage::French => "1. Configurez les clés API de traduction",
            UiLanguage::Portuguese => "1. Configure as chaves API de tradução",
            UiLanguage::Japanese => "1. 翻訳APIキーを設定",
        }
    }
    
    pub fn step_2(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "2. 设置快捷键",
            UiLanguage::English => "2. Set up the hotkey",
            UiLanguage::French => "2. Configurez le raccourci",
            UiLanguage::Portuguese => "2. Configure o atalho",
            UiLanguage::Japanese => "2. ホットキーを設定",
        }
    }
    
    pub fn step_3(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "3. 在任意文本框中按快捷键翻译",
            UiLanguage::English => "3. Press hotkey in any text box to translate",
            UiLanguage::French => "3. Appuyez sur le raccourci dans n'importe quelle zone",
            UiLanguage::Portuguese => "3. Pressione o atalho em qualquer caixa de texto",
            UiLanguage::Japanese => "3. 任意のテキストボックスでホットキーを押して翻訳",
        }
    }
    
    // ========== 状态窗口 ==========
    pub fn status_title(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "翻译状态",
            UiLanguage::English => "Translation Status",
            UiLanguage::French => "État de traduction",
            UiLanguage::Portuguese => "Status da tradução",
            UiLanguage::Japanese => "翻訳状態",
        }
    }
    
    pub fn status_ready(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "就绪",
            UiLanguage::English => "Ready",
            UiLanguage::French => "Prêt",
            UiLanguage::Portuguese => "Pronto",
            UiLanguage::Japanese => "準備完了",
        }
    }
    
    pub fn status_getting_text(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "正在获取文本...",
            UiLanguage::English => "Getting text...",
            UiLanguage::French => "Récupération du texte...",
            UiLanguage::Portuguese => "Obtendo texto...",
            UiLanguage::Japanese => "テキストを取得中...",
        }
    }
    
    pub fn status_translating(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "正在翻译...",
            UiLanguage::English => "Translating...",
            UiLanguage::French => "Traduction en cours...",
            UiLanguage::Portuguese => "Traduzindo...",
            UiLanguage::Japanese => "翻訳中...",
        }
    }
    
    pub fn status_success(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "✓ 翻译成功",
            UiLanguage::English => "✓ Translation Successful",
            UiLanguage::French => "✓ Traduction réussie",
            UiLanguage::Portuguese => "✓ Tradução bem-sucedida",
            UiLanguage::Japanese => "✓ 翻訳成功",
        }
    }
    
    pub fn status_failed(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "✗ 翻译失败",
            UiLanguage::English => "✗ Translation Failed",
            UiLanguage::French => "✗ Échec de la traduction",
            UiLanguage::Portuguese => "✗ Falha na tradução",
            UiLanguage::Japanese => "✗ 翻訳失敗",
        }
    }
    
    pub fn status_cancelled(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "已取消",
            UiLanguage::English => "Cancelled",
            UiLanguage::French => "Annulé",
            UiLanguage::Portuguese => "Cancelado",
            UiLanguage::Japanese => "キャンセル済み",
        }
    }
    
    pub fn translated_chars(&self, count: usize) -> String {
        match self.lang {
            UiLanguage::Chinese => format!("已翻译 {} 个字符", count),
            UiLanguage::English => format!("Translated {} characters", count),
            UiLanguage::French => format!("{} caractères traduits", count),
            UiLanguage::Portuguese => format!("{} caracteres traduzidos", count),
            UiLanguage::Japanese => format!("{}文字を翻訳しました", count),
        }
    }
    
    pub fn btn_cancel(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "取消",
            UiLanguage::English => "Cancel",
            UiLanguage::French => "Annuler",
            UiLanguage::Portuguese => "Cancelar",
            UiLanguage::Japanese => "キャンセル",
        }
    }
    
    pub fn btn_close(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "关闭",
            UiLanguage::English => "Close",
            UiLanguage::French => "Fermer",
            UiLanguage::Portuguese => "Fechar",
            UiLanguage::Japanese => "閉じる",
        }
    }
    
    // ========== Toast消息 ==========
    pub fn toast_title(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "提示",
            UiLanguage::English => "Notice",
            UiLanguage::French => "Avis",
            UiLanguage::Portuguese => "Aviso",
            UiLanguage::Japanese => "通知",
        }
    }
    
    pub fn hotkey_register_failed(&self, error: &str) -> String {
        match self.lang {
            UiLanguage::Chinese => format!("注册热键失败: {}", error),
            UiLanguage::English => format!("Failed to register hotkey: {}", error),
            UiLanguage::French => format!("Échec de l'enregistrement du raccourci: {}", error),
            UiLanguage::Portuguese => format!("Falha ao registrar atalho: {}", error),
            UiLanguage::Japanese => format!("ホットキー登録失敗: {}", error),
        }
    }
    
    pub fn hotkey_manager_failed(&self, error: &str) -> String {
        match self.lang {
            UiLanguage::Chinese => format!("初始化热键管理器失败: {}", error),
            UiLanguage::English => format!("Failed to initialize hotkey manager: {}", error),
            UiLanguage::French => format!("Échec d'initialisation du gestionnaire de raccourcis: {}", error),
            UiLanguage::Portuguese => format!("Falha ao inicializar gerenciador de atalhos: {}", error),
            UiLanguage::Japanese => format!("ホットキーマネージャー初期化失敗: {}", error),
        }
    }
    
    pub fn hotkey_updated(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "热键更新成功",
            UiLanguage::English => "Hotkey updated successfully",
            UiLanguage::French => "Raccourci mis à jour avec succès",
            UiLanguage::Portuguese => "Atalho atualizado com sucesso",
            UiLanguage::Japanese => "ホットキーが更新されました",
        }
    }
    
    pub fn hotkey_update_failed(&self, error: &str) -> String {
        match self.lang {
            UiLanguage::Chinese => format!("更新热键失败: {}", error),
            UiLanguage::English => format!("Failed to update hotkey: {}", error),
            UiLanguage::French => format!("Échec de la mise à jour du raccourci: {}", error),
            UiLanguage::Portuguese => format!("Falha ao atualizar atalho: {}", error),
            UiLanguage::Japanese => format!("ホットキー更新失敗: {}", error),
        }
    }
    
    pub fn settings_saved(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "设置已保存",
            UiLanguage::English => "Settings saved",
            UiLanguage::French => "Paramètres enregistrés",
            UiLanguage::Portuguese => "Configurações salvas",
            UiLanguage::Japanese => "設定が保存されました",
        }
    }
    
    pub fn api_config_saved(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "API配置已保存",
            UiLanguage::English => "API configuration saved",
            UiLanguage::French => "Configuration API enregistrée",
            UiLanguage::Portuguese => "Configuração API salva",
            UiLanguage::Japanese => "API設定が保存されました",
        }
    }
    
    pub fn save_failed(&self, error: &str) -> String {
        match self.lang {
            UiLanguage::Chinese => format!("保存失败: {}", error),
            UiLanguage::English => format!("Save failed: {}", error),
            UiLanguage::French => format!("Échec de l'enregistrement: {}", error),
            UiLanguage::Portuguese => format!("Falha ao salvar: {}", error),
            UiLanguage::Japanese => format!("保存失敗: {}", error),
        }
    }
    
    // ========== 错误消息 ==========
    pub fn error_get_text(&self, error: &str) -> String {
        match self.lang {
            UiLanguage::Chinese => format!("获取文本失败: {}", error),
            UiLanguage::English => format!("Failed to get text: {}", error),
            UiLanguage::French => format!("Échec de récupération du texte: {}", error),
            UiLanguage::Portuguese => format!("Falha ao obter texto: {}", error),
            UiLanguage::Japanese => format!("テキスト取得失敗: {}", error),
        }
    }
    
    pub fn error_empty_text(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "文本框为空",
            UiLanguage::English => "Text box is empty",
            UiLanguage::French => "La zone de texte est vide",
            UiLanguage::Portuguese => "A caixa de texto está vazia",
            UiLanguage::Japanese => "テキストボックスが空です",
        }
    }
    
    pub fn error_paste(&self, error: &str) -> String {
        match self.lang {
            UiLanguage::Chinese => format!("粘贴失败: {}", error),
            UiLanguage::English => format!("Paste failed: {}", error),
            UiLanguage::French => format!("Échec du collage: {}", error),
            UiLanguage::Portuguese => format!("Falha ao colar: {}", error),
            UiLanguage::Japanese => format!("貼り付け失敗: {}", error),
        }
    }
    
    pub fn error_unknown(&self) -> &'static str {
        match self.lang {
            UiLanguage::Chinese => "未知错误",
            UiLanguage::English => "Unknown error",
            UiLanguage::French => "Erreur inconnue",
            UiLanguage::Portuguese => "Erro desconhecido",
            UiLanguage::Japanese => "不明なエラー",
        }
    }
    
    // ========== 翻译引擎名称（本地化） ==========
    pub fn provider_name(&self, provider: &crate::config::TranslateProvider) -> &'static str {
        match provider {
            crate::config::TranslateProvider::Baidu => self.baidu_translate(),
            crate::config::TranslateProvider::Youdao => self.youdao_translate(),
            crate::config::TranslateProvider::DeepL => self.deepl_translate(),
        }
    }
    
    // ========== 目标语言名称（本地化） ==========
    pub fn target_lang_name(&self, lang: &crate::config::TargetLanguage) -> &'static str {
        use crate::config::TargetLanguage::*;
        match self.lang {
            UiLanguage::Chinese => match lang {
                Chinese => "简体中文",
                ChineseTraditional => "繁体中文",
                English => "英语",
                Japanese => "日语",
                Korean => "韩语",
                French => "法语",
                German => "德语",
                Spanish => "西班牙语",
                Russian => "俄语",
                Vietnamese => "越南语",
                Thai => "泰语",
                Indonesian => "印尼语",
                Malay => "马来语",
                Portuguese => "葡萄牙语",
                Italian => "意大利语",
                Dutch => "荷兰语",
                Polish => "波兰语",
                Arabic => "阿拉伯语",
                Hindi => "印地语",
            },
            UiLanguage::English => match lang {
                Chinese => "Simplified Chinese",
                ChineseTraditional => "Traditional Chinese",
                English => "English",
                Japanese => "Japanese",
                Korean => "Korean",
                French => "French",
                German => "German",
                Spanish => "Spanish",
                Russian => "Russian",
                Vietnamese => "Vietnamese",
                Thai => "Thai",
                Indonesian => "Indonesian",
                Malay => "Malay",
                Portuguese => "Portuguese",
                Italian => "Italian",
                Dutch => "Dutch",
                Polish => "Polish",
                Arabic => "Arabic",
                Hindi => "Hindi",
            },
            UiLanguage::French => match lang {
                Chinese => "Chinois simplifié",
                ChineseTraditional => "Chinois traditionnel",
                English => "Anglais",
                Japanese => "Japonais",
                Korean => "Coréen",
                French => "Français",
                German => "Allemand",
                Spanish => "Espagnol",
                Russian => "Russe",
                Vietnamese => "Vietnamien",
                Thai => "Thaï",
                Indonesian => "Indonésien",
                Malay => "Malais",
                Portuguese => "Portugais",
                Italian => "Italien",
                Dutch => "Néerlandais",
                Polish => "Polonais",
                Arabic => "Arabe",
                Hindi => "Hindi",
            },
            UiLanguage::Portuguese => match lang {
                Chinese => "Chinês simplificado",
                ChineseTraditional => "Chinês tradicional",
                English => "Inglês",
                Japanese => "Japonês",
                Korean => "Coreano",
                French => "Francês",
                German => "Alemão",
                Spanish => "Espanhol",
                Russian => "Russo",
                Vietnamese => "Vietnamita",
                Thai => "Tailandês",
                Indonesian => "Indonésio",
                Malay => "Malaio",
                Portuguese => "Português",
                Italian => "Italiano",
                Dutch => "Holandês",
                Polish => "Polonês",
                Arabic => "Árabe",
                Hindi => "Hindi",
            },
            UiLanguage::Japanese => match lang {
                Chinese => "簡体字中国語",
                ChineseTraditional => "繁体字中国語",
                English => "英語",
                Japanese => "日本語",
                Korean => "韓国語",
                French => "フランス語",
                German => "ドイツ語",
                Spanish => "スペイン語",
                Russian => "ロシア語",
                Vietnamese => "ベトナム語",
                Thai => "タイ語",
                Indonesian => "インドネシア語",
                Malay => "マレー語",
                Portuguese => "ポルトガル語",
                Italian => "イタリア語",
                Dutch => "オランダ語",
                Polish => "ポーランド語",
                Arabic => "アラビア語",
                Hindi => "ヒンディー語",
            },
        }
    }
}
