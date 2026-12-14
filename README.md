# BTBU-LVPN

北京工商大学（BTBU）校园网 LVPN 极简客户端，基于 **L2TP over IPsec** 协议实现，免安装官方客户端，并将两步认证（统一身份认证 + 短信验证码）流程封装为简洁易用的客户端。

目前提供 **Windows（Rust / Python）** 与 **Android** 多个平台分支：

---

## 分支与版本导航

| 平台 / 分支 | 技术栈 | 说明 | 分支链接 |
|---|---|---|---|
| **Windows（Rust，推荐）** | Rust + 纯 Win32 API | 无边框圆角卡片、系统托盘、`rasapi32.dll` 计时、DPAPI 加密，单文件约 `276 KB` | [`main`](https://github.com/lztttt/BTBU-LVPN/tree/main) |
| **Windows（Python）** | Python + CustomTkinter | 轻量单文件脚本，现代桌面卡片与托盘驻留，方便直接运行与二次修改 | [`python`](https://github.com/lztttt/BTBU-LVPN/tree/python) |
| **Android（Kotlin）** | Kotlin + Jetpack Compose + `VpnService` | 纯用户态 IKEv1 / IPsec ESP / L2TP / PPP 协议栈，适配 **Android 12+**（无需系统内置 L2TP，免 Root） | [`android`](https://github.com/lztttt/BTBU-LVPN/tree/android) |

---

## 目录结构（`main` 分支）

```text
BTBU-LVPN/
└── rust/                  # Rust + 纯 Win32 API 原生版本（推荐）
    ├── src/
    ├── assets/
    ├── Cargo.toml
    └── build.rs
```

---

## 核心特性

- **极简现代界面**：无边框圆角卡片，自动跟随系统深色/浅色主题。
- **两步认证自动化**：输入一次学号与统一身份认证密码后自动加密保存；连接时先触发短信验证，再切6位验证码输入，一键连接。
- **凭证安全持久化**：使用 **Windows DPAPI**加密保存至 `~/.btbu_lvpn.json`
- **连接计时**：通过 `rasapi32.dll`读取VPN连接时长
- **低资源无感驻留**：支持最小化至系统托盘、单实例互斥唤醒、自动连接与开机自启（`--tray` 静默进托盘）。

---

## 使用方式

### 1. 直接使用编译版（推荐）
前往 [Releases](https://github.com/lztttt/BTBU-LVPN/releases) 下载 `BTBU-LVPN.exe`（Rust 编译，约 `276 KB`），双击即可运行。

### 2. 自行编译 Rust 版
```powershell
cd rust
cargo build --release
# 产物位于 rust/target/release/btbu-lvpn.exe
```

### 3. 运行 Python 版（[`python` 分支](https://github.com/lztttt/BTBU-LVPN/tree/python)）
切换至 `python` 分支，需 Python 3.10+ 并安装 `customtkinter`：
```powershell
git checkout python
pip install customtkinter
pythonw python/btbu_lvpn.pyw
```

### 4. 使用 Android 版（[`android` 分支](https://github.com/lztttt/BTBU-LVPN/tree/android)）
切换至 `android` 分支（基于 [Flo354/L2TP-IPSec-VPN-for-Android](https://github.com/Flo354/L2TP-IPSec-VPN-for-Android) 二次开发，Android 12+ 可直接连接）：
```powershell
git checkout android
cd android
./gradlew :app:assembleDebug
```

---

## 常见问题排查

- **提示“无法访问 LVPN 服务器”（错误 868 / 800 / 678）**：请检查网络连接、DNS 解析，或确认当前是否已直接处于校园网内网。
- **提示错误 809（路由器/Wi-Fi 后 NAT 穿透受限）**：以管理员身份运行以下命令并重启电脑：
  
  ```powershell
  reg add "HKLM\SYSTEM\CurrentControlSet\Services\PolicyAgent" /v AssumeUDPEncapsulationContextOnSendRule /t REG_DWORD /d 2 /f
  ```
- **提示错误 789（L2TP/IPsec 协商失败）**：部分运营商网络会屏蔽 UDP 500/4500/1701，可尝试切换热点，或使用学校官方 WebVPN / UniVPN SSL 模式。

---

## 免责声明

- 本项目为个人学习与便利校园网访问而开发的第三方工具，与学校官方、服务提供商无任何关联。
- 本工具仅封装调用 Windows 系统自带的 L2TP/IPsec 拨号与凭据加密接口，不收集、不上传任何个人账号密码或网络数据。
- 软件按“原样”（AS IS）提供，作者不对因使用本工具导致的网络中断、账号锁定或其他间接损失承担责任；请严格遵守学校校园网及信息安全管理规定，仅在个人授权范围内使用。

---

## 开源协议

本项目采用 **[PolyForm Noncommercial License 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0)**（详见 [LICENSE](LICENSE)）：

- **禁止商用**：仅限个人学习、学术研究与非营利用途，严禁用于任何商业或盈利性行为。
- **保留署名**：转载、修改或基于本项目进行二次分发时，须保留原作者署名（`lztttt`）及原项目仓库地址（<https://github.com/lztttt/BTBU-LVPN>）。

