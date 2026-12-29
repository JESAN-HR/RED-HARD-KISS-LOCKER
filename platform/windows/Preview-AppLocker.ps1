#Requires -Version 5.1
#Requires -RunAsAdministrator
# Read-only administrator review. No Set-AppLockerPolicy, service changes or persistent policy writes.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$target = 'C:\RHK-Lab\sample.exe'
$account = Get-LocalUser -Name 'RHKGuest'
$admins = Get-LocalGroupMember -SID 'S-1-5-32-544'
if ($admins.SID.Value -contains $account.SID.Value) { throw 'Use a separate non-administrator test account.' }
$file = Get-Item -LiteralPath $target
if ($file.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Use a regular lab fixture.' }
$effective = Get-AppLockerPolicy -Effective
[xml]$candidate = Get-AppLockerPolicy -Effective -Xml
$exe = $candidate.SelectSingleNode('/AppLockerPolicy/RuleCollection[@Type="Exe"]')
if (!$exe -or !$exe.SelectSingleNode('*[@Action="Allow"]')) {
    throw 'No existing executable allow baseline. Adding a first rule risks implicit denial. No changes made.'
}
$sid = $account.SID.Value
[xml]$proposal = @"
<FilePathRule Id="$(New-Guid)" Name="RHK lab sample only" Description="Preview only" UserOrGroupSid="$sid" Action="Deny">
  <Conditions><FilePathCondition Path="$target" /></Conditions>
</FilePathRule>
"@
[void]$exe.AppendChild($candidate.ImportNode($proposal.DocumentElement,$true))
$exe.SetAttribute('EnforcementMode','AuditOnly')
Write-Output 'Effective decision before preview'
Test-AppLockerPolicy -PolicyObject $effective -Path $target -User $sid
Write-Output 'Proposed rule for audit review only'
Write-Output $proposal.OuterXml
# Test-AppLockerPolicy expects a file for XML. Simulate the candidate locally and
# remove the short-lived file even on failure. Do not export effective policy.
$temp = New-TemporaryFile
try {
    $candidate.Save($temp.FullName)
    Test-AppLockerPolicy -XmlPolicy $temp.FullName -Path $target -User $sid
} finally { Remove-Item -LiteralPath $temp.FullName }
Write-Output 'No local policy has been installed. Do not deploy a merged effective policy.'
