# ACC Pit Wall · Windows x64

Desktop 3.0.1 · 内置 Agent 1.2.2 · 通信协议 2

## 第一次部署

只需下载桌面客户端。首次由客户端通过 SSH 和 SFTP 部署服务，随后通过 HTTPS/WSS 管理。服务器上会运行 Windows 服务，无需预先安装 Agent 或复制配对码。

1. 在管理电脑上运行 ACC Pitwall 安装程序，按向导完成安装。需要 Microsoft Edge WebView2 运行时。
2. 请在 Windows 服务器上启用 OpenSSH（含 SFTP），确保管理员账号可以用密码登录。安装新 Agent 时，ACC Pitwall 会检查 Visual C++ x64 运行库，必要时使用随附的安装包静默安装。如果提示需要重启，请在方便时重启服务器，再次部署。已有专服请先备份文件，等比赛结束后停服。
3. 打开「部署 → 添加服务器」。在「首次部署」中填写服务器地址、SSH 用户名和密码、SSH 端口（默认 22）、Agent 端口和 ACC Server 目录（默认 C:\ACC_Server）。已有 Agent 且拿到配对信息时，选「已有配对码」，填写地址和 Agent 端口，粘贴完整配对信息后点击「验证并配对」。此方式无需 SSH。
4. 首次部署时点击「部署并配对」。通过服务器管理员或可信控制台核对窗口内的 SSH 主机 SHA-256 指纹，确认地址、目录和端口。只有指纹复核通过后才会发送密码。此次输入的 SSH 密码不写入配置。旧版 SSH 档案可能另存有明文密码。
5. 客户端上传并校验服务组件和指定 ACC 压缩包。仅在缺失时提取 accServer.exe。不会自动部署本地赛事配置、替换已有 ACC Server 或启动比赛。安装后自动取回一次性配对信息，关闭这次 SSH 连接，验证 Agent 证书并配对。后续登录使用 Windows 凭据管理器中的设备凭据。
6. 配对后点击「连接」。新服请设置赛段、部署配置并启动。已有服优先读取当前配置。重新打开客户端时保留上次选择，不会自动连接。切换服务器或修改地址、端口后也需手动连接。桌面端不再提供旧版 SSH 直连管理，也不再读取、写入或清理以前保存的 SSH 档案。

## 分享给其他人

1. 赛事总监打开「部署 → 设备与审计 → 共享邀请」，点击「新建邀请」，填写名称，选择角色、有效期和次数。默认角色为数据工程师，永久有效且不限次数。数据工程师可以查看状态和下载成绩，赛车工程师还可以查看日志、部署配置及启停 ACC Server。邀请不能授予赛事总监权限。
2. 点击「创建邀请」，再点「复制邀请」。以后随时可以重新复制。邀请包含地址、端口、证书和邀请码，请私发。持有者可转发并重复配对，建议为每位赛车工程师单独创建邀请并限制使用次数。
3. 对方打开「部署 → 添加服务器 → 已有配对码」，粘贴邀请，核对地址和端口，选填设备名称，再点「验证并配对」。若赛事总监使用内网地址，请改成对方可达的地址。
4. 暂停、过期、用完次数或撤销邀请都会阻止新配对。更换邀请码后重新复制，原码失效，用量和期限不变。这些操作都保留已配对设备。可单独撤销设备，或选择「连同设备撤销」移除通过该邀请配对的设备，赛事总监的设备除外。设备名由对方填写，核对时以设备 ID 为准。

### 在部署页升级 Agent

手动连接后，客户端用服务器报告的 Agent 版本与本机内置版本比较。只有服务器较旧且当前设备是赛事总监时才显示「升级 Agent」。相同版本、较新版本、版本未知或未连接时隐藏。版本检查不访问外部下载站。

1. 等赛事及管理任务结束，停止 ACC Server，保持 Agent 在线。
2. 如果服务支持自升级，点击「升级 Agent」，核对服务器名和目标版本后点击「开始升级」。客户端使用已有的 HTTPS 配对连接，无需输入 SSH 信息。
3. 服务器核验赛事总监权限、签名、版本和任务状态。切换前备份数据库和配对数据。新程序启动失败时会尝试恢复，原有 ACC 赛事配置不变。客户端重连核对版本后才报告成功。
4. 无法确认结果时请重新连接并检查版本。服务仍使用原虚拟账户。启动器保留在 %ProgramFiles%\ACCPitWallAgent，工作进程、已签名的更新包和最近一次数据备份位于 %ProgramData%\ACCPitWallAgent\runtime。备份包含敏感信息，请保护访问权限。

### 旧版首次迁移

Agent 1.2.0 和 1.2.1 尚无自升级接口。已配对的赛事总监可直接在桌面端完成一次性升级。服务器需要启用 OpenSSH 和 SFTP，并允许管理员登录。

1. 打开「部署」，连接原服务器。等赛事和管理任务结束后停止 ACC Server，保持 Agent 在线。
2. 点击「升级 Agent」，确认 Windows 管理员账号及 SSH 端口。客户端默认使用本机 ssh-agent 已加载的密钥。只有一把时自动选中，多把时请按公钥指纹选择服务器已授权的那把。点击「核对并升级」，通过可信渠道核对服务器主机指纹，再点击「开始升级」。
3. 客户端上传内置程序和脚本，复查赛事状态并核对配对证书。服务器备份数据、替换程序并重启 Agent。启动失败时会尝试恢复。
4. 客户端通过原配对连接确认版本为 1.2.2 且已支持自升级。后续更新直接通过 Agent 完成，无需 SSH。自升级失败时不会自动改用 SSH。

使用密钥时无需输入 SSH 密码。客户端只列出公钥指纹，私钥由本机 ssh-agent 管理。如果找不到密钥，可在本机加载已授权的密钥后点击「刷新密钥」。密钥登录失败会停止操作。旧版客户端未保存首次部署密码，只有密码登录可用时，可主动选择「仅本次使用密码」。

若服务器无法使用 SSH，随包提供的 `PitWall-Agent-1.2.2-Win64-Migration.zip` 可作备用。在相同停服条件下，在服务器本机解压并以管理员身份运行 `Migrate-Agent.cmd`。两种方式任选其一。

迁移适用于项目安装的标准 Windows 虚拟账户服务。脚本会保留配对和配置，只调整已有 Pit Wall 防火墙规则中的程序路径，保留端口和来源范围。如果本机有自定义防火墙规则，请核对新工作进程的路径。原程序备份在 %ProgramFiles%\ACCPitWallAgent\Agent-<批次>.bak，数据备份在 %ProgramData%\ACCPitWallAgent\upgrade-<批次>。

### 让其他电脑能连上

新装时，Windows 防火墙默认允许所有来源 IP 连接 ACCPitWallAgent.exe 的指定 TCP 端口。规则持续生效，卸载 Agent 时移除。Windows 防火墙保持开启，SSH 和游戏端口规则不变。任何网络可达的主机都能尝试连接，管理操作仍需有效设备凭据。撤销邀请不会关闭端口。

复用已有服务或重试安装不会扩大已有入站规则。旧服务器如仍限制来源，可由管理员核对 Windows 防火墙中的 Pit Wall Agent 入站规则（ACCPitWallAgent-In），按需把远程 IP 范围改为任意地址。手动新装可通过 Install.ps1 的 `-RemoteAddress` 参数指定受信任的 IP 或网段。

## 日常管理

- 「服务器连接」显示已选服务器、Agent 版本和当前设备权限。展开「连接详情」可核对证书指纹和设备 ID。
- 在「ACC Server 控制」启动、重启或停止 ACC Server。赛事总监停服后可更新 ACC Server 程序。端口就绪仅表示本机检查通过，大厅状态需要另行核实。
- 「赛事配置」可读取服务器配置或提交本地配置。确认窗可核对赛道、天气、赛段和规则。运行中显示「暂存配置」，停服后显示「部署配置」。
- 在下方切换服务器日志、成绩下载和设备与审计。数据工程师可查看状态和下载成绩。

## 重装系统后或上次部署未完成时

1. 保留 ACC 和 Agent 目录。将客户端安装目录中的 `agent/Check-PitWall.cmd` 复制到目标 Windows 服务器，通过可信控制台双击。脚本显示本机 SSH 公钥指纹、服务状态、默认端口和文件检查结果，不需要输入密码，不安装软件。使用非默认目录或端口时，需按实际配置另行核对。
2. 对照客户端提示中的算法及指纹。重装系统可能改变主机密钥。无法确认服务器身份时请停止登录。如果收到主机指纹已变化的提示，请先保留旧记录并独立核实新主机。
3. 核实后沿用原 ACC 目录和端口。若只留下未注册的 ACC 封装程序和 XML，安装器仅在两份文件与本版本预期完全匹配时重试注册。如遇未知文件则停止。客户端不会自动删除已有赛事配置。
4. 如果失败，请展开「技术信息」，记录错误码、脚本行号及可用的系统错误号。无需发送密码、私钥、数据库或配对信息。

## 网络与服务

- 云安全组、路由器、VPN 和其他防火墙需允许管理电脑访问 Agent TCP 端口。安装程序只配置本机 Windows 防火墙。
- 仅支持一台主机一个 ACC 实例。请使用不含链接、无其他用户共享写入的专用目录。保留 .pitwall-* 目录和文件。新建的 ACCPitWallAgent 自动启动，ACCPitWallServer 手动启动。两者使用不同的虚拟服务账户。兼容的旧 ACC 服务保留原有账户。
- SSH 步骤结束后如果配对失败，请检查 Agent 端口和服务日志。可在原地址、目录和端口重新执行部署，客户端会核对并复用匹配的运行中 Agent。已配对的电脑直接选择已有记录，重复配对将创建新设备。重新生成一次性配对码仅会使前一个未用的一次性码失效，共享邀请不受影响。
- 使用协议 2 的设备可直接更换桌面客户端并使用原档案。更早的协议 1 不兼容。需在维护期备份 ACC 和受保护的 %ProgramData%\ACCPitWallAgent 目录、先移除旧 Agent 服务，然后再通过 SSH 部署。原数据库中的旧设备迁移后为数据工程师，由系统管理员在服务器上重新指定赛事总监（`owner`）。
- 运行中或版本不匹配的未知服务不会被自动替换。SSH 中断时服务器可能留有 %ProgramFiles%\PitWall-Setup-* 临时目录，先确认没有部署正在进行，再检查残留。

### 从中断的部署中恢复

如果上次部署中断，先确认 ACC 和 Agent 已停止，再按原目录和端口使用新版执行 SSH 部署。客户端会核对服务路径、封装程序和已有配置，尝试修复可识别的残留服务。只有目录为空且服务记录符合预期时，才会重建缺失的 ACC 封装程序。遇到未知版本或路径冲突时，请先核对服务信息并保留原文件。复用正在运行的 Agent 只进行配对，不更新二进制或扩大已有防火墙规则。

## 权限和管理命令

空设备库的第一台设备为赛事总监。后续使用一次性配对码的新设备默认为数据工程师，通过邀请配对的设备使用邀请指定的角色。

| 角色 | 命令行参数 | 权限 |
| --- | --- | --- |
| 数据工程师 | `viewer` | 查看服务器状态和下载成绩 |
| 赛车工程师 | `admin` | 包含数据工程师权限，还可查看日志、管理赛事配置和启停 ACC Server |
| 赛事总监 | `owner` | 全部权限，包括更新 ACC Server 和 Agent、管理邀请与设备以及查看授权记录 |

降权和撤销会在下一次推送时重新检查，已开始的任务可能继续执行。

以下命令在管理员 PowerShell 中按需单独执行。将占位符换为实际值。

~~~powershell
$exe = "$env:ProgramFiles\ACCPitWallAgent\ACCPitWallAgent.exe"
$data = "$env:ProgramData\ACCPitWallAgent"
& $exe list $data
& $exe role $data '<trusted-device-id>' owner
& $exe role $data '<operator-id>' admin
& $exe revoke $data '<retired-device-id>'
~~~

客户端「连接详情 → 移除本机配对」仅清除本机凭据。服务端需由赛事总监或使用上面的 revoke 另行撤销。设备授权已失效且有未决任务时，请先记录任务 ID，核对服务器结果。其他管理电脑也可以使用「已有配对码」，由管理员在可信终端运行 `& $exe pair $data` 获取一次性配对信息。通过可信渠道传递，5 分钟内有效。不要在日志、群组或工单里粘贴凭据。

如需卸载自动部署的 Agent，先核对没有执行中任务，再在服务器管理员 PowerShell 运行以下命令。只移除 Agent 服务和它的入站规则，保留设备信任、ACC 服务及文件。

~~~powershell
Stop-Service ACCPitWallAgent
& "$env:ProgramFiles\ACCPitWallAgent\PitWallService.exe" uninstall
Remove-NetFirewallRule -Name ACCPitWallAgent-In
~~~

## 部署和排障

- SSH 首次部署已包含 ACC Server。后续更新 ACC Server 需由赛事总监在停服后操作。仅接受本项目指定摘要的 acc-server.zip，只替换 accServer.exe。暂不支持外部 centralEntryListPath。
- 运行中只暂存，下次通过 Agent 启动或重启时应用。配置版本同时覆盖当前和暂存内容。冲突时优先重新读取当前配置，留意已有暂存。停止后可取消暂存或恢复上一版。若启动失败且已恢复旧配置，核实状态后手动启动。
- Agent 每 5 秒共享采样，15 秒未收到状态时客户端尝试重连。切换页面保持连接。证书、凭据、权限或协议错误需人工处理。日志在 `%ProgramFiles%\ACCPitWallAgent\logs`。界面显示日志尾部，未决任务会自动核对。请独立验证大厅注册与玩家能否加入。
- 响应丢失会先查询原任务。服务器查无记录时，可按原 ID 重试相同内容。结果不确定时，先按任务 ID 检查服务、配置和记录，再使用「已人工核对」。不要为绕过保护而清空客户端数据。安装包续传会核对已有前缀。
- 启用 dumpLeaderboards 后，等待赛段结束、文件稳定至少 2 秒及下一次推送。客户端下载不覆盖同名文件。

## English quick start

After connecting, Race Directors see **Upgrade Agent** only when the server runs an older version than the one bundled with this desktop. Stop ACC Server and wait for tasks to finish. Leave the Agent running. For Agent 1.2.2 and later, confirm the update over the paired HTTPS connection. The server checks the signature, backs up its data and restarts the worker. The desktop verifies the new version. For paired older releases such as 1.2.0 and 1.2.1, choose **Upgrade Agent**, check the Windows administrator account and SSH port, and select an authorized key from the local ssh-agent. A single key is selected automatically. Choose **Refresh keys** after loading a key. Only public fingerprints are shown. Key sign-in needs no SSH password and never falls back automatically. For password-only servers, select **Use a password this time**. Select **Review upgrade**. Verify the SSH host key through a trusted channel before selecting **Start upgrade**. The desktop uses SSH and SFTP once and does not save the password. It checks that the paired Agent reports 1.2.2 and supports self-update. Future upgrades use the paired connection with no automatic SSH fallback. If SSH is unavailable, the bundled migration ZIP is an alternative. Extract it on the server and run Migrate-Agent.cmd as administrator. This preserves pairing and changes the application path in the existing Pit Wall firewall rules. If startup fails it attempts to restore the backup. If verification is inconclusive, reconnect and check the version before retrying.

Run the desktop installer on a Windows PC with WebView2 Runtime. Enable OpenSSH with SFTP on the Windows server and allow password sign-in for an administrator. When installing a new Agent, ACC Pitwall checks the Visual C++ x64 runtime and silently installs the bundled copy if needed. If prompted, restart the server when convenient and retry deployment. Back up existing server files and stop ACC Server after the event before deploying.

Choose Deploy → Add server → First deployment. Enter the host, SSH credentials, SSH port (22), Agent port and a dedicated ACC directory. Select Deploy and pair and verify the SSH host key against a trusted source before approving.

Already paired PCs can select a saved server. For another PC, choose **Use a pairing code** and paste an invitation. Race Directors can create and copy invitations under Devices and audit on Agent 1.2.2. Invitations default to the Data Engineer role with unlimited pairings and no expiry. Revoking an invitation leaves existing devices connected unless you also revoke devices. The app no longer accesses legacy SSH profiles.

The app transfers the embedded Agent, WinSW, scripts and approved ACC package. It preserves existing server binaries and settings. It obtains the pairing bundle, closes the temporary SSH session and pairs over HTTPS. This setup does not save the SSH password. Future sessions use Agent directly. Pull existing settings first or deploy a new event configuration and start the server.

New Windows installations allow all source IPs only on the configured Agent TCP port for ACCPitWallAgent.exe. Management requires device credentials. Setup preserves existing rules. For a restricted manual installation, specify `-RemoteAddress` when running Install.ps1. Verify the Agent port is reachable through external firewalls, NAT or VPN. Repeating setup can reuse a matching running service. Each new pairing creates another device. Use the saved profile on an already paired PC. Existing protocol 2 profiles remain compatible.

The first device in an empty database is the Race Director (`owner`). Data Engineers (`viewer`) can view server status and download results. Race Engineers (`admin`) can also read logs, deploy settings and control ACC Server. Race Directors have full access, including upgrades, invitations, device roles and access history. Removing a profile only clears local credentials.
