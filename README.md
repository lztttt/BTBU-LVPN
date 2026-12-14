# BTBU-LVPN

北京工商大学（BTBU）校园网 LVPN 极简客户端，基于 **Windows 原生 L2TP over IPsec** 协议实现，免安装 UniVPN 客户端，并将两步认证流程封装为简洁的桌面卡片与系统托盘工具。

---

## 目录结构

```text
BTBU-LVPN/
├── rust/                  # Rust + 纯 Win32 API 原生版本（推荐）
│   ├── src/
│   ├── assets/
│   ├── Cargo.toml
│   └── build.rs
├── python/                # Python + CustomTkinter 版本（单文件脚本）
    └── btbu_lvpn.pyw      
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

### 3. 运行 Python 版
需 Python 3.10+ 并安装 `customtkinter`：
```powershell
pip install customtkinter
pythonw python/btbu_lvpn.pyw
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

