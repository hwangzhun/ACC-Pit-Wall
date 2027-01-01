import { agentStorage } from '../utils/agentStorage'
import { ref } from 'vue'

export const agentBanner = ref({ status: 'offline' as 'offline' | 'connecting' | 'online' | 'error', label: '', name: '', stopped: false, degraded: false })
export function permanentError(e: string) {
  return /HTTP_(401|403|404|426)|CERTIFICATE|CREDENTIAL|API version mismatch/.test(e)
}
export function message(e: string, zh: boolean) {
  const entries: [RegExp, string, string][] = [
    [/UPDATE_MODE/, '升级条件已变化，请重新连接并核对 Agent 版本。','Update conditions changed. Reconnect and check the Agent version.'],
    [/SSH_WRONG_AGENT/, 'SSH 目标与已配对的 Agent 证书不一致，已取消升级。','The SSH target does not match the paired Agent certificate. Upgrade cancelled.'],
    [/SSH_ROLLED_BACK/, '升级未完成，已恢复原 Agent 和数据。','Upgrade failed. The previous Agent and its data have been restored.'],
    [/SSH_ROLLBACK_FAILED/, '自动恢复失败，请在服务器检查 Agent 服务和升级备份。','Recovery failed. Check the Agent service and backup on the server.'],
    [/SSH_UPGRADE_FAILED/, 'Agent 升级未完成，请核对服务状态和版本。','Agent upgrade did not finish. Check the service and version.'],
    [/UPDATE_VERSION/, '版本已变化，请重新连接后核对版本。','Version changed. Reconnect and check the installed version.'],
    [/UPDATE_SIGNATURE/, '更新包签名缺失或无效，请使用完整的签名更新包。','Missing or invalid update signature. Use a signed release.'],
    [/UPDATE_RUNNING/, '请等赛事结束并停止 ACC Server 后再升级。','Stop ACC Server after the race before upgrading.'],
    [/UPGRADE_STATUS/, '未能确认升级结果，请重新连接并核对版本。','Upgrade could not be verified. Reconnect and check the Agent version.'],
    [/BOOTSTRAP_PAIR/, 'SSH 步骤已完成，配对失败。检查 Agent 端口、防火墙和版本，确认后可再次通过 SSH 配对。', 'SSH finished. Check the Agent port, firewall and version, then retry pairing.'],
    [/SSH_KEY_CHANGED/, 'SSH 主机指纹已变化，已在登录前中止。请向管理员核实服务器身份。', 'SSH host key changed. Sign-in stopped. Verify the host with your administrator.'],
    [/SSH_KEY_UNAVAILABLE/, '所选密钥已不可用。请检查本机 ssh-agent 并刷新密钥。', 'The selected key is unavailable. Check your local ssh-agent and refresh the key list.'],
    [/SSH_KEY_REJECTED/, 'SSH 密钥认证未通过，请确认管理员账号和服务器授权的密钥。', 'SSH key authentication failed. Check the administrator account and authorized key.'],
    [/SSH_AUTH|SSH_NEED_ADMIN/, '请检查 SSH 密码和 Windows 管理员权限。', 'Check the SSH password and Windows administrator rights.'],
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
    [/SSH_VC_REBOOT/, 'Visual C++ 运行库需要重启服务器才能完成安装。请在合适的时间重启后重新部署。', 'Restart the server when convenient to finish installing Visual C++, then retry deployment.'],
    [/SSH_VC_RUNTIME/, 'Visual C++ x64 运行库安装或验证失败。请检查服务器临时目录中的 dd_vcredist 日志后重试。', 'Visual C++ x64 setup or verification failed. Check the dd_vcredist logs in the server temp folder and retry.'],
    [/SSH_EXTRACT/, 'ACC Server 文件解压失败，请检查系统盘空间和目标目录权限。', 'ACC extraction failed. Check disk space and folder permissions.'],
    [/SSH_ACC_REGISTER/, 'ACC 服务注册失败，请查看 ACC Server 目录中的 ACCServerService.wrapper.log。', 'ACC service registration failed. Check ACCServerService.wrapper.log.'],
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
    [/service timeout|early server exit|previous configuration restored/, 'ACC Server 启动或停止未完成，请核对服务状态、配置和日志。', 'Check service state, settings and logs.'],
    [/HTTP_423|busy/, '服务器正在执行其他任务，请稍后再试。', 'Agent busy. Try later.'],
    [/HTTP_409/, '任务或上传进度冲突，请重新核对。', 'Task or upload conflict. Check current state.'],
    [/invalid or expired pairing|inactive invite/, '配对信息无效、已暂停、已撤销、已过期或次数已用完，请联系赛事总监。', 'Invalid, paused, revoked, expired or exhausted invitation. Contact the Race Director.'],
    [/pairing|HTTP_400/, '配对信息或请求无效，请检查输入。', 'Invalid pairing or request. Check input.'],
    [/NETWORK|elapsed|disconnect|connection/i, '通信中断，请核对连接与任务状态。', 'Connection lost. Check connection and job status.']
  ]
  const entry = entries.find(([pattern]) => pattern.test(e))
  return entry ? entry[zh ? 1 : 2] : zh ? '操作未完成，详情见技术信息。' : 'Operation incomplete. See technical details.'
}

export interface Task { id: string; op: string; revision: string; digest: string }
export function taskKey(device: string) { return 'pitwall.pending.' + device }
export function loadTask(device: string): Task | null {
  return JSON.parse(agentStorage().getItem(taskKey(device)) || 'null')
}
export function retainTask(device: string, task: Task) {
  const previous = loadTask(device)
  if (previous && previous.id !== task.id) throw Error('Unresolved job')
  agentStorage().setItem(taskKey(device), JSON.stringify(task))
}
export function completeTask(device: string, task: string, result: string) {
  if (!['done', 'failed', 'acknowledged'].includes(result) || loadTask(device)?.id !== task) return false
  agentStorage().removeItem(taskKey(device))
  return true
}
