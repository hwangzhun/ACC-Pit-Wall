@echo off
setlocal
set "PITWALL_CHECK=%~f0"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -Command "$src=[IO.File]::ReadAllText($env:PITWALL_CHECK); & ([scriptblock]::Create(($src -split '(?m)^# PowerShell body\r?$',2)[1]))"
pause
exit /b
# PowerShell body
$ErrorActionPreference = 'Stop'
Write-Output 'Pit Wall - read-only SSH login check. No passwords or login attempts.'
Write-Output 'Console identity (local display only, not necessarily your SSH account):'
Write-Output ([Security.Principal.WindowsIdentity]::GetCurrent().Name)
try {
    $user = Get-CimInstance Win32_UserAccount -Filter 'LocalAccount=True' |
        Where-Object { $_.SID -match '-500$' } | Select-Object -First 1
    if ($user) {
        Write-Output ('Built-in local admin: {0}  Disabled={1}  Locked={2}' -f $user.Name,$user.Disabled,$user.Lockout)
    }
} catch { Write-Output 'Local account status unavailable.' }

function Get-LoginReason($event) {
    $fields = @{}
    foreach ($field in ([xml]$event.ToXml()).Event.EventData.Data) {
        $fields[$field.Name] = $field.'#text'
    }
    if ($fields.ProcessName -notmatch '(?i)[\\/]sshd(?:-session|-auth)?\.exe$') { return }
    $reason = @{
        '0xc0000064' = 'UNKNOWN_USER'
        '0xc000006a' = 'BAD_PASSWORD'
        '0xc0000234' = 'ACCOUNT_LOCKED'
        '0xc0000072' = 'ACCOUNT_DISABLED'
        '0xc0000071' = 'PASSWORD_EXPIRED'
        '0xc0000224' = 'MUST_CHANGE_PASSWORD'
        '0xc0000193' = 'ACCOUNT_EXPIRED'
        '0xc000015b' = 'LOGON_TYPE_DENIED'
        '0xc000006d' = 'LOGON_REJECTED'
    }
    foreach ($code in $fields.SubStatus,$fields.Status) {
        if ($code -and $reason.ContainsKey($code)) { return $reason[$code] }
    }
    return 'LOGON_REJECTED'
}

function Get-SshReason($message) {
    switch -Regex ($message) {
        'not allowed|denied by|not listed in' { return 'ACCESS_POLICY' }
        'invalid user' { return 'INVALID_OR_DISALLOWED_USER' }
        'failed password' { return 'PASSWORD_REJECTED' }
        'accepted password' { return 'PASSWORD_ACCEPTED' }
        'maximum authentication attempts' { return 'TOO_MANY_ATTEMPTS' }
    }
}

Write-Output 'Recent SSH events for ALL accounts (server local time, up to 30 minutes).'
Write-Output 'Match the time of your attempt. Other connections may appear here.'
foreach ($log in 'Security','OpenSSH/Operational') {
    $filter = @{LogName=$log;StartTime=(Get-Date).AddMinutes(-30)}
    if ($log -eq 'Security') { $filter.Id = 4625 }
    try {
        $result = @(Get-WinEvent -FilterHashtable $filter -MaxEvents 300 | ForEach-Object {
            $tag = if ($log -eq 'Security') { Get-LoginReason $_ } else { Get-SshReason $_.Message }
            if ($tag) { '{0:yyyy-MM-dd HH:mm:ss}  {1}' -f $_.TimeCreated,$tag }
        } | Select-Object -First 12)
        if ($result.Count) { Write-Output $log; $result } else { Write-Output "$log - no matching events" }
    } catch {
        if ($_.FullyQualifiedErrorId -like 'NoMatchingEventsFound*') { Write-Output "$log - no events" }
        else { Write-Output "$log - unavailable. Run as administrator to read protected logs." }
    }
}
Write-Output 'No events does not prove login succeeded. Share only the relevant reason tag.'
