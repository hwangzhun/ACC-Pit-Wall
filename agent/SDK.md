# ACC Server 和广播 SDK

## 已核对的材料

仓库 acc-server.zip 中的 ServerAdminHandbook.pdf 版本 1.10.2 要求使用 UTF-16 LE JSON。手册第 V 章列出游戏内管理员聊天命令。dumpLeaderboards 开启后赛段结束在 results 生成成绩 JSON。该包仅有 ACC Server EXE、计划文件、手册和运行库安装器，未发现可供 Agent 调用的官方 RCON 或远程管理 SDK。

[公开 C# 协议样例](https://github.com/angel-git/acc-broadcasting/blob/master/BroadcastingNetworkProtocol.cs) 的协议常量为 2。可见注册、名单、赛道、赛段、车辆消息，包含时间、天气、圈速、排名与位置。该样例无法确认当前 Steam 版本。导播切换和回放不等同于 ACC Server 管理。未接入游戏内管理员聊天命令。

## 本机只读验证

在已安装游戏的电脑查找 Steam SDK 的 BroadcastingNetworkProtocol.cs，打开游戏并以观众身份加入赛事，使用游戏实际 broadcasting.json。探测器仅访问本机 UDP，不读取 commandPassword，不发送控制命令。连接密码仅从本地配置读取，不打印。示例路径需替换。

~~~powershell
python -B broadcast_probe.py 'D:\ACC\sdk\BroadcastingNetworkProtocol.cs' "$env:USERPROFILE\Documents\Assetto Corsa Competizione\Config\broadcasting.json" --seconds 30
~~~

工具从 C# 源码读取协议编号，按公开注册帧尝试 2、3、4 中实际匹配的一种。若结构变化或返回可写权限则停止。记录注册与消息类型计数，无法证明各字段解析正确。请分别记录仅运行 ACC Server、游戏未入场、观战入场三个环境的结果。当前只有模拟 UDP 对端验证，尚未验证真实游戏、协议版本或遥测字段。首版桌面端的 Broadcasting 状态为未接入。
