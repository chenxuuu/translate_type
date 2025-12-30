use arboard::Clipboard;
use std::thread;
use std::time::Duration;

#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT, VK_A, VK_C, VK_V,
};

pub struct ClipboardManager {
    clipboard: Clipboard,
}

impl ClipboardManager {
    pub fn new() -> Result<Self, String> {
        let clipboard = Clipboard::new()
            .map_err(|e| format!("创建剪贴板管理器失败: {}", e))?;
        Ok(ClipboardManager { clipboard })
    }

    pub fn get_text(&mut self) -> Result<String, String> {
        self.clipboard.get_text()
            .map_err(|e| format!("读取剪贴板失败: {}", e))
    }

    pub fn set_text(&mut self, text: &str) -> Result<(), String> {
        self.clipboard.set_text(text)
            .map_err(|e| format!("设置剪贴板失败: {}", e))
    }
}

/// 等待所有修饰键释放
#[cfg(windows)]
fn wait_for_modifiers_release() {
    unsafe {
        // 等待 Ctrl, Alt, Shift 都释放
        for _ in 0..50 {  // 最多等待500ms
            let ctrl_pressed = GetAsyncKeyState(VK_CONTROL.0 as i32) < 0;
            let alt_pressed = GetAsyncKeyState(VK_MENU.0 as i32) < 0;
            let shift_pressed = GetAsyncKeyState(VK_SHIFT.0 as i32) < 0;
            
            if !ctrl_pressed && !alt_pressed && !shift_pressed {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
    // 额外延迟确保完全释放
    thread::sleep(Duration::from_millis(50));
}

/// 释放所有修饰键
#[cfg(windows)]
fn release_all_modifiers() -> Result<(), String> {
    unsafe {
        let inputs = [
            // 释放 Ctrl
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_CONTROL,
                        wScan: 0,
                        dwFlags: KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
            // 释放 Alt
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_MENU,
                        wScan: 0,
                        dwFlags: KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
            // 释放 Shift
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_SHIFT,
                        wScan: 0,
                        dwFlags: KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
        ];
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
    Ok(())
}

/// 获取当前焦点文本框中的所有文本
/// 通过模拟 Ctrl+A 选中全部, 然后 Ctrl+C 复制
#[cfg(windows)]
pub fn get_focused_text() -> Result<String, String> {
    // 先释放所有修饰键并等待
    release_all_modifiers()?;
    wait_for_modifiers_release();
    
    // 额外延迟
    thread::sleep(Duration::from_millis(100));

    // 模拟 Ctrl+A 选中全部
    simulate_ctrl_key(VK_A)?;
    thread::sleep(Duration::from_millis(100));

    // 模拟 Ctrl+C 复制
    simulate_ctrl_key(VK_C)?;
    thread::sleep(Duration::from_millis(150));

    // 读取剪贴板
    let mut clipboard = ClipboardManager::new()?;
    let text = clipboard.get_text()?;

    Ok(text)
}

/// 将翻译后的文本设置到当前焦点文本框
/// 通过模拟 Ctrl+V 粘贴
#[cfg(windows)]
pub fn set_focused_text(text: &str) -> Result<(), String> {
    let mut clipboard = ClipboardManager::new()?;
    clipboard.set_text(text)?;

    thread::sleep(Duration::from_millis(100));

    // 模拟 Ctrl+V 粘贴
    simulate_ctrl_key(VK_V)?;
    
    thread::sleep(Duration::from_millis(50));

    Ok(())
}

#[cfg(windows)]
fn simulate_ctrl_key(key: VIRTUAL_KEY) -> Result<(), String> {
    unsafe {
        // 按下 Ctrl
        let ctrl_down = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_CONTROL,
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        // 按下目标键
        let key_down = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        // 释放目标键
        let key_up = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        // 释放 Ctrl
        let ctrl_up = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_CONTROL,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        // 分开发送，确保顺序正确
        let down_inputs = [ctrl_down, key_down];
        let up_inputs = [key_up, ctrl_up];
        
        SendInput(&down_inputs, std::mem::size_of::<INPUT>() as i32);
        thread::sleep(Duration::from_millis(20));
        SendInput(&up_inputs, std::mem::size_of::<INPUT>() as i32);
    }

    Ok(())
}

#[cfg(not(windows))]
pub fn get_focused_text() -> Result<String, String> {
    Err("此功能仅支持 Windows 平台".to_string())
}

#[cfg(not(windows))]
pub fn set_focused_text(_text: &str) -> Result<(), String> {
    Err("此功能仅支持 Windows 平台".to_string())
}
