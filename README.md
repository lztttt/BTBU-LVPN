# BTBU-LVPN (Android)

北京工商大学（BTBU）校园网 LVPN 极简 Android 客户端。  
由于 Android 12+ 逐步移除了系统内置 L2TP/IPsec 客户端，本分支基于开源纯 Kotlin 用户态实现 [Flo354/L2TP-IPSec-VPN-for-Android](https://github.com/Flo354/L2TP-IPSec-VPN-for-Android) 进行适配与界面重构，通过 `VpnService` 即可直接连接学校 LVPN。

---

## 目录结构

```text
BTBU-LVPN/
├── android/
│   ├── app/                  # Jetpack Compose 界面、VpnService 前台服务与配置持久化
│   ├── core/                 # 纯 Kotlin 用户态 IKEv1 / IPsec ESP / L2TP / PPP 协议栈
│   ├── gradle/               # Gradle Wrapper 与版本目录
│   └── LICENSE.upstream      # 上游项目 MIT 开源协议
├── LICENSE                   # 本项目 PolyForm Noncommercial 1.0.0 协议
└── README.md
```

---

## 核心特性

- **适配高版本 Android**：不依赖系统设置里的旧版 L2TP 入口，基于 `VpnService` 在用户态完成 IKEv1 / IPsec / L2TP / PPP 协商。
- **开箱即用的学校参数**：内置默认服务器 `lvpn.btbu.edu.cn`、预共享密钥 `BTBU` 与对应加密套件（`AES_CBC_128 / SHA1 / MODP_1024`、`ESP_AES_CBC_128 / HMAC_SHA1_96`）。
- **两步认证流程优化**：输入学号与统一身份认证密码后点击圆形主按钮，自动触发短信验证码并平滑切换至 6 位验证码输入框（拦截首次触发时服务端故意返回的认证失败闪现提示）。
- **简洁现代界面**：Material 3 卡片与 `144dp` 圆形连接按钮，支持连接状态与时长显示、折叠式账号设置、直达 `校园网服务`（`self.btbu.edu.cn`）与 `GitHub` 仓库入口。
- **本地加密保存**：账号与密码使用 Android 加密存储持久化，不上传任何个人凭据。

---

## 构建与安装

在 `android/` 目录下执行：

```powershell
./gradlew :app:assembleDebug
```

编译产物位于 `android/app/build/outputs/apk/debug/app-debug.apk`。  
（如需本地指定 SDK 路径，可在 `android/local.properties` 中配置 `sdk.dir`，该文件已加入 `.gitignore`。）

---

## 使用说明

1. 首次连接时请授予应用 **VPN 连接权限** 与 **通知权限**（用于前台服务保活与状态显示）。
2. 从最近任务列表划掉卡片不会断开 VPN；若在系统设置中**强行停止**应用，系统会立即回收 VPN 接口并恢复直连，下次打开可重新发起连接。

---

## 致谢

衷心感谢 **[Florian Pradines](https://github.com/Flo354)** 开源的 **[Flo354/L2TP-IPSec-VPN-for-Android](https://github.com/Flo354/L2TP-IPSec-VPN-for-Android)** 项目。  
本项目 Android 分支底层的纯 Kotlin 用户态 IKEv1 / IPsec ESP / L2TP / PPP 协议栈及 `VpnService` 隧道核心逻辑均基于该上游项目构建，让高版本 Android 设备无需 Root 即可使用校园网 L2TP/IPsec VPN。

---

## 免责声明

- 本项目为个人学习与便利校园网访问而开发的第三方工具，与学校官方、服务提供商无任何关联。
- 本工具仅在本地发起标准的 L2TP/IPsec 连接，不收集、不上传任何个人账号密码或网络数据。
- 软件按“原样”（AS IS）提供，作者不对因使用本工具导致的网络中断、账号锁定或其他间接损失承担责任；请严格遵守学校校园网及信息安全管理规定，仅在个人授权范围内使用。

---

## 开源协议

- 上游协议栈基于 **[Flo354/L2TP-IPSec-VPN-for-Android](https://github.com/Flo354/L2TP-IPSec-VPN-for-Android)**，遵循 **MIT License**（`Copyright (c) 2026 Florian Pradines`，详见 [android/LICENSE.upstream](android/LICENSE.upstream)）。
- 本项目新增代码与适配改造遵循 **[PolyForm Noncommercial License 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0)**（详见 [LICENSE](LICENSE)）：禁止商用，二次分发或修改须保留原作者署名（`lztttt`）及仓库地址（<https://github.com/lztttt/BTBU-LVPN>）。
