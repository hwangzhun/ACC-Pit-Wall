# ACC Pit Wall · Windows x64

Desktop 3.0.0-beta.6 · 内置 Agent 1.1.1 · 通信协议 2

## 第一次部署

只需下载桌面客户端。首次由客户端通过 SSH 和 SFTP 部署服务，随后通过 HTTPS/WSS 管理。服务器上会运行 Windows 服务，无需预先安装 Agent 或复制配对码。

1. 在管理电脑完整解压客户端，保持 acc-pitwall.exe、WebView2Loader.dll 和 acc-server.zip 同目录。需要 Windows WebView2 Runtime。
2. 目标 Windows 服务器须已启用 OpenSSH、SFTP 和管理员密码登录。确认服务器已安装 ACC 所需的 Visual C++ x64 运行库。需要时可由管理员本机安装 acc-server.zip 内的 VC_redist.x64.exe。已有服先备份，等赛事结束后停服。
3. 打开「部署 → 添加服务器」。在「首次部署」中填写服务器地址、SSH 用户名和密码、SSH 端口（默认 22）、Agent 端口（默认 9843）和专服目录（默认 C:\ACC_Server）。已有 Agent 且拿到配对信息时，选「已有配对码」，填写地址和 Agent 端口，粘贴完整配对信息后点击「验证并配对」。此方式无需 SSH。
4. 首次部署时点击「部署并配对」。通过服务器管理员或可信控制台核对窗口内的 SSH 主机 SHA-256 指纹，确认地址、目录和端口。只有指纹复核通过后才会发送密码。此次输入的 SSH 密码不写入配置。旧版 SSH 档案可能另存有明文密码。
5. 客户端上传并校验服务组件和指定 ACC 压缩包。仅在缺失时提取 accServer.exe。不会自动部署本地赛事配置、替换已有专服或启动比赛。安装后自动取回一次性配对信息，关闭这次 SSH 连接，验证 Agent 证书并配对。后续登录使用 Windows 凭据管理器中的设备凭据。
6. 新服请设置赛段、部署配置并启动。已有服优先读取当前配置。下次打开客户端将直接连接选中的 Agent。桌面端不再提供旧版 SSH 直连管理，也不再读取、写入或清理以前保存的 SSH 档案。

## 日常管理

- 「服务器连接」显示已选服务器、Agent 版本和当前设备权限。展开「连接详情」可核对证书指纹和设备 ID。
- 在「专服控制」启动、重启或停止专服。所有者停服后可更新专服程序。端口就绪仅表示本机检查通过，大厅状态需要另行核实。
- 「赛事配置」可读取服务器配置或提交本地配置。确认窗可核对赛道、天气、赛段和规则。运行中显示「暂存配置」，停服后显示「部署配置」。
- 在下方切换近期任务、服务器日志、成绩下载和设备与审计。只读设备可查看状态和下载成绩。

## 重装系统后或上次部署未完成时

1. 保留 ACC 和 Agent 目录。将压缩包中的 Check-PitWall.cmd 复制到目标 Windows 服务器，通过可信控制台双击。脚本显示本机 SSH 公钥指纹、服务状态、默认端口和文件检查结果，不需要输入密码，不安装软件。使用非默认目录或端口时，需按实际配置另行核对。
2. 对照客户端提示中的算法及指纹。重装系统可能改变主机密钥。无法确认服务器身份时请停止登录。如果收到主机指纹已变化的提示，请先保留旧记录并独立核实新主机。
3. 核实后沿用原 ACC 目录和端口。若只留下未注册的 ACC 封装程序和 XML，安装器仅在两份文件与本版本预期完全匹配时重试注册。如遇未知文件则停止。客户端不会自动删除已有赛事配置。
4. 如果失败，请展开「技术信息」，记录错误码、脚本行号及可用的系统错误号。无需发送密码、私钥、数据库或配对信息。

## 网络与服务

- 新装默认仅为服务器看到的 SSH 来源 IP 添加 Agent 入站规则。云安全组、路由器、VPN 和其他防火墙需允许管理电脑直连同一主机的 Agent TCP 端口。SSH 跳板机或地址转换可能导致两个来源地址不同。迁移管理电脑后须单独核对放行范围。
- 仅支持一台主机一个 ACC 实例。请使用不含链接、无其他用户共享写入的专用目录。保留 .pitwall-* 目录和文件。新建的 ACCPitWallAgent 自动启动，ACCPitWallServer 手动启动。两者使用不同的虚拟服务账户。兼容的旧 ACC 服务保留原有账户。
- SSH 步骤结束后如果配对失败，请检查 Agent 端口和服务日志。可在原地址、目录和端口重新执行部署，客户端会核对并复用匹配的运行中 Agent。已配对的电脑直接选择已有记录，重复配对将创建新设备。再次生成配对信息会使前一个未用配对码失效。
- 已使用 beta.2 及 Agent 1.1.0 的设备可直接更换桌面客户端并使用原档案。更早的协议 1 不兼容。需在维护期备份 ACC 和受保护的 %ProgramData%\ACCPitWallAgent 目录、先移除旧 Agent 服务，然后再通过 SSH 部署。原数据库中的旧设备迁移后为只读，由管理员在服务器上重新指定 owner。
- 运行中或版本不匹配的未知服务不会被自动替换。SSH 中断时服务器可能留有 %ProgramFiles%\PitWall-Setup-* 临时目录，先确认没有部署正在进行，再检查残留。

### 从 beta.3 恢复

如果上次部署中断，先确认 ACC 和 Agent 已停止，再按原目录和端口使用新版执行 SSH 部署。客户端会核对服务路径、封装程序和已有配置，尝试修复可识别的残留服务。只有目录为空且服务记录符合预期时，才会重建缺失的 ACC 封装程序。遇到未知版本或路径冲突时，请先核对服务信息并保留原文件。复用正在运行的 Agent 只进行配对，不更新二进制或扩大已有防火墙规则。

## 权限和管理命令

空设备库的第一台设备为 owner，之后的新设备为 viewer。viewer 可查看状态和下载成绩，admin 另可管理配置、查看日志和控制专服，owner 另可安装专服、授权、撤销其他设备及查看授权审计。降权和撤销会在下一次推送时重新检查，已开始的任务可能继续执行。

以下命令在管理员 PowerShell 中按需单独执行。将占位符换为实际值。

~~~powershell
$exe = "$env:ProgramFiles\ACCPitWallAgent\ACCPitWallAgent.exe"
$data = "$env:ProgramData\ACCPitWallAgent"
& $exe list $data
& $exe role $data '<trusted-device-id>' owner
& $exe role $data '<operator-id>' admin
& $exe revoke $data '<retired-device-id>'
~~~

客户端「连接详情 → 移除本机配对」仅清除本机凭据。服务端需用 owner 或上面的 revoke 另行撤销。设备授权已失效且有未决任务时，请先记录任务 ID，核对服务器结果。其他管理电脑也可以使用「已有配对码」，由管理员在可信终端运行 `& $exe pair $data` 获取一次性配对信息。通过可信渠道传递，5 分钟内有效。不要在日志、群组或工单里粘贴凭据。

如需卸载自动部署的 Agent，先核对没有执行中任务，再在服务器管理员 PowerShell 运行以下命令。只移除 Agent 服务和它的入站规则，保留设备信任、ACC 服务及文件。

~~~powershell
Stop-Service ACCPitWallAgent
& "$env:ProgramFiles\ACCPitWallAgent\PitWallService.exe" uninstall
Remove-NetFirewallRule -Name ACCPitWallAgent-In
~~~

## 部署和排障

- SSH 首次部署已包含专服。后续更新专服需由 owner 在停服后操作。仅接受本项目指定摘要的 acc-server.zip，只替换 accServer.exe。暂不支持外部 centralEntryListPath。
- 运行中只暂存，下次通过 Agent 启动或重启时应用。配置版本同时覆盖当前和暂存内容。冲突时优先重新读取当前配置，留意已有暂存。停止后可取消暂存或恢复上一版。若启动失败且已恢复旧配置，核实状态后手动启动。
- Agent 每 5 秒共享采样，15 秒未收到状态时客户端尝试重连。切换页面保持连接。证书、凭据、权限或协议错误需人工处理。日志在 `%ProgramFiles%\ACCPitWallAgent\logs`。界面显示近期 12 个任务和日志尾部。请独立验证大厅注册与玩家能否加入。
- 响应丢失会先查询原任务。服务器查无记录时，可按原 ID 重试相同内容。结果不确定时，先按任务 ID 检查服务、配置和记录，再使用「已人工核对」。不要为绕过保护而清空客户端数据。安装包续传会核对已有前缀。
- 启用 dumpLeaderboards 后，等待赛段结束、文件稳定至少 2 秒及下一次推送。客户端下载不覆盖同名文件。
- 24 小时验证命令、测试范围及限制见 VERIFICATION.md。逐项修复见 BETA2-REVIEW.md。

## English quick start

Only the desktop ZIP is needed. Extract all files together on a Windows PC with WebView2 Runtime. The target Windows server needs OpenSSH, SFTP, password authentication for an administrator and the Visual C++ x64 runtime for ACC. Back up existing files and stop ACC before a fresh installation.

Choose Deploy → Add server → First deployment. Enter the host, SSH credentials, SSH port (22), Agent port (9843) and a dedicated ACC directory. Select Deploy and pair and verify the SSH host key against a trusted source before approving.

Already paired PCs can select a saved server. For another PC, choose **Use a pairing code** and enter the host, Agent port and a fresh pairing bundle. The app no longer accesses legacy SSH profiles.

The app transfers the embedded Agent, WinSW, scripts and approved ACC package. It preserves existing server binaries and settings. It obtains the pairing bundle, closes the temporary SSH session and pairs over HTTPS. This setup does not save the SSH password. Future sessions use Agent directly. Pull existing settings first or deploy a new event configuration and start the server.

A new Windows firewall rule permits the SSH source address only. Verify the Agent port is reachable through external firewalls, NAT or VPN. Repeating setup can reuse a matching running service. Each new pairing creates another device. Use the saved profile on an already paired PC. Existing beta.2 profiles remain compatible.

The first device in an empty database is owner. Other devices default to viewer. Owners can grant admin access, change roles and revoke devices. Removing a profile only clears local credentials. Check VERIFICATION.md for Windows acceptance steps and limitations.
