# 编译并可选运行 GPUI 桌面客户端（自动复用本机 GNU+Zig+FXC 工具链，无需额外安装 Visual Studio C++）。
[CmdletBinding()]
param(
    [switch]$DebugBuild,
    [switch]$Run,
    [switch]$Offline,
    [string]$ToolchainRoot = 'D:\Users\lee\Downloads\LayoutService\build'
)
$ErrorActionPreference = 'Stop'

$clientDir = $PSScriptRoot
$repoRoot = (Resolve-Path (Join-Path $clientDir '..')).Path
$env:CARGO_TARGET_DIR = Join-Path $clientDir 'target'

$localBin = Join-Path $ToolchainRoot 'rust-local\bin'
if (Test-Path (Join-Path $localBin 'cargo.exe')) {
    $gnu = Join-Path $ToolchainRoot 'rust-local\lib\rustlib\x86_64-pc-windows-gnu'
    $zig = Join-Path $ToolchainRoot 'zig\ziglang'
    $env:Path = "$localBin;$gnu\bin;$gnu\bin\self-contained;$zig;$env:Path"
    $env:CARGO_HOME = Join-Path $ToolchainRoot 'cargo'
    $env:ZIG_GLOBAL_CACHE_DIR = Join-Path $ToolchainRoot 'zig-cache'
    $env:ZIG_LOCAL_CACHE_DIR = Join-Path $ToolchainRoot 'zig-local'
    $env:CC = "zig clang -target x86_64-windows-gnu -isystem $zig\lib\include -isystem $zig\lib\libc\include\any-windows-any"
    $env:AR = Join-Path $localBin 'ar.exe'
    $env:CRATE_CC_NO_DEFAULTS = '1'
    $env:CFLAGS = '-O2'
    $lib = Join-Path $gnu 'lib\self-contained\libktmw32.a'
    if (-not (Test-Path $lib)) {
        & dlltool -m i386:x86-64 -d (Join-Path $zig 'lib\libc\mingw\lib-common\ktmw32.def') -l $lib
        if ($LASTEXITCODE) { throw '生成 ktmw32 导入库失败' }
    }
} elseif (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "未找到 cargo，请安装 Rust 或通过 -ToolchainRoot 指定工具链目录（当前：$ToolchainRoot）。"
}

$fxc = Join-Path $ToolchainRoot 'sdk\c\bin\10.0.26100.0\x64\fxc.exe'
if (-not $env:GPUI_FXC_PATH -and (Test-Path $fxc)) {
    $env:GPUI_FXC_PATH = $fxc
}

$flags = @('--manifest-path', (Join-Path $clientDir 'Cargo.toml'), '-j', '4')
if (-not $DebugBuild) { $flags += '--release' }
if ($Offline) { $flags += '--offline' }

$link = @()
if ((rustc -vV) -match 'host: x86_64-pc-windows-gnu') {
    $link = @('--', '-C', 'linker=rust-lld', '-C', 'linker-flavor=ld.lld', '-C', 'link-arg=-m', '-C', 'link-arg=i386pep')
}

cargo rustc @flags @link
if ($LASTEXITCODE) { throw 'GPUI 客户端编译失败' }

$profile = if ($DebugBuild) { 'debug' } else { 'release' }
$exe = Join-Path $env:CARGO_TARGET_DIR "$profile\mockup-studio.exe"
$distDir = Join-Path $repoRoot 'dist'
New-Item -ItemType Directory -Path $distDir -Force | Out-Null
$outExe = Join-Path $distDir 'mockup-studio.exe'
Copy-Item -LiteralPath $exe -Destination $outExe -Force
Write-Output "Built: $outExe"

if ($Run) {
    Start-Process -FilePath $outExe -WorkingDirectory $distDir
}
