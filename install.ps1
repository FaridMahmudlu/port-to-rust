<#
.SYNOPSIS
  Install the port-to-rust skill for AI coding agents on Windows.
.EXAMPLE
  ./install.ps1                       # current project, all agents
  ./install.ps1 -Global               # current user
  ./install.ps1 -Agent claude,codex   # specific agents
  ./install.ps1 -Uninstall
#>
param(
  [string]$Project = (Get-Location).Path,
  [switch]$Global,
  [ValidateSet('all','universal','claude','codex','cursor','gemini','copilot')]
  [string[]]$Agent = @('all'),
  [switch]$AgentsMd,
  [switch]$Uninstall
)
$ErrorActionPreference = 'Stop'
$Skill = 'port-to-rust'
$Src = Join-Path $PSScriptRoot "skills\$Skill"
if (-not (Test-Path (Join-Path $Src 'SKILL.md'))) { throw "SKILL.md not found under $Src" }
$Base = if ($Global) { $HOME } else { (Resolve-Path $Project).Path }

$dirs = @()
foreach ($a in $Agent) {
  switch ($a) {
    'all'     { $dirs += '.agents\skills', '.claude\skills' }
    'claude'  { $dirs += '.claude\skills' }
    'copilot' { $dirs += $(if ($Global) { '.copilot\skills' } else { '.github\skills' }) }
    default   { $dirs += '.agents\skills' }   # universal, codex, cursor, gemini
  }
}
$dirs = $dirs | Select-Object -Unique

foreach ($d in $dirs) {
  $dest = Join-Path (Join-Path $Base $d) $Skill
  if (Test-Path $dest) { Remove-Item -Recurse -Force $dest }
  if ($Uninstall) { Write-Host "removed $dest"; continue }
  New-Item -ItemType Directory -Force -Path (Split-Path $dest) | Out-Null
  Copy-Item -Recurse $Src $dest   # copies (symlinks need admin rights on Windows)
  Write-Host "installed $dest"
}

if ($AgentsMd -and -not $Global -and -not $Uninstall) {
  $md = Join-Path $Base 'AGENTS.md'
  if (-not ((Test-Path $md) -and (Select-String -Path $md -Pattern 'port-to-rust' -Quiet))) {
    Add-Content $md "`n## Porting to Rust`nWhen asked to port, migrate, rewrite, or convert code to Rust, read and follow`n``.agents/skills/port-to-rust/SKILL.md`` and the files it references."
    Write-Host "updated $md"
  }
}
Write-Host 'done. Restart your agent session so it discovers the skill.'
