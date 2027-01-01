<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src/assets/logo-horizontal-white.svg">
    <img src="src/assets/logo-horizontal-black.svg" width="280" alt="ACC Pitwall">
  </picture>
</p>

# ACC Pitwall

**v3.0.1** · Windows x64 · Agent 1.2.2

[简体中文](#简体中文) · [English](#english) · [下载 / Releases](https://github.com/hwangzhun/ACC-Pit-Wall/releases)

## 简体中文

ACC Pitwall 是为《神力科莎：竞速》（Assetto Corsa Competizione，简称 ACC）专用服务器设计的桌面工具。你可以在赛前排好练习、排位和正赛，导入车手名单，把整场比赛保存为预设。比赛当天，连接服务器就能下发配置、开服、查看日志，赛后还能下载成绩。

准备参赛？用[模拟赛车燃油计算器](https://fuel.hwangzhun.com/)估算起跑油量、进站圈数和每站补油量。

### 开始使用

1. 确认电脑运行 64 位 Windows，并已安装 Microsoft Edge WebView2 运行时。
2. [下载 ACC-Pitwall-3.0.1-Win64-Setup.exe](https://github.com/hwangzhun/ACC-Pit-Wall/releases/download/V3.0.1/ACC-Pitwall-3.0.1-Win64-Setup.exe)，双击运行，按向导完成安装。
3. 从桌面或开始菜单启动 **ACC Pitwall**。

**只想制作配置文件？** 无需连接 Agent。按下面的步骤设置赛事，最后在「JSON 预览」中选择所需文件，复制或下载即可。

### 准备一场比赛

1. **设置服务器**　 在「服务器设置」填写房间名、入场密码和最大车位，在「网络配置」填写端口并选择是否注册到大厅。需要赛后下载成绩时，提前开启「保存每节成绩」。
2. **安排赛程**　 在「赛事配置」选择赛道和天气，依次添加练习、排位、正赛，设置每节的开始时间、时长和时间倍率。
3. **设定规则**　 在「赛事规则」设置强制进站、换胎、换人和驾驶时长，再到「辅助规则」选择允许使用的驾驶辅助。
4. **核对参赛名单**　 在「车手列表」手动添加车手，或导入 CSV、JSON 文件。耐力赛可用相同的车队名和车号把多名车手编入同一辆车。需要调整性能平衡（BoP）时，可手动设置配重和进气限制，或从 LFM 导入。
5. **检查并保存**　 点击顶部的配置检查按钮，核对提示，再点左下角「保存为预设」。下次办赛时可以在预设管理中查看差异，换好赛道后用「另存为」保留上一站的设置。

[车手名单 CSV 指南](Entrylist_CSV_Guide.md) · [CSV 模板](entrylist_sample.csv) · [车辆和国家地区 ID 对照表](id_reference.md)

### 连接服务器并开赛

**第一次部署**前，请在 Windows 服务器上启用 OpenSSH（含 SFTP），确保管理员账号可以用密码登录。安装新 Agent 时，ACC Pitwall 会检查 Visual C++ x64 运行库，必要时使用随附的安装包静默安装。如果提示需要重启，请在方便时重启服务器，再次部署。已有专服请先备份文件，等比赛结束后停服。

1. 打开「部署 → 添加服务器 → 首次部署」，填写服务器地址、管理员账号和密码、SSH 端口（默认 22）、Agent 端口及 ACC Server 目录。
2. 点击「部署并配对」，通过服务器控制台核对 SSH 主机指纹，再确认安装。配对完成后点击「连接」。客户端会记住服务器，下次打开时仍需手动连接。
3. **已有赛事配置**时先点「读取当前配置」，核对后再修改。**新服务器**可直接选择准备好的预设，点击「部署配置」，确认赛道、赛段和规则后点击「启动」。
4. 比赛进行中可以查看服务器状态和日志。此时「暂存配置」会把修改留到下次通过 Agent 启动或重启时应用。每节结束后，可在「成绩下载」中保存成绩文件。

连接后，如果服务器上的 Agent 版本低于客户端内置版本，赛事总监会看到「升级 Agent」。请等比赛结束并停服后再升级。

首次安装时，Windows 防火墙默认允许所有来源连接 Agent 端口。建议将来源限制在可信 IP 或 VPN 网段。网络设置、旧版升级和故障排查请看 [Agent 使用指南](agent/README.md)。

### 邀请队友

赛事总监在「部署 → 设备与审计 → 共享邀请」创建邀请，选择角色、有效期和使用次数。**默认邀请永久有效且不限次数**，建议按人设置次数并私发。队友打开「部署 → 添加服务器 → 已有配对码」，粘贴完整邀请，核对地址后点击「验证并配对」即可，无需 SSH 账号。

| 角色 | 可以做什么 |
| --- | --- |
| 赛事总监 | 拥有全部权限，可管理设备和邀请、查看授权记录、更新 Agent 和 ACC Server |
| 赛车工程师 | 查看状态和日志、下载成绩、管理赛事配置、启动、停止或重启服务器 |
| 数据工程师 | 查看服务器状态、下载成绩 |

邀请可授予赛车工程师或数据工程师权限。撤销邀请后，已经配对的设备仍能访问服务器。如需同时收回访问权限，请选择「连同设备撤销」。

---

## English

ACC Pitwall is a Windows desktop app for running **Assetto Corsa Competizione (ACC)** dedicated servers. Plan practice, qualifying and race sessions, import the entry list and save the event as a preset. On race day, connect to the server to deploy the settings, start the event and follow the logs. Download the results after each session.

Driving in the race? Use the [Sim Racing Fuel Calculator](https://fuel.hwangzhun.com/) to plan your starting fuel, pit laps and refills.

### Get started

1. Make sure you’re running 64-bit Windows and have the Microsoft Edge WebView2 Runtime installed.
2. [Download ACC-Pitwall-3.0.1-Win64-Setup.exe](https://github.com/hwangzhun/ACC-Pit-Wall/releases/download/V3.0.1/ACC-Pitwall-3.0.1-Win64-Setup.exe), double-click it and follow the installation wizard.
3. Launch **ACC Pitwall** from the desktop or Start menu.

**Only need the configuration files?** You can prepare the event locally without connecting to an Agent. Open **JSON Preview** when you finish, select a file and copy or download it.

### Prepare an event

1. **Set up the server.** In **Server Settings**, enter the server name, password and maximum car slots. In **Network Config**, set the ports and choose whether to register with the lobby. Enable **Save session results** before the event if you want to download results later.
2. **Plan the sessions.** Choose the track and weather in **Event Config**. Add practice, qualifying and race sessions in order, then set the start time, duration and time multiplier for each.
3. **Choose the rules.** In **Event Rules**, set mandatory stops, tyre changes, driver swaps and driving time limits. Choose the permitted driving aids in **Assist Rules**.
4. **Check the grid.** Add drivers in **Entry List** or import a CSV or JSON file. For endurance races, give drivers the same team name and race number to put them in one car. In **BoP**, adjust ballast and restrictors by hand or import data from LFM.
5. **Review and save.** Open the configuration check at the top of the window and review any issues. Select **Save as preset** at the bottom left. For the next round, compare your edits in the preset manager, change the track and use **Save as** to keep the previous round intact.

[Entry list CSV guide](Entrylist_CSV_Guide.md) · [CSV template](entrylist_sample.csv) · [Car and nationality IDs](id_reference.md)

### Connect and start the server

**First deployment** — Enable OpenSSH with SFTP on the Windows server and allow password sign-in for an administrator. When installing a new Agent, ACC Pitwall checks the Visual C++ x64 runtime and silently installs the bundled copy if needed. If prompted, restart the server when convenient and retry deployment. Back up existing server files and stop ACC Server after the event before deploying.

1. Open **Deploy → Add server → First deployment**. Enter the host, administrator credentials, SSH port (default 22), Agent port and ACC Server directory.
2. Select **Deploy and pair**. Check the SSH host fingerprint against the server console before confirming. Once paired, select **Connect**. The app remembers the server and waits for you to connect each time you open it.
3. **For an existing event**, select **Pull active settings** and review them before editing. **For a new server**, load your preset, select **Deploy settings**, check the track, sessions and rules, then select **Start**.
4. Monitor server status and logs during the race. **Stage settings** saves changes for the next start or restart through the Agent. After each session, open **Results** to download the results file.

Once connected, Race Directors see **Upgrade Agent** when the server runs an older Agent than the one bundled with the app. Wait for the event to finish and stop ACC Server before upgrading.

A new installation allows connections from all source IPs on the Agent port in Windows Firewall. Restrict access to trusted IPs or a VPN subnet where possible. See the [Agent guide](agent/README.md#english-quick-start) for networking and upgrades.

### Invite teammates

The Race Director can create an invitation under **Deploy → Devices and audit → Shared invitations**. Choose a role, expiry and usage limit. **Invitations allow unlimited pairings and never expire by default.** Set a limit for each recipient and send the invitation privately. Recipients can open **Deploy → Add server → Use a pairing code**, paste the full invitation, check the address and select **Verify and pair**. They don’t need SSH credentials.

| Role | Access |
| --- | --- |
| Race Director | Full access, including device and invitation management, access history, Agent and ACC Server updates |
| Race Engineer | View status and logs, download results, manage event settings, start, stop and restart the server |
| Data Engineer | View server status and download results |

Invitations can grant Race Engineer or Data Engineer access. Revoking an invitation leaves paired devices connected. To remove their access too, choose **Revoke with devices**.

---

ACC Pitwall 使用 Vue、TypeScript、Tauri 和 Rust 开发，采用 [MIT 许可](LICENSE)。随附的 WinSW 遵循[其 MIT 许可](src-tauri/resources/LICENSE-WinSW.txt)。本项目为独立第三方工具，与 Kunos Simulazioni 无隶属关系。

ACC Pitwall is built with Vue, TypeScript, Tauri and Rust and released under the [MIT License](LICENSE). The bundled WinSW has its [own MIT license](src-tauri/resources/LICENSE-WinSW.txt). This independent project is unaffiliated with Kunos Simulazioni.
