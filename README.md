# 翻译输入助手

一款便捷的 Windows 实时翻译工具，支持在任意文本框中按快捷键触发翻译。

## 功能特点

- ✨ **全局快捷键**: 在任意应用的文本框中按快捷键即可触发翻译
- 🌐 **多翻译引擎**: 支持百度翻译、有道翻译、DeepL翻译
- 🌍 **多目标语言**: 支持翻译到中文、英语、日语、韩语、法语、德语、西班牙语、俄语
- 🖥️ **GUI配置界面**: 友好的图形界面，轻松配置各项参数
- 📌 **窗口置顶**: 可选择窗口置顶显示
- 🔽 **托盘最小化**: 支持最小化到系统托盘

## 使用方法

### 1. 配置API密钥

首先需要在"API配置"页面配置翻译服务的API密钥：

#### 百度翻译
- 访问 https://fanyi-api.baidu.com/ 注册账号
- 创建应用获取 APP ID 和密钥

#### 有道翻译
- 访问 https://ai.youdao.com/ 注册账号
- 创建应用获取应用ID和应用密钥

#### DeepL翻译
- 访问 https://www.deepl.com/pro-api 注册账号
- 获取API密钥（免费版和专业版都支持）

### 2. 设置快捷键

在"设置"页面可以自定义触发翻译的快捷键：
- 默认快捷键: `Ctrl + Alt + T`
- 支持 Ctrl、Alt、Shift 组合键
- 支持 A-Z、0-9、F1-F12 等按键

### 3. 使用翻译

1. 在任意应用的文本框中输入要翻译的文字
2. 按下设置的快捷键
3. 等待翻译完成，文本将自动被替换为翻译结果

## 编译方法

确保已安装 Rust 工具链，然后运行：

```bash
cargo build --release
```

编译后的可执行文件位于 `target/release/translate_type.exe`

## 项目结构

```
src/
├── main.rs        # 主程序入口和GUI
├── config.rs      # 配置管理
├── translator.rs  # 翻译引擎实现
├── hotkey.rs      # 全局快捷键管理
├── clipboard.rs   # 剪贴板和输入模拟
└── tray.rs        # 系统托盘管理
```

## 依赖项

- `eframe/egui`: GUI框架
- `global-hotkey`: 全局快捷键支持
- `tray-icon`: 系统托盘支持
- `arboard`: 剪贴板操作
- `reqwest`: HTTP请求
- `serde`: 序列化/反序列化
- `windows`: Windows API

## 系统要求

- Windows 10/11
- 需要网络连接访问翻译API

## 许可证

MIT License
