use global_hotkey::{GlobalHotKeyManager, GlobalHotKeyEvent, hotkey::{HotKey, Modifiers, Code}};
use crate::config::HotkeyConfig;

pub struct HotkeyManager {
    manager: GlobalHotKeyManager,
    current_hotkey: Option<HotKey>,
    current_id: Option<u32>,
}

impl HotkeyManager {
    pub fn new() -> Result<Self, String> {
        let manager = GlobalHotKeyManager::new()
            .map_err(|e| format!("创建热键管理器失败: {}", e))?;
        
        Ok(HotkeyManager {
            manager,
            current_hotkey: None,
            current_id: None,
        })
    }

    pub fn register(&mut self, config: &HotkeyConfig) -> Result<u32, String> {
        // 先注销之前的热键
        self.unregister();

        let mut modifiers = Modifiers::empty();
        if config.ctrl {
            modifiers |= Modifiers::CONTROL;
        }
        if config.alt {
            modifiers |= Modifiers::ALT;
        }
        if config.shift {
            modifiers |= Modifiers::SHIFT;
        }

        let code = key_str_to_code(&config.key)
            .ok_or_else(|| format!("不支持的按键: {}", config.key))?;

        let hotkey = HotKey::new(Some(modifiers), code);
        let id = hotkey.id();
        
        self.manager.register(hotkey)
            .map_err(|e| format!("注册热键失败: {}", e))?;
        
        self.current_hotkey = Some(hotkey);
        self.current_id = Some(id);
        
        Ok(id)
    }

    pub fn unregister(&mut self) {
        if let Some(hotkey) = self.current_hotkey.take() {
            let _ = self.manager.unregister(hotkey);
            self.current_id = None;
        }
    }

    pub fn get_current_id(&self) -> Option<u32> {
        self.current_id
    }
}

fn key_str_to_code(key: &str) -> Option<Code> {
    match key.to_uppercase().as_str() {
        "A" => Some(Code::KeyA),
        "B" => Some(Code::KeyB),
        "C" => Some(Code::KeyC),
        "D" => Some(Code::KeyD),
        "E" => Some(Code::KeyE),
        "F" => Some(Code::KeyF),
        "G" => Some(Code::KeyG),
        "H" => Some(Code::KeyH),
        "I" => Some(Code::KeyI),
        "J" => Some(Code::KeyJ),
        "K" => Some(Code::KeyK),
        "L" => Some(Code::KeyL),
        "M" => Some(Code::KeyM),
        "N" => Some(Code::KeyN),
        "O" => Some(Code::KeyO),
        "P" => Some(Code::KeyP),
        "Q" => Some(Code::KeyQ),
        "R" => Some(Code::KeyR),
        "S" => Some(Code::KeyS),
        "T" => Some(Code::KeyT),
        "U" => Some(Code::KeyU),
        "V" => Some(Code::KeyV),
        "W" => Some(Code::KeyW),
        "X" => Some(Code::KeyX),
        "Y" => Some(Code::KeyY),
        "Z" => Some(Code::KeyZ),
        "0" => Some(Code::Digit0),
        "1" => Some(Code::Digit1),
        "2" => Some(Code::Digit2),
        "3" => Some(Code::Digit3),
        "4" => Some(Code::Digit4),
        "5" => Some(Code::Digit5),
        "6" => Some(Code::Digit6),
        "7" => Some(Code::Digit7),
        "8" => Some(Code::Digit8),
        "9" => Some(Code::Digit9),
        "F1" => Some(Code::F1),
        "F2" => Some(Code::F2),
        "F3" => Some(Code::F3),
        "F4" => Some(Code::F4),
        "F5" => Some(Code::F5),
        "F6" => Some(Code::F6),
        "F7" => Some(Code::F7),
        "F8" => Some(Code::F8),
        "F9" => Some(Code::F9),
        "F10" => Some(Code::F10),
        "F11" => Some(Code::F11),
        "F12" => Some(Code::F12),
        "SPACE" => Some(Code::Space),
        "ENTER" => Some(Code::Enter),
        "TAB" => Some(Code::Tab),
        "ESCAPE" | "ESC" => Some(Code::Escape),
        "`" | "BACKQUOTE" => Some(Code::Backquote),
        _ => None,
    }
}

pub fn get_available_keys() -> Vec<&'static str> {
    vec![
        "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M",
        "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
        "0", "1", "2", "3", "4", "5", "6", "7", "8", "9",
        "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
        "`", "SPACE",
    ]
}

pub fn check_hotkey_event() -> Option<GlobalHotKeyEvent> {
    GlobalHotKeyEvent::receiver().try_recv().ok()
}
