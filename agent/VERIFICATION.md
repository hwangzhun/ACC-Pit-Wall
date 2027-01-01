# 窗口外框与圆角 · 2027-01-01

Desktop 3.0.0-beta.9 R7 · 内置 Agent 1.2.2 · 通信协议 2

- Windows x64 交叉编译、51 项前端单元测试和 7 组浏览器回归通过。窗口测试模拟 Tauri 最大化、还原及尺寸变化，检查普通模式内容边界和兼容模式的圆角、投影及最大化铺满状态。
- 兼容模式截图检查覆盖浅色 100% 和深色 150% 缩放。尚需在 Windows 上检查系统合成、原生投影、拖动缩放和贴靠。

---

# 车队角色名称 · 2027-01-01

Desktop 3.0.0-beta.9 R6 · 内置 Agent 1.2.2 · 通信协议 2

- 客户端将 owner、admin、viewer 分别显示为赛事总监、赛车工程师、数据工程师。角色标识和权限保持不变。
- 51 项前端单元测试、6 组模拟 Tauri 浏览器回归及 Windows x64 交叉编译通过。检查了中英文角色切换、设备授权选项、邀请范围、默认角色与赛车工程师授权确认。未在真实服务器更改授权。

---

# 旧版 Agent 通过 SSH 密钥升级 · 2027-01-01

Desktop 3.0.0-beta.9 R5 · 内置 Agent 1.2.2 · 通信协议 2

- Windows x64 客户端交叉编译、前端生产构建、51 项前端单元测试、8 项桌面 Rust 单元测试和 6 组浏览器回归通过。
- 本机隔离的 ssh-agent 加载了两把临时 Ed25519 密钥。真实 SSH/SFTP 回环测试验证选中第二把密钥后成功认证、未授权或已移除的密钥被拒绝、主机指纹不符时中止、不会自动回退到密码。另测首次部署和主动选择密码登录。
- 浏览器使用模拟 Tauri 接口，覆盖无密钥、单密钥、多密钥、取消、密钥模式不传密码以及 Agent 自升级不调用 SSH。PowerShell 模拟防火墙和 5 个迁移场景通过。
- 未连接实际服务器。Windows OpenSSH 密钥代理、服务切换和原设备重连仍需真机验收。

---

# 旧版 Agent 客户端迁移 · 2027-01-01

Desktop 3.0.0-beta.9 R4 · 内置 Agent 1.2.2 · 通信协议 2

- Windows x64 客户端交叉编译、前端生产构建、51 项前端单元测试及 7 项桌面 Rust 单元测试通过。中英文词典各 661 项，键名和占位符匹配。
- 6 组浏览器测试使用模拟 Tauri 接口。升级场景覆盖版本和所有者权限、停服检查、指纹变化、取消后清空密码、旧版升级后隐藏按钮和支持自升级时不请求 SSH。
- 首次部署和迁移分别通过本机 SSH/SFTP 回环测试。测试服务实际接收文件并核对内容，模拟 Windows 命令响应。迁移测试验证指纹不符时中止、证书摘要传递、上传后状态变化时取消及临时文件清理。
- PowerShell 模拟通过防火墙检查及证书不符、程序摘要不符、ACC 运行中、启动失败恢复和升级成功 5 个迁移场景。
- 未连接实际服务器。仍需在 Windows 真机核验旧版服务切换、权限、防火墙、原设备重连和后续更新。

---

# Agent 自升级与赛道容量 · 2027-01-01

Desktop 3.0.0-beta.9 R3 · 内置 Agent 1.2.2 · 通信协议 2

- 手册 IX.1 中 24 条 Private server slots 逐条一致。未列明的赛道不推测容量。
- 51 项前端测试、6 组模拟 Tauri 浏览器回归、15 项 Agent 单元测试及 3 项本地集成测试通过。PowerShell 模拟验证了防火墙规则和 5 个迁移场景。
- Linux 隔离副本使用临时测试密钥、模拟的 ACC 服务状态和 Linux 可执行文件，实际运行本机 HTTPS 配对、跨版本更新、启动失败恢复、版本重放拒绝及进程重启后重连。未连接用户服务器。
- Windows 仍需验收首次部署、旧服务迁移、Windows 防火墙、虚拟账户写入、WinSW 停启以及下一版更新。更新包内部签名与 Windows Authenticode 代码签名是两套独立机制。
- 发布时用独立保管的 Ed25519 私钥签署 Windows Agent，仓库只保存 update-public.pem。通过 PITWALL_SIGNING_KEY 指定密钥路径后运行 package-linux.sh，或对已编译的程序执行 sign-update.sh，再用 PITWALL_PREBUILT_AGENT=1 编译客户端。打包会复查签名和内嵌程序。普通开发构建不带更新签名。

---

# 升级 Agent 与统一确认弹窗 · 2027-01-01

Desktop 3.0.0-beta.9 R2 · 内置 Agent 1.2.1 · 通信协议 2

- 生产构建、Windows x64 交叉编译和 51 项前端单元测试通过。
- 6 组浏览器回归使用模拟 Tauri 和 Agent。覆盖版本比较、权限、连接变化、取消、升级后刷新、统一确认框、同一开始时间的 P/Q/R 和独立的强制进站与驾驶时长。
- PowerShell 7 使用临时文件及模拟服务，通过证书不符、文件校验失败、赛事运行中、启动失败回滚、正常更新共 5 种情形。未在 Windows 真机执行升级，未连接或修改实际服务器。

---

# 全局配置检查与双语界面 · 2027-01-01

Desktop 3.0.0-beta.9 · Agent 1.2.1 · 通信协议 2 · Windows x64 未签名测试版

- 依据随包 Server Admin Handbook 1.10.2 复核。车位、驾驶预算、混编车队等估算以提示展示。没有给独立 BoP 配重、环境温度或未知赛道容量增设硬上限。
- Ubuntu 环境通过生产前端构建、48 项 Vitest、12 项 Agent 单元测试及 Windows x64 交叉编译。涵盖字段与跨文件检查、UTF-16LE 导出、名单往返、部分配置读取、暂存前拒绝无效数据和成绩目录创建。
- 5 组 Chrome 测试使用模拟 Tauri 和 Agent 接口。另对 10 个导航页面进行中英文切换检查，两套词典各 662 项，键名及占位符一致。
- 未运行 Windows 原生程序、更新远端服务或使用真实 ACC 赛事验证。LFM 仅验证离线样例、界面和失败提示。

---

# 手动连接与服务器编辑 · 2027-01-01

Desktop 3.0.0-beta.8 · Agent 1.2.0 · 通信协议 2 · Windows x64 未签名测试版

生产前端构建、11 项 Vitest 和 Windows x64 交叉编译通过。三组 Chrome 测试使用生产前端和模拟 Tauri 接口，覆盖手动连接、服务器编辑、切换服务器、断开后状态显示、重连、首次配对和部署操作。Windows 客户端与真实 Agent 的连接仍需实机验收。

---

# 共享邀请验证 · 2027-01-01

Desktop 3.0.0-beta.7 · Agent 1.2.0 · 通信协议 2

- Ubuntu 本机通过 Agent 11 项单元和 3 项独立进程集成测试。覆盖新旧配对、重启后重新复制、权限限制、暂停恢复、更换、过期、并发限次、关联设备撤销和重置。
- 生产前端构建、10 项 Vitest、Linux Tauri 编译检查和 Windows x64 交叉编译通过。三组 Chrome 测试使用模拟 Tauri 接口，验证默认邀请、复制、暂停、粘贴自动填写以及原有部署和管理操作。
- PowerShell 7 运行 tests/firewall.ps1，模拟验证默认端口和自定义端口允许任意来源、手动限制来源、重试保留限制及卸载清理。Chrome 模拟部署确认窗口核对了 9843 和 9876 两个端口。Windows 实际服务升级、防火墙、凭据管理器和异地配对仍需实机验收。

---

# 验证记录 · 2026-12-31

Desktop 3.0.0-beta.6 · Agent 1.1.1 · 协议 2 · Windows x64 未签名测试版

## 已执行

在 Ubuntu 开发环境完成生产前端构建和 Windows GNU x64 交叉编译。下表 29 项自动化测试全部通过。beta.6 的测试环境为 Linux，本轮未登录重装后的 Windows 服务器。下方实机数据来自此前的 beta.4 验收。

| 测试 | 通过 | 范围 |
|---|---:|---|
| Agent 单元 | 11 | 重启期间撤销授权、跨账户进程识别、配置切换、连续部署回退、中断恢复、文件编码、链接检查、包校验、日志游标、停服告警、模拟服务及端口表 |
| Agent 独立进程集成 | 2 | 临时数据库迁移与任务核对，真实本机 HTTPS/WSS、证书、配对、三客户端、权限、在线降权与撤销、任务 ID、取消保留、断点续传、损坏重传、成绩和重启后查询 |
| Vitest | 8 | 部署阶段提示、 配置差异、任务保护与错误重试分类 |
| Tauri Rust | 6 | 错误字段白名单与长度限制、 目录校验、SSH 参数封装、临时目录约束、内置 WinSW 摘要和预设回归 |
| SSH 到 HTTPS 集成 | 1 | 单独启动临时 SSH、SFTP 服务及本机 Agent。验证主机指纹不匹配时未认证、上传文件逐字节一致、临时目录清理命令、复用流程和自动配对。Windows 命令返回值使用模拟数据 |
| Python | 1 | 模拟本机 UDP 广播对端 |

### beta.6 桌面端检查

Chrome 加载生产构建，使用模拟 Tauri 通道完成以下三组测试。Windows 桌面 UI 和系统凭据管理器未在本轮实机复测。

- setup.cjs 验证首次部署、端口冲突、指纹取消和变化拦截、安装进度、自动连接、重新打开直连和一次性配对。检查本地存储不包含输入的密码和配对信息。
- desktop.cjs 验证回执丢失、按原 ID 重试、切换页面、意外停服、刷新核对任务、版本冲突、手动断开、网络重试及授权失效停止重试。核对无旧版 SSH 入口或档案查询。
- dashboard.cjs 验证赛事配置预览、取消、暂存、确认期间版本变化拦截、日志、三种角色切换、成绩下载请求、服务器切换、英文浅色与不同窗口宽度。

### beta.5 历史检查

- PowerShell 7 模拟未注册的 ACC 服务封装程序，验证两份文件匹配时继续注册，配置变更后拒绝且不改写原文件。
- 模拟注册失败，检查错误阶段、脚本名、行号及退出码，确认异常原文不转发到界面。只读检查工具内的 PowerShell 命令通过语法解析。尚未在 Windows 上双击运行该工具。

- Chrome 在模拟 Tauri 通道下验证 SSH 首次部署表单、旧档案导入、取消、上传进度、自动连接 Agent、重开直连、不保存密码、指纹变化中止及手动配对入口。
- PowerShell 7 解析 Bootstrap.ps1。以临时目录和替代服务模拟首次部署、来源 IP、摘要错误、已有服务端口检测，使用随附 ACC 包验证提取和保留旧文件。

- Chrome 加载生产构建并模拟 Tauri 通道。验证重启回执丢失、同 ID 重试、切页、全局意外停服告警、页面刷新核对任务、手动断开、重连保留版本冲突、网络重试、401 停止重试与旧 SSH 入口。
- 上一轮相同协议的独立 PitWallSoak 使用 Linux 构建连接临时 Agent。60 秒收到 13 次推送，上一轮第二次 90 秒收到 19 次推送，两轮均无重连。另跑 26 秒主动中断，停止 Agent 约 3 秒后重新拉起，收到共 6 次推送并记录 2 次重连，长测工具按预期报告中断并返回非零。
- PowerShell 7 语法解析 Install.ps1、Soak.ps1，模拟 WinSW XML 读写。核对内置 WinSW 及 ACC 包摘要。
- 构建有 rustls ring 提供者弃用提示，以及旧 SSH 结构体和未使用依赖提示。保留当前依赖组合。Windows 桌面界面尚未在原生环境运行。

## beta.4 历史记录 · Windows Server 2025

在中文 Windows Server 2025 Datacenter x64 上，使用已验证主机密钥的 SSH 和 SFTP 上传构建产物，执行随包的 Bootstrap.ps1 和 Install.ps1。管理端从 Linux 运行项目的 Rust 客户端库和 PitWallSoak，使用 SSH 取回的证书直连公网 TCP 9843。未使用端口转发。服务端 Agent 文件与当时的 beta.4 桌面 EXE 中的内置文件逐字节一致。

| 检查项 | 结果 |
|---|---|
| Windows 服务 | 测试机原有一条失效的 ACC 服务记录。修复后确认两个服务使用各自的虚拟账户。测试中卸载并重新注册 Agent，原有数据库、证书及配对继续有效。另验证了复用运行中的服务。 |
| 防火墙和配对 | 新装核对入站规则允许所有来源 IP，仅适用于 ACCPitWallAgent.exe 和指定 TCP 端口。重试时确认已有规则保持不变。TLS 1.3 健康检查返回 200 和协议 2。未授权访问被拒绝，一次性配对码无法重用。 |
| ACC Server 控制 | 关闭大厅注册，使用 Monza 练习配置。完成启动、停止、重启、暂存、取消暂存、重启生效和恢复上一版。调整停服顺序后连续四次重启成功。外部停服触发告警，恢复启动后告警清除，正常停止没有误报。 |
| 进程核对 | 跨虚拟账户时无法读取完整可执行路径，状态返回 pathVerified=false。通过已核对服务路径的 WinSW 父进程、子进程名和 PID 比对 TCP 9232 与 UDP 9231。另用管理员会话独立核对进程路径及端口归属。 |
| 数据 | 同一任务 ID 重试返回原结果，内容冲突和过期配置版本被拒。实际完成 ACC 包分片上传。下载 13 份空场练习结果并逐份核对服务器端 SHA-256，均相符。 |
| 授权 | 只读设备无法读取配置、日志、审计或执行停服。在线授权为 admin 后可读日志，降权后日志清空。在重启任务执行期间成功撤销设备。HTTPS 返回 401，WSS 客户端识别为授权失效。 |
| 公网短测 | 本轮两次中间构建各测 100 秒，各收到 21 次推送。最终构建测 60 秒收到 13 次推送，已测往返时间 33–53 毫秒。三次均无重连。 |
| 主动中断 | 最终版另测 29 秒，约第 5 秒停止 Agent，停服 3 秒后启动。客户端记录 2 次重连，第 13 秒恢复推送，全程 6 次采样。工具按连续在线标准报告中断，符合本项预期。 |

实测后已停止 ACC，撤销本轮设备并确认设备列表为空，移除测试配置、成绩、上传缓存及部署临时目录。保留 Agent、ACC Server、证书、数据库和审计记录。

## 仍需验收

Windows 原生桌面界面和凭据管理器、从桌面界面完整操作全新服务器、真实玩家加入和大厅注册、多人比赛成绩、物理网络断开、双机并发编辑与 24 小时稳定性仍待验证。主动重启服务仅验证服务中断后的恢复。上述短测不能推断全天可用性。

## Windows 24 小时测试

先配对正式 owner，再生成临时测试设备。保持桌面程序在线，将桌面包中的 Soak.ps1 复制到服务器可信目录后，在该目录用 PowerShell 运行本机进程和端口采样。默认监听必须能通过 127.0.0.1 访问。自定义监听地址时请按实际地址调整测试。

~~~powershell
.\Soak.ps1 -Hours 24 -Port 9843 -Log .\Agent-health.csv
~~~

将桌面包内的 PitWallSoak.exe 复制到服务器可信目录。在该目录用管理员 cmd.exe 运行下方命令。每次使用新的输出文件名，避免覆盖既有记录。配对信息通过管道传递。记录屏幕上的临时设备 ID，结束或异常退出后由 owner 撤销。

~~~bat
"%ProgramFiles%\ACCPitWallAgent\ACCPitWallAgent.exe" pair "%ProgramData%\ACCPitWallAgent" | PitWallSoak.exe 127.0.0.1 9843 86400 > Agent-WSS.csv
~~~

本机回环仅检查服务器及通信程序。做跨机验收时，在管理电脑运行 PitWallSoak.exe，传入实际主机、端口和 86400 秒，通过受保护的标准输入传递新的配对信息。测试期另查实际客户端状态。检查两个 CSV 的采样间隔、重连、内存趋势和服务状态。稳定期工具以至少 17280 个样本、零重连为通过条件。主动断网及 Agent 重启需另跑，预期报告中断，检查是否恢复推送和任务结果且未重复执行。

## 开发环境复测

从根目录使用 PowerShell 运行 agent/tests/wrapper.ps1，检查服务描述、停止顺序及重复注册保护。另运行 npm test、npm run build 和 cargo test --locked --manifest-path src-tauri/Cargo.toml。在 agent 目录运行 cargo test --locked --workspace 与 python3 -B -m unittest test_broadcast。浏览器复测使用 Playwright、Chrome 和根目录启动的 Vite preview，地址为 127.0.0.1:4971，然后分别执行 node agent/tests/setup.cjs、node agent/tests/desktop.cjs 和 node agent/tests/dashboard.cjs。可用 PITWALL_CHROME 指定浏览器。Linux 交叉打包脚本为 agent/package-linux.sh。SSH 集成测试需要 Paramiko、Linux Agent 调试构建和 Windows Agent 发布构建，执行 python3 -B agent/tests/ssh_loopback.py。

## English summary

All 29 automated checks in the table passed on Linux. The new recovery steps have not been validated on the reinstalled server. Chrome ran with simulated Tauri IPC. During the earlier beta.4 tests on Windows Server 2025, SSH and SFTP delivered the actual scripts and binaries. Tests covered service registration and recovery, firewall scope, direct HTTPS/WSS, role changes and revocation during restart, ACC lifecycle and configuration, and 13 empty practice result files. The final 60-second public network run received 13 samples without reconnects. An intentional service interruption recovered after two reconnects. Native Windows desktop UI and credential storage, player participation, lobby registration and 24-hour operation still require validation.

Pair the permanent owner first. Run the PowerShell sampler and the cmd.exe pipeline above in separate windows. Keep the desktop connected. Use an additional remote client to test the actual network path. Revoke the temporary test device afterward. Review both CSV files and run disruptive recovery tests separately.
