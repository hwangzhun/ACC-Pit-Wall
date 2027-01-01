$ErrorActionPreference = 'Stop'
$source = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '../windows/Check-SSH-Login.cmd'))
$body = [scriptblock]::Create(($source -split '(?m)^# PowerShell body\r?$',2)[1])
# Exercise the embedded parser without accessing local accounts or real event logs.
foreach ($fn in $body.Ast.FindAll({param($node) $node -is [System.Management.Automation.Language.FunctionDefinitionAst]},$true)) {
    . ([scriptblock]::Create($fn.Extent.Text))
}
function Sample-Event($path,$code) {
    $event = [pscustomobject]@{ Path=$path; Code=$code }
    $event | Add-Member -MemberType ScriptMethod -Name ToXml -Value {
        '<Event><EventData><Data Name="ProcessName">'+$this.Path+'</Data><Data Name="Status">0xc000006d</Data><Data Name="SubStatus">'+$this.Code+'</Data></EventData></Event>'
    }
    return $event
}
foreach ($pair in @(@('0xC000006A','BAD_PASSWORD'),@('0xc0000064','UNKNOWN_USER'),@('0xc0000234','ACCOUNT_LOCKED'),@('0x0','LOGON_REJECTED'))) {
    if ((Get-LoginReason (Sample-Event 'C:\Windows\System32\OpenSSH\sshd.exe' $pair[0])) -ne $pair[1]) { throw 'Wrong SSH category' }
}
if (Get-LoginReason (Sample-Event 'C:\Windows\other.exe' '0xc0000064')) { throw 'Unrelated event' }
if ((Get-SshReason 'sshd: Failed password for invalid user test') -ne 'INVALID_OR_DISALLOWED_USER') { throw 'Invalid user' }
if ((Get-SshReason 'sshd: Failed password for sample') -ne 'PASSWORD_REJECTED') { throw 'Rejected' }
if (Get-SshReason 'arbitrary output') { throw 'Unfiltered message' }
'PASS read-only SSH diagnostic parser'
