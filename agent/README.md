# ACC Pit Wall · Windows x64

Desktop 3.1.0-beta.7 · 内置 Agent 1.3.0 · 通信协议 2

## 第一次部署

只需下载桌面客户端。首次由客户端通过 SSH 和 SFTP 部署服务，随后通过 HTTPS/WSS 管理。服务器上会运行 Windows 服务，无需预先安装 Agent 或复制配对码。

1. 在管理电脑完整解压客户端，保持 acc-pitwall.exe、WebView2Loader.dll 和 acc-server.zip 同目录。需要 Windows WebView2 Runtime。
2. 目标 Windows 服务器须已启用 OpenSSH、SFTP 和管理员密码登录。确认服务器已安装 ACC 所需的 Visual C++ x64 运行库。需要时可由管理员本机安装 acc-server.zip 内的 VC_redist.x64.exe。已有服先备份，等赛事结束后停服。
3. 打开「部署 → 添加服务器」。在「首次部署」中填写服务器地址、SSH 用户名和密码、SSH 端口（默认 22）、Agent 端口（默认 9843）和专服目录（默认 C:\ACC_Server）。已有 Agent 且拿到配对信息时，选「已有配对码」，填写地址和 Agent 端口，粘贴完整配对信息后点击「验证并配对」。此方式无需 SSH。
4. 首次部署时点击「部署并配对」。通过服务器管理员或可信控制台核对窗口内的 SSH 主机 SHA-256 指纹，确认地址、目录和端口。只有指纹复核通过后才会发送密码。此次输入的 SSH 密码不写入配置。旧版 SSH 档案可能另存有明文密码。
5. 客户端上传并校验服务组件和指定 ACC 压缩包。仅在缺失时提取 accServer.exe。不会自动部署本地赛事配置、替换已有专服或启动比赛。安装后自动取回一次性配对信息，关闭这次 SSH 连接，验证 Agent 证书并配对。后续登录使用 Windows 凭据管理器中的设备凭据。
6. 新服请设置赛段、部署配置并启动。已有服优先读取当前配置。下次打开客户端将直接连接选中的 Agent。桌面端不再提供旧版 SSH 直连管理，也不再读取、写入或清理以前保存的 SSH 档案。

## 已配对服务器升级 Agent 1.2.0 / 1.2.1 / 1.2.2 → 1.3.0

1. 在原管理电脑打开新版客户端，进入「部署」，选择原来的服务器记录。确认显示 Agent 1.2.0、1.2.1 或 1.2.2、API 2 和所有者或管理员权限。「连接详情」可查看当前设备 ID 和证书指纹。
2. 等比赛结束，在「专服控制」停止 ACC，保留 Agent 在线。等其他管理任务完成，升级期间请其他管理员暂停操作。
3. 在「服务器连接」点击「升级 Agent」，核对 SSH 端口，输入 Windows 管理员账号和密码，点击「确认升级」。首次使用该地址和端口时，需从可信控制台核对 SSH 主机指纹。请保持客户端打开。升级需要服务器的 OpenSSH、SFTP 和 Windows 任务计划程序可用。
4. 重连后检查版本为 1.3.0，权限、设备 ID 和证书指纹与升级前一致。按需启动 ACC。无需重新添加服务器或申请配对码。已是 1.3.0 的服务器不显示升级按钮。

此入口只支持随 3.1.0-beta.1 至 beta.6 发布的已识别 1.2.0、1.2.1 和 1.2.2 程序，以及 Pit Wall 管理的标准专服服务。升级会备份并更新 Agent 可执行文件和 ACCServerService.xml，沿用原数据库、证书、设备授权、服务账户和 ACC 目录。SSH 密码只用于本次连接。升级不会启动比赛。已重置的空服务器直接按「第一次部署」安装 1.3.0。

- 新程序启动失败、原设备验证被拒绝或就绪后 60 秒内没有收到确认，服务器本地任务会尝试恢复旧程序和原专服启动配置并重启 Agent。恢复成功后检查版本是否与升级前一致。
- 如遇连接中断，先等待服务器完成操作，再重连核对版本和权限。未确认结果前不要重复升级。若提示自动回滚未完成，请保留 `%ProgramFiles%\PitWall-Setup-*` 下的 `previous.exe` 和 `previous.xml`，通过服务器控制台检查 `ACCPitWallAgent-Upgrade` 计划任务和 Agent 服务日志，勿删除原数据目录。

For a paired Agent 1.2.0, 1.2.1 or 1.2.2, open Deploy on the original owner or admin PC. Stop ACC and leave Agent online. Choose **Upgrade Agent**, enter the Windows SSH administrator credentials, then select **Confirm upgrade**. Keep the app open. After reconnecting, verify 1.3.0, the original device ID, certificate and role. If startup or verification fails, a local Windows task attempts to restore the original Agent and ACC launch XML. Check the version before retrying after a disconnect.

## 日常管理

- 「服务器连接」显示已选服务器、Agent 版本和当前设备权限。展开「连接详情」可核对证书指纹和设备 ID。
- 在「专服控制」启动、重启或停止专服。所有者停服后可更新专服程序。端口就绪仅表示本机检查通过，大厅状态需要另行核实。
- 「赛事配置」可读取服务器配置或提交本地配置。确认窗可核对赛道、天气、赛段和规则。运行中显示「暂存配置」，停服后显示「部署配置」。
- 在下方切换近期任务、服务器日志、成绩下载和设备与审计。只读设备可查看状态和下载成绩。

## 赛事监控

**首次测试**　在服务器上退出 Watch-ACC-Weather.exe，停止 ACC 并升级 Agent。若此前该工具能收到天气，保留原配置即可。需要新增时，在客户端网络配置填写「本机天气 UDP 端口」，例如 19732。留空沿用服务器已有值，填 0 关闭。部署配置后从 Pit Wall 启动 ACC，无需在防火墙开放该端口。

- 页脚「专服控制台」表示 Agent 正在读取本次启动的控制台记录。「日志回退」表示当前依赖文件，数据可能晚几分钟。升级后的首次启动、停止和重启请在测试服核对，升级验证本身不会开服。
- 天气栏显示「UDP 19732 · 实时」或实际端口。提示绑定失败时，先关闭独立天气工具。Agent 会重试绑定。五秒无有效包会隐藏实况，仍可查看配置。
- 如需对照延迟，在加入前运行本包的 Watch-Live-Timing.cmd。只分享相同车号和分段的脱敏打印时间，以及页脚来源。不要分享原始日志。

1. 连接 Agent 1.3.0 后打开「赛事监控」。不用运行观战客户端。部署页与计时页共用连接，切换服务器会清空上一台的记录。
2. 赛中按车号、车型或车手搜索。点击车辆看最近 20 圈、有效圈平均和分段，星标车辆在顶部保留。车号唯一时显示匹配的报名名单，当前驾驶人以正式数据为准。
3. 进入大屏用 F11，Esc 先关闭车辆详情，再退出大屏。可切换行高、自动翻页、天气和赛事动态。
4. 「服务器天气配置」只列预设参数。实况来自本机 UDP，已接入气温、路温、云量、降雨。路面湿度和实时官方排名暂缺。日志内容取决于专服版本，只有已识别的数据才会出现。问号表示圈速有效性未知。无明确有效圈时，以「参考最快」标出无标记圈中的最快记录。S1 至 S3 显示本圈已收到的分段，完圈后保留完整分段，直到收到下一圈的分段。
5. 保存赛后成绩需要 settings.json 中的 dumpLeaderboards 为 1，并确保专服账户可写入 results 目录。选择已生成的成绩文件可看最终排名、逐圈记录、处罚和车手统计。下载的原始 JSON 可能包含车手 ID，请妥善保管。
6. 只出现车辆加入时，在车手跑完出场圈和一个完整计时圈后，在 Windows 专服上运行 Check-Live-Timing.cmd。使用自定义目录时也可将脚本放在 accServer.exe 旁。脚本只读每份日志末尾最多 5000 行并列出计时样例。lap 表示完圈记录，split 与 sector 表示分段记录。计数可能包含较早赛段。请勿发送原始日志、账号、密码或配对码。

7. 「预计已用」和「预计剩余」使用专服启动时间与控制台采集时刻或主日志时间戳估算，缺少依据时显示横线。日志可能隔几分钟才写入。页脚延迟仅估算主日志最近一批带时间戳记录中的最后一条，达到 10 秒时显示。每条记录的延迟可能不同。
8. 排查延迟时，将 Watch-Live-Timing.cmd 复制到 accServer.exe 旁，启动专服后、加入游戏前双击。只读监看 .pitwall-console.log、主日志和服务输出的新记录，按 Ctrl+C 结束。对比过线时刻、脚本首次打印同一圈速的服务器本地时间和大屏更新时刻。主日志有时间戳且可读进程启动时间时，approxDelayMs 给出估算延迟。两份日志和 closed、lap 可以分别打印同一次完圈。脚本不会保存文件或连接网络。

## Live Timing

Connect to Agent 1.3.0 and open Live Timing. No spectator client is required. Close Watch-ACC-Weather.exe and start ACC from Pit Wall. Look for ACC console in the footer and UDP Live in the weather strip. Set serverDiagnosticsUdpPort to a free local port such as 19732 if needed. Do not expose this port publicly. Log writes can arrive in batches. Elapsed and remaining times use the server process start and the session tick when available. A question mark marks unverified laps. For a read-only arrival trace, run Watch-Live-Timing.cmd next to accServer.exe before joining. Press Ctrl+C to stop. Timing never substitutes configured weather or grid order for live measurements. Use F11 for the wall view and Esc to close details or leave fullscreen. Select a completed result for official order, laps, penalties and driver statistics. Keep original JSON downloads private. Older running Agents are preserved. See SDK.md for validation limits.

## 重装系统后或上次部署未完成时

1. 保留 ACC 和 Agent 目录。将压缩包中的 Check-PitWall.cmd 复制到目标 Windows 服务器，通过可信控制台双击。脚本显示本机 SSH 公钥指纹、服务状态、默认端口和文件检查结果，不需要输入密码，不安装软件。使用非默认目录或端口时，需按实际配置另行核对。
2. 在「部署 → 添加服务器 → 首次部署」中使用原地址和 SSH 端口。若提示「SSH 主机指纹已变化」，从服务器控制台的 SSH host fingerprints 中复制与「本次连接」一致的完整指纹，只粘贴 SHA256: 开头的部分，不含位数、注释和算法。不要从客户端警告里复制。没有匹配项或无法确认主机身份时，请取消验证并检查地址、端口和服务器密钥。
3. 重新输入 SSH 密码，核对 ACC 目录和端口，点击「重新验证并部署」并确认。配对成功后只更新该地址和 SSH 端口的指纹。原 Agent 档案仍然保留，可以给新连接起一个易区分的名称。如果只留下未注册的 ACC 封装程序和 XML，安装器仅在两份文件与本版本预期完全匹配时重试注册。如遇未知文件则停止。客户端不会自动删除已有赛事配置。
4. 如果失败，请展开「技术信息」，记录错误码、脚本行号及可用的系统错误号。无需发送密码、私钥、数据库或配对信息。

After a reinstall, run Check-PitWall.cmd on the server through a trusted console. If the host key changed, paste only the matching SHA256 fingerprint from that console into the desktop app. Cancel if none matches. Re-enter the SSH password, select Verify and deploy, then confirm. Successful pairing replaces the pin for that host and SSH port only. Existing Agent profiles remain available.

## SSH 登录失败

在服务器可信控制台以管理员身份运行 Check-SSH-Login.cmd。脚本只读，显示本机控制台身份、内置管理员账户状态和最近 30 分钟内的部分 SSH 事件。日志可能包含其他用户的尝试，请按服务器时间核对。排查时只需提供对应的分类，勿分享密码或完整截图。

- BAD_PASSWORD 表示该次登录的密码不匹配。核实实际用户名和当前 Windows 账户密码，避免重复尝试导致锁定。PASSWORD_REJECTED 单独出现时无法确定拒绝原因。
- UNKNOWN_USER 表示用户名未找到。ACCOUNT_LOCKED 或 ACCOUNT_DISABLED 表示账户锁定或停用。出现 ACCESS_POLICY 时请管理员检查登录限制。
- SSH_PASSWORD_UNAVAILABLE 表示该账户当前未获提供密码认证。客户端没有发送密码。SSH_NEED_ADMIN 表示已经登录，但 SSH 会话没有部署所需的 Windows 管理员权限。

Run Check-SSH-Login.cmd as administrator on the Windows server. It summarizes recent events for all users without attempting a login. Match the server timestamp and share only the relevant category. BAD_PASSWORD means the submitted password did not match. SSH_NEED_ADMIN indicates a successful login without sufficient Windows privileges.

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
