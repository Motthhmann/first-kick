# Builds the release and lays it out in dist\, ready to upload.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Set-Location $root
$version = [regex]::Match((Get-Content src\version.rs -Raw), 'GAME_VERSION: &str = "([^"]+)"').Groups[1].Value
# The C runtime goes inside the exe, so players need nothing installed. Paths on this
# computer, which hold the user name, are rewritten so they do not ship in the exe.
$flags = @('-C', 'target-feature=+crt-static',
    "--remap-path-prefix=$env:USERPROFILE=~", "--remap-path-prefix=$root=.")
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$target = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).target_directory

$folder = Join-Path $root 'dist\FirstKick'
New-Item -ItemType Directory -Force "$folder\licences" | Out-Null
Copy-Item "$target\release\five_a_side_roguelite.exe" "$folder\FirstKick.exe" -Force
Copy-Item assets\licences\* "$folder\licences" -Force
Copy-Item LICENSE "$folder\LICENSE.txt" -Force
Set-Content "$folder\README.txt" -Encoding utf8 -Value @"
First Kick $version

Run FirstKick.exe. Nothing to install.
If Windows warns about an unknown publisher: More info, then Run anyway.
Controls and rules are under Help in the main menu.

Made by motthhmann (github.com/motthhmann), with the support of Claude by Anthropic.
Free and open source under the MIT licence.
"@

$zip = Join-Path $root "dist\FirstKick-$version-windows.zip"
# Windows' own tar: Compress-Archive writes backslashes into the zip.
& "$env:SystemRoot\System32\tar.exe" -a -c -f $zip -C (Join-Path $root 'dist') FirstKick
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Host "Game:  $folder\FirstKick.exe"
Write-Host "Zip:   $zip"
