# One-command install of the delivering-tickets skill (Windows PowerShell 5.1+ / PowerShell 7+).
#   irm <raw>/install.ps1 | iex                                       # global: every project on this machine
#   & ([scriptblock]::Create((irm <raw>/install.ps1))) -Project       # this project only (run from its root)
#   & ([scriptblock]::Create((irm <raw>/install.ps1))) -Project -Dir C:\path\to\project
#   ... -DryRun                                                       # fetch the skill and dt, then print the plan only
# With `| iex` no parameters can be passed: set $env:DT_SCOPE = 'project' first instead.
# Env: DT_REPO (git URL), DT_REF (branch or tag, default main), DT_RELEASE_BASE (mirror of the release downloads).
param(
  [switch]$Project,
  [string]$Dir = (Get-Location).Path,
  [switch]$DryRun
)

# Wrapped in a function so `throw` stops the install without closing the shell that ran `iex`.
function Install-DeliveringTickets {
  param([bool]$ProjectScope, [string]$ProjectDir, [bool]$PlanOnly)
  $ErrorActionPreference = 'Stop'
  # Native programs report by exit code; a line on stderr must not stop the script.
  $PSNativeCommandUseErrorActionPreference = $false
  $repo = if ($env:DT_REPO) { $env:DT_REPO } else { 'https://github.com/LuongCongThanh/delivery-ticket.git' }
  $ref = if ($env:DT_REF) { $env:DT_REF } else { 'main' }
  $site = $repo -replace '\.git$', ''
  $releases = if ($env:DT_RELEASE_BASE) { $env:DT_RELEASE_BASE } else { "$site/releases/download" }
  $name = 'delivering-tickets'

  if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw 'delivering-tickets: git is required' }

  # gh reads a private repo that curl cannot.
  function Get-ReleaseFile([string]$Version, [string]$File, [string]$Target) {
    # Windows PowerShell turns redirected stderr lines into errors.
    $ErrorActionPreference = 'Continue'
    & curl.exe -fsL -o $Target "$releases/v$Version/$File"
    if ($LASTEXITCODE -eq 0) { return $true }
    if ($env:DT_RELEASE_BASE -or -not (Get-Command gh -ErrorAction SilentlyContinue)) { return $false }
    & gh release download "v$Version" --repo $site --pattern $File --output $Target --clobber 2>&1 | Out-Null
    return $LASTEXITCODE -eq 0
  }
  function Get-Sum([string]$File) {
    $stream = [IO.File]::OpenRead($File)
    try { return ([BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($stream)) -replace '-', '').ToLowerInvariant() }
    finally { $stream.Dispose() }
  }
  # bin\dt.exe of the skill: the release binary for this machine, or a build from source when there is none.
  function Install-Dt([string]$Skill) {
    $version = (Get-Content -LiteralPath (Join-Path $Skill 'SKILL.md') | Select-String '^version: *(\S+)' | Select-Object -First 1).Matches[0].Groups[1].Value
    $cpu = if ($env:PROCESSOR_IDENTIFIER -like 'ARM*') { 'arm64' } else { 'x64' }
    $asset = "dt-windows-$cpu.exe"
    $bin = Join-Path $Skill 'bin'
    $exe = Join-Path $bin 'dt.exe'
    $tmp = Join-Path $bin "new.$PID"
    New-Item -ItemType Directory -Force -Path $tmp | Out-Null
    try {
      $sums = Join-Path $tmp 'SHA256SUMS'
      $new = Join-Path $tmp 'dt.exe'
      if (Get-ReleaseFile $version 'SHA256SUMS' $sums) {
        $sum = Get-Content -LiteralPath $sums | Where-Object { $_ -match "^([0-9a-f]{64}) [ *]$([regex]::Escape($asset))$" } | ForEach-Object { $Matches[1] }
        if (-not $sum) { throw "delivering-tickets: release v$version has no $asset" }
        if ((Test-Path -LiteralPath $exe) -and (Get-Sum $exe) -eq $sum) {
          Write-Host "DT $version is up to date"
        } else {
          Write-Host "DOWNLOAD $asset $version"
          if (-not (Get-ReleaseFile $version $asset $new)) { throw "delivering-tickets: cannot download $asset of release v$version" }
          if ((Get-Sum $new) -ne $sum) { throw "delivering-tickets: $asset does not match the checksum of release v${version}: nothing was installed" }
          Move-Item -Force -LiteralPath $new -Destination $exe
        }
        Move-Item -Force -LiteralPath $sums -Destination (Join-Path $bin 'SHA256SUMS')
      } elseif (Get-Command cargo -ErrorAction SilentlyContinue) {
        Write-Host "BUILD dt $version (release v$version cannot be downloaded)"
        $target = Join-Path $Skill 'rust\target'
        & cargo build --quiet --release --locked --manifest-path (Join-Path $Skill 'rust\Cargo.toml') --target-dir $target
        if ($LASTEXITCODE -ne 0) { throw 'delivering-tickets: cargo build failed' }
        Remove-Item -Force -ErrorAction Ignore -LiteralPath (Join-Path $bin 'SHA256SUMS')
        Copy-Item -LiteralPath (Join-Path $target 'release\dt.exe') -Destination $new
        Move-Item -Force -LiteralPath $new -Destination $exe
      } else {
        throw "delivering-tickets: cannot download release v$version from $releases, and there is no Rust toolchain to build it: check the connection and your access to the repo, or install Rust (https://rustup.rs), then rerun"
      }
    } finally { Remove-Item -Recurse -Force -LiteralPath $tmp }
    return $exe
  }

  if ($ProjectScope) {
    if (-not (Test-Path -LiteralPath $ProjectDir -PathType Container)) { throw "delivering-tickets: project folder not found: $ProjectDir" }
    $ProjectDir = (Resolve-Path -LiteralPath $ProjectDir).Path
    $dest = Join-Path $ProjectDir ".agents\skills\$name"
  } else {
    $base = if ($env:DT_HOME) { $env:DT_HOME } else { $HOME }
    $dest = Join-Path $base ".agents\skills\$name"
  }

  if (Test-Path -LiteralPath (Join-Path $dest '.git')) {
    Write-Host "UPDATE $dest"
    git -C $dest pull --ff-only --quiet
    if ($LASTEXITCODE -ne 0) { throw 'delivering-tickets: git pull failed' }
  } elseif (Test-Path -LiteralPath $dest) {
    throw "delivering-tickets: $dest exists and is not a git clone of the skill: move it aside, then rerun"
  } else {
    Write-Host "CLONE $repo ($ref) -> $dest"
    New-Item -ItemType Directory -Force -Path (Split-Path $dest) | Out-Null
    git clone --quiet --depth 1 --branch $ref $repo $dest
    if ($LASTEXITCODE -ne 0) { throw 'delivering-tickets: git clone failed' }
  }
  $dt = Install-Dt $dest

  $installArgs = @('install')
  if (-not $PlanOnly) { $installArgs += '--apply' }
  if ($ProjectScope) { $installArgs += @('--project', '--dir', $ProjectDir) }
  & $dt @installArgs
  if ($LASTEXITCODE -ne 0) { throw 'delivering-tickets: dt install failed' }

  $scope = if ($ProjectScope) { 'project' } else { 'global' }
  if ($PlanOnly) { Write-Host "DRY RUN ($scope): skill and dt fetched, nothing linked or installed. Rerun without -DryRun to apply." }
  else { Write-Host "DONE ($scope). Restart your agent session so it loads the skill." }
}

Install-DeliveringTickets -ProjectScope ($Project -or $env:DT_SCOPE -eq 'project') -ProjectDir $Dir -PlanOnly ([bool]$DryRun)
