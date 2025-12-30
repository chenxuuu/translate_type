#![windows_subsystem = "windows"]

use eframe::egui;
use std::sync::{Arc, Mutex};
use std::thread;
use global_hotkey::HotKeyState;

mod config;
mod translator;
mod hotkey;
mod clipboard;
mod i18n;

use config::{AppConfig, TranslateProvider, TargetLanguage, HotkeyConfig};
use translator::Translator;
use hotkey::{HotkeyManager, check_hotkey_event, get_available_keys};
use i18n::{I18n, UiLanguage};

#[derive(Clone, PartialEq)]
enum AppTab {
    Main,
    Settings,
    ApiConfig,
    About,
}

#[derive(Clone)]
enum TranslateStatus {
    Idle,
    GettingText,
    Translating,
    Success(String),
    Error(String),
    Cancelled,
}

struct TranslateTypeApp {
    config: AppConfig,
    current_tab: AppTab,
    
    // 国际化
    i18n: I18n,
    
    // 翻译状态
    translate_status: Arc<Mutex<TranslateStatus>>,
    is_translating: Arc<Mutex<bool>>,
    cancel_flag: Arc<Mutex<bool>>,
    
    // 热键管理
    hotkey_manager: Option<HotkeyManager>,
    hotkey_id: Option<u32>,
    
    // 配置编辑临时变量
    editing_hotkey: HotkeyConfig,
    
    // 浮窗显示
    show_status_window: bool,
    status_window_timer: f32,
    
    // 消息提示
    toast_message: Option<String>,
    toast_timer: f32,
    
    // 双击检测
    last_hotkey_time: Option<std::time::Instant>,
}

impl TranslateTypeApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // 设置字体（支持中日韩等多语言）
        setup_fonts(&cc.egui_ctx);
        
        let config = AppConfig::load();
        let editing_hotkey = config.hotkey.clone();
        
        // 初始化国际化：如果用户设置了语言则使用设置的，否则自动检测
        let ui_lang = config.ui_language.unwrap_or_else(UiLanguage::detect_system_language);
        let i18n = I18n::new(ui_lang);
        
        let mut app = TranslateTypeApp {
            config,
            current_tab: AppTab::Main,
            i18n,
            translate_status: Arc::new(Mutex::new(TranslateStatus::Idle)),
            is_translating: Arc::new(Mutex::new(false)),
            cancel_flag: Arc::new(Mutex::new(false)),
            hotkey_manager: None,
            hotkey_id: None,
            editing_hotkey,
            show_status_window: false,
            status_window_timer: 0.0,
            toast_message: None,
            toast_timer: 0.0,
            last_hotkey_time: None,
        };
        
        // 初始化热键
        app.init_hotkey();
        
        app
    }
    
    fn init_hotkey(&mut self) {
        match HotkeyManager::new() {
            Ok(mut manager) => {
                match manager.register(&self.config.hotkey) {
                    Ok(id) => {
                        self.hotkey_id = Some(id);
                        self.hotkey_manager = Some(manager);
                    }
                    Err(e) => {
                        self.show_toast(&self.i18n.hotkey_register_failed(&e));
                    }
                }
            }
            Err(e) => {
                self.show_toast(&self.i18n.hotkey_manager_failed(&e));
            }
        }
    }
    
    fn show_toast(&mut self, message: &str) {
        self.toast_message = Some(message.to_string());
        self.toast_timer = 3.0;
    }
    
    fn start_translation(&mut self) {
        // 检查是否正在翻译
        {
            let is_translating = self.is_translating.lock().unwrap();
            if *is_translating {
                return;
            }
        }
        
        // 设置状态
        {
            let mut status = self.translate_status.lock().unwrap();
            *status = TranslateStatus::GettingText;
        }
        {
            let mut is_translating = self.is_translating.lock().unwrap();
            *is_translating = true;
        }
        {
            let mut cancel_flag = self.cancel_flag.lock().unwrap();
            *cancel_flag = false;
        }
        
        self.show_status_window = true;
        
        // 启动翻译线程
        let status = self.translate_status.clone();
        let is_translating = self.is_translating.clone();
        let cancel_flag = self.cancel_flag.clone();
        let config = self.config.clone();
        let ui_lang = self.i18n.language();
        
        thread::spawn(move || {
            let i18n = I18n::new(ui_lang);
            
            // 获取文本
            let text = match clipboard::get_focused_text() {
                Ok(t) => t,
                Err(e) => {
                    let mut status = status.lock().unwrap();
                    *status = TranslateStatus::Error(i18n.error_get_text(&e));
                    let mut is_translating = is_translating.lock().unwrap();
                    *is_translating = false;
                    return;
                }
            };
            
            // 检查取消
            {
                let cancel = cancel_flag.lock().unwrap();
                if *cancel {
                    let mut status = status.lock().unwrap();
                    *status = TranslateStatus::Cancelled;
                    let mut is_translating = is_translating.lock().unwrap();
                    *is_translating = false;
                    return;
                }
            }
            
            if text.trim().is_empty() {
                let mut status = status.lock().unwrap();
                *status = TranslateStatus::Error(i18n.error_empty_text().to_string());
                let mut is_translating = is_translating.lock().unwrap();
                *is_translating = false;
                return;
            }
            
            // 更新状态为翻译中
            {
                let mut status = status.lock().unwrap();
                *status = TranslateStatus::Translating;
            }
            
            // 执行翻译
            let translator = Translator::new();
            let result = translator.translate(
                &text,
                &config.provider,
                &config.target_language,
                &config.api,
            );
            
            // 检查取消
            {
                let cancel = cancel_flag.lock().unwrap();
                if *cancel {
                    let mut status = status.lock().unwrap();
                    *status = TranslateStatus::Cancelled;
                    let mut is_translating = is_translating.lock().unwrap();
                    *is_translating = false;
                    return;
                }
            }
            
            if result.success {
                // 粘贴翻译结果
                if let Err(e) = clipboard::set_focused_text(&result.translated_text) {
                    let mut status = status.lock().unwrap();
                    *status = TranslateStatus::Error(i18n.error_paste(&e));
                } else {
                    let mut status = status.lock().unwrap();
                    *status = TranslateStatus::Success(result.translated_text);
                }
            } else {
                let mut status = status.lock().unwrap();
                *status = TranslateStatus::Error(
                    result.error_message.unwrap_or_else(|| i18n.error_unknown().to_string())
                );
            }
            
            let mut is_translating = is_translating.lock().unwrap();
            *is_translating = false;
        });
    }
    
    fn cancel_translation(&mut self) {
        let mut cancel_flag = self.cancel_flag.lock().unwrap();
        *cancel_flag = true;
    }
    
    fn update_hotkey(&mut self) {
        if let Some(ref mut manager) = self.hotkey_manager {
            match manager.register(&self.config.hotkey) {
                Ok(id) => {
                    self.hotkey_id = Some(id);
                    self.show_toast(self.i18n.hotkey_updated());
                }
                Err(e) => {
                    self.show_toast(&self.i18n.hotkey_update_failed(&e));
                }
            }
        }
    }
    
    fn render_main_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading(self.i18n.main_title());
        ui.add_space(20.0);
        
        ui.horizontal(|ui| {
            ui.label(self.i18n.current_hotkey());
            ui.strong(self.config.hotkey.display_with_text(self.i18n.double_tap()));
        });
        
        ui.add_space(10.0);
        
        ui.horizontal(|ui| {
            ui.label(self.i18n.translate_engine());
            ui.strong(self.i18n.provider_name(&self.config.provider));
        });
        
        ui.horizontal(|ui| {
            ui.label(self.i18n.target_language());
            ui.strong(self.i18n.target_lang_name(&self.config.target_language));
        });
        
        ui.add_space(20.0);
        
        ui.label(self.i18n.usage_instructions());
        ui.label(self.i18n.instruction_1());
        ui.label(self.i18n.instruction_2());
        ui.label(self.i18n.instruction_3());
        
        ui.add_space(20.0);
        
        if ui.button(self.i18n.test_translation()).clicked() {
            self.start_translation();
        }
    }
    
    fn render_settings_tab(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading(self.i18n.basic_settings());
            ui.add_space(10.0);
            
            // 翻译引擎选择
            ui.horizontal(|ui| {
                ui.label(self.i18n.translate_engine());
                egui::ComboBox::from_id_salt("provider_combo")
                    .selected_text(self.i18n.provider_name(&self.config.provider))
                    .show_ui(ui, |ui| {
                        for provider in TranslateProvider::all() {
                            ui.selectable_value(
                                &mut self.config.provider,
                                provider.clone(),
                                self.i18n.provider_name(&provider),
                            );
                        }
                    });
            });
            
            ui.add_space(10.0);
            
            // 目标语言选择
            ui.horizontal(|ui| {
                ui.label(self.i18n.target_language());
                egui::ComboBox::from_id_salt("language_combo")
                    .selected_text(self.i18n.target_lang_name(&self.config.target_language))
                    .show_ui(ui, |ui| {
                        for lang in TargetLanguage::all() {
                            ui.selectable_value(
                                &mut self.config.target_language,
                                lang.clone(),
                                self.i18n.target_lang_name(&lang),
                            );
                        }
                    });
            });
            
            ui.add_space(20.0);
            ui.separator();
            ui.add_space(10.0);
            
            // 快捷键设置
            ui.heading(self.i18n.hotkey_settings());
            ui.add_space(10.0);
            
            ui.horizontal(|ui| {
                ui.label(self.i18n.current_hotkey());
                ui.strong(self.config.hotkey.display_with_text(self.i18n.double_tap()));
            });
            
            ui.add_space(10.0);
            
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.editing_hotkey.ctrl, "Ctrl");
                ui.checkbox(&mut self.editing_hotkey.alt, "Alt");
                ui.checkbox(&mut self.editing_hotkey.shift, "Shift");
                
                ui.label("+");
                
                egui::ComboBox::from_id_salt("key_combo")
                    .selected_text(&self.editing_hotkey.key)
                    .show_ui(ui, |ui| {
                        for key in get_available_keys() {
                            ui.selectable_value(
                                &mut self.editing_hotkey.key,
                                key.to_string(),
                                if key == "SPACE" { self.i18n.space_key() } else { key },
                            );
                        }
                    });
            });
            
            // 当没有修饰键时显示双击选项
            if !self.editing_hotkey.has_modifier() {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.editing_hotkey.double_tap, self.i18n.double_tap());
                    ui.label(self.i18n.double_tap_hint());
                });
            } else {
                self.editing_hotkey.double_tap = false;
            }
            
            ui.add_space(10.0);
            
            if ui.button(self.i18n.apply_hotkey()).clicked() {
                self.config.hotkey = self.editing_hotkey.clone();
                self.update_hotkey();
            }
            
            ui.add_space(20.0);
            ui.separator();
            ui.add_space(10.0);
            
            // 语言设置
            ui.heading(self.i18n.language_settings());
            ui.add_space(10.0);
            
            let current_lang = self.config.ui_language.unwrap_or_else(UiLanguage::detect_system_language);
            ui.horizontal(|ui| {
                ui.label(self.i18n.ui_language());
                egui::ComboBox::from_id_salt("ui_language_combo")
                    .selected_text(current_lang.display_name())
                    .show_ui(ui, |ui| {
                        for lang in UiLanguage::all() {
                            if ui.selectable_label(current_lang == lang, lang.display_name()).clicked() {
                                self.config.ui_language = Some(lang);
                                self.i18n.set_language(lang);
                            }
                        }
                    });
            });
            
            ui.add_space(20.0);
            ui.separator();
            ui.add_space(10.0);
            
            // 窗口设置
            ui.heading(self.i18n.window_settings());
            ui.add_space(10.0);
            
            ui.checkbox(&mut self.config.always_on_top, self.i18n.always_on_top());
            
            ui.add_space(20.0);
            
            if ui.button(self.i18n.save_settings()).clicked() {
                match self.config.save() {
                    Ok(()) => self.show_toast(self.i18n.settings_saved()),
                    Err(e) => self.show_toast(&self.i18n.save_failed(&e)),
                }
            }
        });
    }
    
    fn render_api_config_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading(self.i18n.api_config_title());
        ui.add_space(10.0);
        
        egui::ScrollArea::vertical().show(ui, |ui| {
            // 百度翻译配置
            ui.collapsing(self.i18n.baidu_translate(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(self.i18n.app_id());
                    ui.text_edit_singleline(&mut self.config.api.baidu_app_id);
                });
                ui.horizontal(|ui| {
                    ui.label(self.i18n.secret_key());
                    ui.add(egui::TextEdit::singleline(&mut self.config.api.baidu_secret_key).password(true));
                });
                ui.label(format!("{} https://fanyi-api.baidu.com/", self.i18n.apply_url()));
            });
            
            ui.add_space(10.0);
            
            // 有道翻译配置
            ui.collapsing(self.i18n.youdao_translate(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(self.i18n.app_key());
                    ui.text_edit_singleline(&mut self.config.api.youdao_app_key);
                });
                ui.horizontal(|ui| {
                    ui.label(self.i18n.app_secret());
                    ui.add(egui::TextEdit::singleline(&mut self.config.api.youdao_app_secret).password(true));
                });
                ui.label(format!("{} https://ai.youdao.com/", self.i18n.apply_url()));
            });
            
            ui.add_space(10.0);
            
            // DeepL配置
            ui.collapsing(self.i18n.deepl_translate(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(self.i18n.api_key());
                    ui.add(egui::TextEdit::singleline(&mut self.config.api.deepl_api_key).password(true));
                });
                ui.checkbox(&mut self.config.api.deepl_use_free, self.i18n.use_free_api());
                ui.label(format!("{} https://www.deepl.com/pro-api", self.i18n.apply_url()));
            });
            
            ui.add_space(20.0);
            
            if ui.button(self.i18n.save_api_config()).clicked() {
                match self.config.save() {
                    Ok(()) => self.show_toast(self.i18n.api_config_saved()),
                    Err(e) => self.show_toast(&self.i18n.save_failed(&e)),
                }
            }
        });
    }
    
    fn render_about_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading(self.i18n.about_title());
        ui.add_space(20.0);
        
        ui.label(self.i18n.version_info());
        ui.add_space(10.0);
        ui.label(self.i18n.description());
        ui.add_space(20.0);
        
        ui.label(self.i18n.features());
        ui.label(self.i18n.feature_1());
        ui.label(self.i18n.feature_2());
        ui.label(self.i18n.feature_3());
        
        ui.add_space(20.0);
        ui.separator();
        ui.add_space(10.0);
        
        ui.label(self.i18n.how_to_use());
        ui.label(self.i18n.step_1());
        ui.label(self.i18n.step_2());
        ui.label(self.i18n.step_3());
    }
    
    fn render_status_window(&mut self, ctx: &egui::Context) {
        if !self.show_status_window {
            return;
        }
        
        let status = {
            let status = self.translate_status.lock().unwrap();
            status.clone()
        };
        
        egui::Window::new(self.i18n.status_title())
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_min_width(250.0);
                
                match &status {
                    TranslateStatus::Idle => {
                        ui.label(self.i18n.status_ready());
                    }
                    TranslateStatus::GettingText => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(self.i18n.status_getting_text());
                        });
                    }
                    TranslateStatus::Translating => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(self.i18n.status_translating());
                        });
                    }
                    TranslateStatus::Success(text) => {
                        ui.colored_label(egui::Color32::GREEN, self.i18n.status_success());
                        ui.add_space(5.0);
                        ui.label(self.i18n.translated_chars(text.len()));
                        self.status_window_timer = 2.0;
                    }
                    TranslateStatus::Error(msg) => {
                        ui.colored_label(egui::Color32::RED, self.i18n.status_failed());
                        ui.add_space(5.0);
                        ui.label(msg);
                        self.status_window_timer = 3.0;
                    }
                    TranslateStatus::Cancelled => {
                        ui.colored_label(egui::Color32::YELLOW, self.i18n.status_cancelled());
                        self.status_window_timer = 1.0;
                    }
                }
                
                ui.add_space(10.0);
                
                let is_translating = {
                    let is_translating = self.is_translating.lock().unwrap();
                    *is_translating
                };
                
                if is_translating {
                    if ui.button(self.i18n.btn_cancel()).clicked() {
                        self.cancel_translation();
                    }
                } else {
                    if ui.button(self.i18n.btn_close()).clicked() {
                        self.show_status_window = false;
                        let mut status = self.translate_status.lock().unwrap();
                        *status = TranslateStatus::Idle;
                    }
                }
            });
    }
    
    fn render_toast(&mut self, ctx: &egui::Context) {
        if let Some(ref message) = self.toast_message.clone() {
            egui::Window::new(self.i18n.toast_title())
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -50.0])
                .show(ctx, |ui| {
                    ui.label(message);
                });
        }
    }
}

impl eframe::App for TranslateTypeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 检查热键事件
        if let Some(event) = check_hotkey_event() {
            if event.state == HotKeyState::Pressed {
                if Some(event.id) == self.hotkey_id {
                    // 检查是否需要双击触发
                    if self.config.hotkey.double_tap && !self.config.hotkey.has_modifier() {
                        let now = std::time::Instant::now();
                        if let Some(last_time) = self.last_hotkey_time {
                            // 双击间隔在300ms内触发
                            if now.duration_since(last_time).as_millis() < 300 {
                                self.start_translation();
                                self.last_hotkey_time = None;
                            } else {
                                self.last_hotkey_time = Some(now);
                            }
                        } else {
                            self.last_hotkey_time = Some(now);
                        }
                    } else {
                        self.start_translation();
                    }
                }
            }
        }
        
        // 设置置顶
        if self.config.always_on_top {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
        }
        
        // 更新计时器
        let dt = ctx.input(|i| i.stable_dt);
        
        if self.toast_timer > 0.0 {
            self.toast_timer -= dt;
            if self.toast_timer <= 0.0 {
                self.toast_message = None;
            }
        }
        
        // 自动关闭状态窗口
        if self.status_window_timer > 0.0 {
            self.status_window_timer -= dt;
            if self.status_window_timer <= 0.0 {
                let is_translating = {
                    let is_translating = self.is_translating.lock().unwrap();
                    *is_translating
                };
                if !is_translating {
                    self.show_status_window = false;
                    let mut status = self.translate_status.lock().unwrap();
                    *status = TranslateStatus::Idle;
                }
            }
        }
        
        // 主界面
        egui::TopBottomPanel::top("tab_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.current_tab, AppTab::Main, self.i18n.tab_main());
                ui.selectable_value(&mut self.current_tab, AppTab::Settings, self.i18n.tab_settings());
                ui.selectable_value(&mut self.current_tab, AppTab::ApiConfig, self.i18n.tab_api_config());
                ui.selectable_value(&mut self.current_tab, AppTab::About, self.i18n.tab_about());
            });
        });
        
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.current_tab {
                AppTab::Main => self.render_main_tab(ui),
                AppTab::Settings => self.render_settings_tab(ui),
                AppTab::ApiConfig => self.render_api_config_tab(ui),
                AppTab::About => self.render_about_tab(ui),
            }
        });
        
        // 状态浮窗
        self.render_status_window(ctx);
        
        // Toast提示
        self.render_toast(ctx);
        
        // 请求持续重绘
        ctx.request_repaint();
    }
    
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // 清理资源
        if let Some(ref mut manager) = self.hotkey_manager {
            manager.unregister();
        }
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    
    // 添加中文字体
    fonts.font_data.insert(
        "microsoft_yahei".to_owned(),
        egui::FontData::from_static(include_bytes!("C:\\Windows\\Fonts\\msyh.ttc")).into(),
    );
    
    // 设置字体优先级
    fonts.families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "microsoft_yahei".to_owned());
    
    fonts.families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("microsoft_yahei".to_owned());
    
    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 450.0])
            .with_min_inner_size([400.0, 350.0])
            .with_icon(load_icon()),
        ..Default::default()
    };
    
    eframe::run_native(
        "翻译输入助手",
        options,
        Box::new(|cc| Ok(Box::new(TranslateTypeApp::new(cc)))),
    )
}

fn load_icon() -> egui::IconData {
    // 创建一个简单的图标
    let size = 32u32;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    
    for y in 0..size {
        for x in 0..size {
            // 创建一个简单的T字母图标
            let in_t = (x >= 8 && x < 24 && y >= 4 && y < 10) || // 横
                       (x >= 13 && x < 19 && y >= 4 && y < 28);   // 竖
            
            if in_t {
                // 蓝色
                rgba.push(66);  // R
                rgba.push(133); // G
                rgba.push(244); // B
                rgba.push(255); // A
            } else {
                // 白色背景
                rgba.push(255);
                rgba.push(255);
                rgba.push(255);
                rgba.push(255);
            }
        }
    }
    
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}
