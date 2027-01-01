# 验证记录 · 2027-01-01

## Desktop 3.1.0-beta.7 · Agent 1.3.0

- 用户在 Windows 云服使用独立天气工具看到数据。旧大屏仍延迟约 4 分半。该独立程序没有连接 Agent。
- 在 Ubuntu 隔离网络、Wine 10 下运行本包 Windows Agent 的 console-host 和版本 256 官方空服副本。启动后 110 毫秒记录到版本和赛道，162 毫秒记录到排位赛等待阶段，发现 TCP 及 UDP 监听提示。官方副本摘要与原文件一致。
- 在同一环境用 UCRT 模拟三段和完圈，计划 600、1200、1800、2400 毫秒，控制台文件记录为 622、1231、1841、2451 毫秒。另一次连续写入 1500 条编号事件，检查顺序、数量和随后三段及完圈。上述数值仅为本地采集实验。
- Rust 回放 47 个空服天气包、128 种可选时间项组合和截断数据，实测本地 UDP 绑定冲突、恢复和过期。用车手样例检查控制台优先、迟到日志、去重、PID 隔离和日志回退。
- Ubuntu 上通过 25 项 Agent 单元测试、2 项进程测试、7 项桌面 Rust 测试、12 项前端单元测试、5 组浏览器模拟和 SSH/SFTP/HTTPS 回环。PowerShell 7 使用临时文件及模拟服务测试 WinSW 配置、升级及回滚、只读诊断脚本。
- 尚未在原生 Windows 服务会话执行升级或启停专服，也未实测真人驾驶时的分段、完圈和天气到大屏的端到端延迟。控制台或服务异常时，先核对大屏页脚和 Watch-Live-Timing.cmd 的三路输出。

## Desktop 3.1.0-beta.6 · Agent 1.2.2

- Windows 单车排位赛的两次脱敏检查显示服务输出中 S2 先于主日志可见。01:07:37 两份日志各有一次 lap closed 和一次 New laptime，对应同一圈。三段 38.280、42.320、40.092 合计 2:00.692。检查样本未包含 1:58 或可识别的实况天气。
- 本地逐步回放加入、跨日志分段、缺少末尾换行、双重完圈和迟到副本，检查累计过线时刻不计入分段。用合成的 240 秒迟到样本检查赛段起止时间和大屏提示。空标记圈只显示参考值，未标为官方有效圈。
- Ubuntu 通过 21 项 Agent 单元测试、2 项进程集成测试、7 项桌面 Rust 测试、12 项前端单元测试和 timing、upgrade、dashboard、setup、desktop 五组浏览器测试。单独执行本地 SSH、SFTP、HTTPS 回环，验证升级确认及权限不符时中止。PowerShell 7 通过两个计时诊断脚本的解析测试、SSH 诊断、WinSW 配置和模拟升级回滚测试。
- 允许已识别的 1.2.0 和 1.2.1 升级至 1.2.2。已交叉构建 Windows x64。尚未在 Windows 实服验证本版升级、日志落盘延迟、时钟误差或多人赛事，不能保证每个分段实时可见。

## Desktop 3.1.0-beta.5 · Agent 1.2.1

- 第一阶段支持已配对的 1.2.0 升级到 1.2.1。仅更新程序，原管理设备须通过相同证书、设备令牌和角色的验证。空服务器仍使用首次部署。
- Ubuntu 本地通过 12 项前端单元测试、7 项桌面 Rust 测试、17 项 Agent 单元测试、2 项进程集成测试。生产前端配合模拟 Tauri 通道通过 setup、desktop、dashboard、timing 和 upgrade 五组浏览器测试，覆盖停服条件、角色、取消清空密码、指纹冲突、回滚提示和原档案重连。
- ssh_loopback.py 使用本机真实 SSH、SFTP、HTTPS 和已配对设备，校验上传内容、证书摘要、升级确认、权限变化时拒绝确认和设备列表不变。Windows 命令、旧版本号、服务状态及权限变化由测试模拟。
- PowerShell 7 通过 wrapper.ps1 和 upgrade.ps1。使用 WinSW 文件、测试 XML 和临时程序文件核对路径、证书、端口与替换逻辑。模拟服务通过成功确认、预检拒绝、ACC 抢先启动、新版启动失败、拒绝确认、回滚标记写入失败、确认超时、重启恢复及无法恢复时保留备份共九个场景。
- 尚未在 Windows 实机运行任务计划程序、服务控制和凭据管理器的完整升级流程。实测请核对升级前后的版本、设备 ID、证书、角色与 ACC 配置，再测试赛事计时刷新。真实多人赛事日志仍需实服确认。

## Desktop 3.1.0-beta.4 · Agent 1.2.1

- 使用模拟日志复现主日志只有车辆加入而服务输出有分段和完圈时旧版漏读的问题。覆盖副日志中的新数据、延迟重复圈、切换赛段、无效圈、无关聊天和未知车辆。大屏模拟 IPC 依次推送分段与完圈并核对赛事动态。未取得真实多人计时样本，仍需用 Check-Live-Timing.cmd 验证专服实际输出。
- 17 项 Agent 单元测试、2 项进程集成测试、12 项前端单元测试、6 项桌面 Rust 测试、独立 SSH 回环及 4 组浏览器测试通过。PowerShell 7 测试诊断脚本和 WinSW 配置。已核对 beta.1 至 beta.3 内置 Agent 的摘要。Windows 服务升级仍待实机测试。

## Desktop 3.1.0-beta.3 · Agent 1.2.0

- SSH 回环覆盖只允许公钥时不发送密码、密码被拒绝、登录后无管理员权限、含中文及首尾空格的测试密码、部署与配对成功。使用本地 SSH/SFTP 和 HTTPS，Windows 命令响应由测试程序模拟。
- 12 项前端单元测试、6 项桌面 Rust 测试及 setup、desktop、dashboard、timing 四组浏览器测试通过。模拟 Tauri 通道验证重新核实指纹时传入密码、失败后清空密码并保留旧指纹。PowerShell 7 使用模拟事件验证只读诊断脚本分类。尚未验证 Windows 实机部署成功。

## Desktop 3.1.0-beta.2 · Agent 1.2.0

- SSH 指纹变更后可通过可信控制台重新核对。生产前端配合模拟 Tauri 通道运行 setup.cjs，覆盖错误指纹、切换端口、切换配对方式、再次变更、取消、配对失败、只更新对应端口及保留原 Agent 档案。desktop.cjs、dashboard.cjs、timing.cjs 通过。
- 11 项前端单元测试和 6 项桌面 Rust 测试通过。另运行 ssh_loopback.py 验证 SSH 密钥不匹配时未认证、SFTP 上传和 HTTPS 配对。Windows 命令响应使用模拟数据。已在 Ubuntu 交叉编译 Windows x64，未连接实际重装的服务器。

## Desktop 3.1.0-beta.1 · Agent 1.2.0

- Ubuntu 交叉构建 Windows x64 测试程序。16 项 Agent 单元测试、2 项进程集成测试、11 项前端单元测试、6 项桌面 Rust 测试、1 项独立 SSH 回环测试及 1 项广播探测器测试通过。PowerShell 7 执行 wrapper.ps1 通过，未操作真实 Windows 服务。
- 在独立临时目录和断开外网的网络命名空间中，使用 Wine 10 运行官方 accServer.exe 副本。动态配置为 mount_panorama_2019，天气随机性 1。另一份为 spa，随机性 0，降雨配置 0.6。两次均确认版本 256、赛道和监听信息，未发现实时气象记录。tests/fixtures/empty-*.txt 仅保留两次实测的四行启动记录。
- 模拟 80 辆车每车 120 圈，覆盖圈数、换人、有效性、分段校验、重复时间戳、历史上限、分段切换、重名车号、日志截断和成绩匹配。独立 Agent 进程通过 HTTPS 读取合成 UTF-16 LE 赛后数据，验证只读设备可读、未配对被拒、结构化响应无 playerId。
- 使用生产前端和模拟 Tauri 通道运行 tests/timing.cjs、dashboard.cjs、desktop.cjs、setup.cjs。测试 20、40、60、80 辆车及 1080p、1440p、4K 分页、模拟天气曲线、计时过期、关注、成绩视图、旧版本和切服。使用 Vite preview 的 127.0.0.1:4971 与可用的 Playwright 和 Chrome。
- 仍需 Windows 实服检查。用至少两名车手跑完练习、排位和正赛，覆盖切线、无效圈、换人、退出重连、固定和动态天气。逐车核对实际日志与赛后 JSON，记录从服务器写入到显示的延迟。另需两小时连续运行测试、真实 Windows 服务升级与原生大屏验证。当前没有宣称完成这些验收。

## 先前版本记录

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
| 防火墙和配对 | 核对 Agent 的 Windows 入站规则只包含当前 SSH 来源地址。TLS 1.3 健康检查返回 200 和协议 2。未授权访问被拒绝，一次性配对码无法重用。 |
| 专服控制 | 关闭大厅注册，使用 Monza 练习配置。完成启动、停止、重启、暂存、取消暂存、重启生效和恢复上一版。调整停服顺序后连续四次重启成功。外部停服触发告警，恢复启动后告警清除，正常停止没有误报。 |
| 进程核对 | 跨虚拟账户时无法读取完整可执行路径，状态返回 pathVerified=false。通过已核对服务路径的 WinSW 父进程、子进程名和 PID 比对 TCP 9232 与 UDP 9231。另用管理员会话独立核对进程路径及端口归属。 |
| 数据 | 同一任务 ID 重试返回原结果，内容冲突和过期配置版本被拒。实际完成 ACC 包分片上传。下载 13 份空场练习结果并逐份核对服务器端 SHA-256，均相符。 |
| 授权 | 只读设备无法读取配置、日志、审计或执行停服。在线授权为 admin 后可读日志，降权后日志清空。在重启任务执行期间成功撤销设备。HTTPS 返回 401，WSS 客户端识别为授权失效。 |
| 公网短测 | 本轮两次中间构建各测 100 秒，各收到 21 次推送。最终构建测 60 秒收到 13 次推送，已测往返时间 33–53 毫秒。三次均无重连。 |
| 主动中断 | 最终版另测 29 秒，约第 5 秒停止 Agent，停服 3 秒后启动。客户端记录 2 次重连，第 13 秒恢复推送，全程 6 次采样。工具按连续在线标准报告中断，符合本项预期。 |

实测后已停止 ACC，撤销本轮设备并确认设备列表为空，移除测试配置、成绩、上传缓存及部署临时目录。保留 Agent、ACC 专服、证书、数据库和审计记录。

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
