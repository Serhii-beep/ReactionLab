param(
    [Parameter(Mandatory = $true)][ValidateSet('win-x64', 'linux-x64')][string]$Runtime,
    [Parameter(Mandatory = $true)][string]$Stage
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$stagePath = (New-Item -ItemType Directory -Force $Stage).FullName
$desktop = Split-Path $PSScriptRoot -Parent
$repository = Split-Path $desktop -Parent
$windows = $Runtime -eq 'win-x64'
$executable = if ($windows) { 'reaction-lab.exe' } else { 'reaction-lab' }
$engine = if ($windows) { 'ReactionLab.Chemistry.Native.dll' } else { 'ReactionLab.Chemistry.Native.so' }
$target = if ($windows) { 'x86_64-pc-windows-msvc' } else { 'x86_64-unknown-linux-gnu' }
$engineProject = Join-Path $repository 'src/Chemistry/ReactionLab.Chemistry.Native'
$scratch = Join-Path ([System.IO.Path]::GetTempPath()) "reactionlab-$Runtime"
$crates = Join-Path $scratch 'crates.txt'

New-Item -ItemType Directory -Force $scratch | Out-Null
Push-Location $desktop

try {
    cargo build --release --locked --package reaction-lab
    $targetDirectory = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
    cargo about generate --locked --target $target --config about.toml --manifest-path app/Cargo.toml --output-file $crates about.hbs
}
finally {
    Pop-Location
}

dotnet publish $engineProject --configuration Release --runtime $Runtime --output (Join-Path $scratch 'engine')
$runtimeVersion = dotnet msbuild $engineProject -getProperty:BundledNETCoreAppPackageVersion
$runtimePack = Join-Path $HOME ".nuget/packages/microsoft.netcore.app.runtime.nativeaot.$Runtime/$runtimeVersion"

Copy-Item (Join-Path $targetDirectory "release/$executable") $stagePath
Copy-Item (Join-Path $scratch "engine/$engine") $stagePath
Copy-Item (Join-Path $repository 'LICENSE') (Join-Path $stagePath 'LICENSE.txt')

$notices = @(
    'ReactionLab includes software from other projects. Their notices follow: code ported into the app, its fonts and icons, the installers and the updater, the .NET runtime inside the chemistry engine, and the Rust crates the app is built on.',
    (Get-Content (Join-Path $desktop 'render/THIRD-PARTY-NOTICES.md') -Raw),
    (Get-Content (Join-Path $desktop 'ui/THIRD-PARTY-NOTICES.md') -Raw),
    (Get-Content (Join-Path $PSScriptRoot 'INSTALLER-NOTICES.md') -Raw),
    "The chemistry engine, ReactionLab.Chemistry.Native, contains the .NET runtime $runtimeVersion, which carries this license:",
    (Get-Content (Join-Path $runtimePack 'LICENSE.TXT') -Raw),
    (Get-Content (Join-Path $runtimePack 'THIRD-PARTY-NOTICES.TXT') -Raw),
    (Get-Content $crates -Raw)
)

Set-Content -Path (Join-Path $stagePath 'THIRD-PARTY-NOTICES.txt') -Value ($notices -join "`n`n$('=' * 80)`n`n") -Encoding utf8NoBOM
