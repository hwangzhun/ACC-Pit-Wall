import { ref } from 'vue'

export const agentBanner = ref({ online: false, name: '', stopped: false, degraded: false })
export function permanentError(e: string) {
  return /HTTP_(401|403|404|426)|CERTIFICATE|CREDENTIAL|API version mismatch/.test(e)
}
export function message(e: string, zh: boolean) {
  const entries: [RegExp, string, string][] = [
    [/SSH_UPGRADE_RESTORED/, '升级未通过验证，已恢复旧版 Agent 并重新启动。请核对连接版本。', 'Upgrade failed. The previous Agent was restored and started. Check the connected version.'],
    [/SSH_UPGRADE_MANUAL/, '自动回滚未完成。请勿重复升级，保留服务器 Program Files 下的 PitWall-Setup 目录及 previous.exe 备份。', 'Rollback incomplete. Do not retry. Keep the PitWall-Setup folder and previous.exe backup under Program Files.'],
    [/SSH_UPGRADE_UNKNOWN/, '暂时无法确认升级结果。请等待服务器完成验证或回滚，重连后核对版本和权限，勿重复升级。', 'Outcome unknown. Allow time for verification or rollback. Check version and permissions after reconnecting before retrying.'],
    [/SSH_UPGRADE_IDENTITY/, 'SSH 主机上的 Agent 证书与当前配对不符，已停止升级。', 'The Agent certificate on the SSH host differs from this pairing. Upgrade stopped.'],
    [/SSH_UPGRADE_TASK/, '无法启动服务器升级任务。请检查 Windows 任务计划程序和管理员权限。', 'Could not launch the upgrade task. Check Windows Task Scheduler and administrator access.'],
    [/SSH_UPGRADE_BLOCKED/, '服务器预检或备份未通过，未替换程序。请核对停服状态和磁盘空间。', 'Preflight or backup failed. No replacement made. Check ACC and free disk space.'],
    [/SSH_UPGRADE_ROLE/, '仅已配对的所有者或管理员可以升级，请核对当前权限。', 'Only paired owners and administrators can upgrade. Verify your role.'],
    [/SSH_UPGRADE_VERSION/, '当前升级仅支持 Agent 1.2.0、1.2.1 或 1.2.2，要求协议 2，请核对版本。', 'This upgrade requires Agent 1.2.0, 1.2.1 or 1.2.2 and protocol 2.'],
    [/SSH_UPGRADE_STATUS/, '无法核实原设备的连接状态，已停止升级。请重新连接后再试。', 'Unable to verify the original device. Reconnect before upgrading.'],
    [/BOOTSTRAP_PAIR/, 'SSH 步骤已完成，配对失败。检查 Agent 端口、防火墙和版本，确认后可再次通过 SSH 配对。', 'SSH finished. Check the Agent port, firewall and version, then retry pairing.'],
    [/SSH_KEY_CHANGED/, 'SSH 主机指纹已变化，已在发送密码前中止。请向管理员核实服务器身份。', 'SSH host key changed. No password was sent. Verify the host with your administrator.'],
    [/SSH_PASSWORD_UNAVAILABLE/, '服务器未向此账户提供 SSH 密码登录，未发送密码。请核对登录策略，或使用已有 Agent 的配对码。', 'Password login is unavailable for this account. No password was sent. Check SSH policy or use an existing Agent pairing code.'],
    [/SSH_AUTH_REJECTED/, 'SSH 服务器未接受密码登录。请核对重装后的用户名和账户密码，并在服务器上运行 Check-SSH-Login.cmd 查看原因。', 'SSH password login was rejected. Verify the current username and account password. Run Check-SSH-Login.cmd on the server.'],
    [/SSH_AUTH_EXPIRED/, 'SSH 要求更改密码。请先在服务器控制台更新账户密码。', 'SSH requires a password change. Update it on the server console first.'],
    [/SSH_AUTH_TIMEOUT/, 'SSH 登录超时，请检查网络和服务器的 SSH 日志。', 'SSH login timed out. Check the network and server SSH logs.'],
    [/SSH_AUTH_DISCONNECTED/, 'SSH 登录时连接中断，请检查网络和服务器的 SSH 日志。', 'Connection lost during SSH login. Check the network and server SSH logs.'],
    [/SSH_AUTH/, 'SSH 登录未完成。请在服务器上运行 Check-SSH-Login.cmd 核对登录记录。', 'SSH login did not complete. Run Check-SSH-Login.cmd on the server.'],
    [/SSH_NEED_ADMIN/, 'SSH 已登录，但当前会话没有 Windows 管理员权限。请使用有管理员权限的账户部署。', 'SSH login succeeded but the Windows session lacks administrator privileges. Deploy with an administrator account.'],
    [/SSH_ROOT|SSH_BAD_ROOT|SSH_EXISTING_PATH/, '请核对 ACC 专用目录和 Agent 端口。已有服务需使用原目录和端口。', 'Check the ACC directory and Agent port. Existing services must match.'],
    [/SSH_ACC_RUNNING/, '检测到 ACC 正在运行，请在赛事结束并停服后部署。', 'ACC is running. Wait for the event to finish and stop ACC first.'],
    [/SSH_PORT_BUSY/, 'Agent 端口已占用，请换用空闲端口。', 'Agent port in use. Choose another port.'],
    [/SSH_EXISTING_SERVICE|SSH_EXISTING_VERSION/, '检测到已有 Agent，未替换。请检查服务状态和版本，或使用已有配对码。', 'Existing Agent preserved. Check its state and version or use a pairing code.'],
    [/SSH_PACKAGE|SSH_CHECKSUM|SSH_NO_BINARY/, '安装文件缺失或校验失败，请重新解压完整 Windows 客户端。', 'Setup files missing or invalid. Extract the complete Windows desktop ZIP.'],
    [/SSH_UPLOAD/, '上传失败，请检查 Windows OpenSSH 的 SFTP 功能和可用磁盘空间。', 'Upload failed. Check Windows OpenSSH SFTP and available disk space.'],
    [/SSH_SOURCE|SSH_FIREWALL/, '无法为当前 SSH 来源设置防火墙规则，请检查服务器 OpenSSH 和防火墙。', 'Cannot configure the firewall for this SSH source. Check OpenSSH and Windows Firewall.'],
    [/SSH_ADDRESS|SSH_HANDSHAKE|SSH_CONNECT|SSH_SESSION/, 'SSH 连接失败，请检查地址、端口和 OpenSSH 服务。', 'Check the SSH host, port and OpenSSH service.'],
    [/SSH_PREPARE/, '无法完成服务器预检或创建临时目录，请检查系统盘空间和 Program Files 写入权限。', 'Server preflight failed. Check free space and write access to Program Files.'],
    [/SSH_VERIFY/, '无法核对安装文件或现有 Windows 服务。请查看技术信息。', 'Could not verify the setup files or existing services. See technical details.'],
    [/SSH_FOLDERS/, '无法创建或检查服务目录。请使用本机专用目录，避开链接和共享目录。', 'Cannot prepare the service folders. Choose a local directory without links.'],
    [/SSH_DATA_INCOMPLETE/, 'Agent 证书与私钥不完整。请从同一份备份恢复，不要删除数据库。', 'Agent certificate or private key is missing. Restore the pair from the same backup. Keep the database.'],
    [/SSH_AGENT_COPY/, '无法写入 Agent 程序，请检查文件占用及安全软件记录。', 'Cannot copy the Agent executable. Check file locks and security software.'],
    [/SSH_INIT/, 'Agent 数据库或证书初始化失败，请检查 ProgramData 下的 ACCPitWallAgent 目录。', 'Agent database or certificate setup failed. Check ACCPitWallAgent under ProgramData.'],
    [/SSH_EXTRACT/, 'ACC 专服文件解压失败，请检查系统盘空间和目标目录权限。', 'ACC extraction failed. Check disk space and folder permissions.'],
    [/SSH_ACC_REGISTER/, 'ACC 服务注册失败，请查看专服目录中的 ACCServerService.wrapper.log。', 'ACC service registration failed. Check ACCServerService.wrapper.log.'],
    [/SSH_AGENT_REGISTER/, 'Agent 服务注册失败，请查看 Agent 目录中的 PitWallService.wrapper.log。', 'Agent registration failed. Check PitWallService.wrapper.log.'],
    [/SSH_(ACC|AGENT)_ACCOUNT/, '无法配置 Windows 虚拟服务账户，请检查服务状态和系统策略。', 'Could not configure the Windows virtual service account. Check service state and system policy.'],
    [/SSH_(DATA|AGENT|ACC|SERVICE)_ACL/, '无法设置服务或目录权限，请核对技术信息中的阶段和系统错误码。', 'Service or folder permissions failed. See technical details for the stage and system code.'],
    [/SSH_RECOVERY/, '无法设置 Agent 服务故障恢复策略。', 'Cannot configure Agent service recovery.'],
    [/SSH_EVENT_LOG/, '无法注册 Windows 应用程序事件日志源，请核对系统策略。', 'Cannot register the Windows application event source. Check system policy.'],
    [/SSH_SERVICE_START/, 'Agent 未能启动或监听指定端口。请查看 Program Files 下 ACCPitWallAgent 的 logs 目录。', 'Agent did not start or listen on its port. Check the ACCPitWallAgent logs folder under Program Files.'],
    [/SSH_PAIR_FAILED/, '服务器未能生成配对信息，请检查 Agent 数据目录权限和证书。', 'Cannot generate pairing information. Check Agent data permissions and certificates.'],
    [/SSH_ORPHAN_WRAPPER|SSH_WRAPPER_MISMATCH/, '已有 ACC 服务文件与注册记录不匹配。已保留文件，请运行随包的 Check-PitWall.cmd 检查。', 'Wrapper files do not match the service registration. Files were preserved. Run Check-PitWall.cmd.'],
    [/SSH_COMMAND|SSH_RESPONSE|SSH_LENGTH/, '远程命令未正常执行或返回结果，请检查 OpenSSH 默认 Shell 和 PowerShell。', 'Remote command failed or returned an invalid response. Check the OpenSSH shell and PowerShell.'],
    [/SSH_BUSY/, '已有部署正在执行，请等待完成。', 'A deployment is already in progress.'],
    [/SSH_/, '未收到具体失败原因。请在服务器运行随包的 Check-PitWall.cmd，保留现有目录。', 'No detailed setup error returned. Run Check-PitWall.cmd on the server and keep existing folders.'],
    [/REVISION_CONFLICT/, '配置已变化，请重新读取或核对后覆盖。', 'Settings changed. Pull or review before replacing.'],
    [/HTTP_401|CREDENTIAL/, '设备授权失效或凭据不可用，请重新配对。', 'Device authorization unavailable. Pair again.'],
    [/HTTP_403/, '当前设备没有操作权限。', 'Insufficient device permissions.'],
    [/CERTIFICATE/, '证书不匹配，请核实服务器身份并重新配对。', 'Check server identity and pair again.'],
    [/HTTP_426|API version mismatch/, '通信协议不兼容，请同步更新客户端和 Agent。', 'Protocol mismatch. Update both applications.'],
    [/HTTP_404/, '未找到目标，请检查版本或刷新列表。', 'Resource missing. Refresh the list or check versions.'],
    [/HTTP_5\d\d/, 'Agent 内部错误，请查看服务器日志。', 'Agent error. Check the server logs.'],
    [/service timeout|early server exit|previous configuration restored/, '专服启动或停止未完成，请核对服务状态、配置和日志。', 'Check service state, settings and logs.'],
    [/HTTP_423|busy/, '服务器正在执行其他任务，请稍后再试。', 'Agent busy. Try later.'],
    [/HTTP_409/, '任务或上传进度冲突，请重新核对。', 'Task or upload conflict. Check current state.'],
    [/pairing|HTTP_400/, '配对信息或请求无效，请检查输入。', 'Invalid pairing or request. Check input.'],
    [/NETWORK|elapsed|disconnect|connection/i, '通信中断，请核对连接与任务状态。', 'Connection lost. Check connection and job status.']
  ]
  const entry = entries.find(([pattern]) => pattern.test(e))
  return entry ? entry[zh ? 1 : 2] : zh ? '操作未完成，详情见技术信息。' : 'Operation incomplete. See technical details.'
}

export interface Task { id: string; op: string; revision: string; digest: string }
export function taskKey(device: string) { return 'pitwall.pending.' + device }
export function loadTask(device: string): Task | null {
  return JSON.parse(localStorage.getItem(taskKey(device)) || 'null')
}
export function retainTask(device: string, task: Task) {
  const previous = loadTask(device)
  if (previous && previous.id !== task.id) throw Error('Unresolved job')
  localStorage.setItem(taskKey(device), JSON.stringify(task))
}
export function completeTask(device: string, task: string, result: string) {
  if (!['done', 'failed', 'acknowledged'].includes(result) || loadTask(device)?.id !== task) return false
  localStorage.removeItem(taskKey(device))
  return true
}
