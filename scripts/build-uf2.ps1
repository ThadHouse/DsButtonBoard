param(
    [ValidateSet("pico1", "pico2")]
    [string]$Board = "pico2",

    [ValidateSet("debug", "release")]
    [string]$Profile = "release"
)

$ErrorActionPreference = "Stop"

if ($Board -eq "pico1") {
    $targetTriple = "thumbv6m-none-eabi"
    $packageName = "pico-controller-pico1"
    $uf2Family = "rp2040"
    $platform = "rp2040"
} else {
    $targetTriple = "thumbv8m.main-none-eabihf"
    $packageName = "pico-controller-pico2"
    $uf2Family = "rp2350-arm-s"
    $platform = "rp2350"
}

$cargoArgs = @("build", "--package", $packageName, "--target", $targetTriple)
if ($Profile -eq "release") {
    $cargoArgs += "--release"
}

& cargo @cargoArgs
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

$elfPath = Join-Path $PSScriptRoot "..\target\$targetTriple\$Profile\$packageName"
$uf2Path = Join-Path $PSScriptRoot "..\target\$targetTriple\$Profile\$packageName.uf2"

& picotool uf2 convert $elfPath -t elf $uf2Path -t uf2 --family $uf2Family --platform $platform
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

Write-Output "Created $uf2Path"
