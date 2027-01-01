# ACC 专服数据与广播 SDK

## 3.1.0-beta.7 数据来源

Agent 1.3.0 在 Windows 的 ACC 服务账户下通过 console-host 启动原版 accServer.exe，每 50 毫秒读取专用控制台，将计时相关行、进程号、启动时刻和采集时间写入专服目录的 .pitwall-console.log。该文件随下次启动重建，可能包含车手信息，请勿公开。Agent 每 500 毫秒读取增量。核对进程树及 PID，在可用时校验程序路径和启动时间。控制台采集基于已输出的完整行，无法提前得知程序内部尚未输出的事件。控制台不可用或心跳中断 5 秒时回退到日志。

天气单独读取 cfg/configuration.json 中的 serverDiagnosticsUdpPort，只绑定 127.0.0.1。识别版本 256 实测的 0xBE 格式，依次检查七个可选时间项、天气数值和变长列表边界。连接列表原文不进快照。无官方兼容性保证，其他版本或多人布局可能不受支持。端口占用或数据过期时显示状态。原有配对连接同时传递计时和天气。

日志回退时，每 500 毫秒检查 log/server.log 和 ACCServerService.out.log 的新增记录，合并车辆、赛段、分段和完圈事件。主日志通常有毫秒时间戳，服务输出可能更早写入。去掉时间戳后，按内容和出现次数对最近 2048 条已识别记录做跨文件去重。服务错误输出仅补充已知在线车辆的计时。服务状态和成绩索引每 5 秒刷新，计时快照通过已配对的 WSS 连接推送。

2027 年 1 月 1 日的两次单车排位诊断中，主日志从 4984 增长至 9146 字节，服务输出从 4786 增长至 8960 字节。两次检查时这两个文件末尾都没有换行。首次检查只有服务输出包含 S2，第二次两份文件都只含 2:00.692 一圈。这与缓冲后分批写入相符。文件修改时间无法确定每个事件实际延迟。beta.6 及更早的采集器只能读到文件已写入的记录。

| 数据 | 本轮证据 | 显示规则 |
|---|---|---|
| 赛道与启动 | 官方专服程序 256 在隔离网络下运行，读取两份真实空服日志 | 优先使用 Track … was set and updated。配置赛道单独标注 |
| 赛段及阶段 | 单车排位记录和延迟回放 | 使用进程启动时刻加进入 session 的控制台采集时间或主日志时间戳估算开始时间。仅有唯一匹配的赛段配置时估算剩余时间。依据不足时留空 |
| 车号、车型和换人 | 日志模板及模拟重放 | 通过 carId 关联。同车号仅在唯一时附上报名资料，不据此判断当前驾驶人 |
| 计时和分段 | 排位赛单车记录及本地回放 | 读取 CarID 的 sector 0、1、2 用时。New Split 为过线时刻。lap closed 与 New laptime 合并为一次完圈，完整分段合计与圈速差不超过 5 毫秒时保留。仅明确有效的圈参与有效最佳圈统计。无有效圈时，空标记且 raw 为 0 的最快圈带问号显示 |
| 即时排名 | 暂无可核实的专服来源 | 按车号排列，POS 留空，隐藏 GAP 和 INT |
| 气温、路温、降雨和湿度 | 版本 256 的 47 个空服 UDP 样本及服务器独立工具反馈 | 展示气温、路温、降雨与云量，湿度留空。实况过期隐藏，预设值单列 |
| 官方成绩 | 管理手册第 30 至 32 页及合成 UTF-16 LE 样本 | 赛段结束后核对时间、赛道、赛段类型及已知车辆，能匹配时自动打开。可手动选择历史成绩 |

Agent 断线与赛事记录中断分别处理。5 分钟无新赛事记录后标为过期，未据此判断车手离线。接入时最多回读 64 KiB 尾部，日志轮转与重置会重新建立记录。实时窗口保留每车最近 20 圈及最多 100 个事件，完整历史取自官方成绩文件。

专服程序中存在 ServerMonitor 字段名称。随包资料没有提供可核实的私人专服接入方式，本版本未接入。Steam 随包 BroadcastingNetworkProtocol.cs 的协议常量为 4，文档描述的连接对象是 ACC 游戏客户端。下方观战探测器为独立研究工具，与纯专服监控无依赖关系。

## Sources and limits

Agent 1.3.0 reads console events and falls back to the native server log and service output. Weather uses local UDP diagnostics on build 256. The Windows single-car qualifying sample confirmed indexed sector durations and a paired finish record. Delivery may lag by minutes when the server buffers writes. The estimated session clock uses the process start and native session tick. Multi-car behavior still needs field testing. Live race positions and track wetness are unavailable. Configured weather is displayed separately. The app uses the order in completed leaderboard files and avoids guessing gaps, positions or driver identities. Live timing does not depend on the optional Broadcasting probe below.

## 已核对的材料

仓库 acc-server.zip 中的 ServerAdminHandbook.pdf 版本 1.10.2 要求使用 UTF-16 LE JSON。手册第 V 章列出游戏内管理员聊天命令。dumpLeaderboards 开启后赛段结束在 results 生成成绩 JSON。该包仅有专服 EXE、计划文件、手册和运行库安装器，未发现可供 Agent 调用的官方 RCON 或远程管理 SDK。

[公开 C# 协议样例](https://github.com/angel-git/acc-broadcasting/blob/master/BroadcastingNetworkProtocol.cs) 的协议常量为 2。可见注册、名单、赛道、赛段、车辆消息，包含时间、天气、圈速、排名与位置。该样例无法确认当前 Steam 版本。导播切换和回放不等同于专服管理。未接入游戏内管理员聊天命令。

## 本机只读验证

在已安装游戏的电脑查找 Steam SDK 的 BroadcastingNetworkProtocol.cs，打开游戏并以观众身份加入赛事，使用游戏实际 broadcasting.json。探测器仅访问本机 UDP，不读取 commandPassword，不发送控制命令。连接密码仅从本地配置读取，不打印。示例路径需替换。

~~~powershell
python -B broadcast_probe.py 'D:\ACC\sdk\BroadcastingNetworkProtocol.cs' "$env:USERPROFILE\Documents\Assetto Corsa Competizione\Config\broadcasting.json" --seconds 30
~~~

工具从 C# 源码读取协议编号，按公开注册帧尝试 2、3、4 中实际匹配的一种。若结构变化或返回可写权限则停止。记录注册与消息类型计数，无法证明各字段解析正确。请分别记录仅专服、游戏未入场、观战入场三个环境的结果。当前只有模拟 UDP 对端验证，尚未验证真实游戏、协议版本或遥测字段。首版桌面端的 Broadcasting 状态为未接入。
