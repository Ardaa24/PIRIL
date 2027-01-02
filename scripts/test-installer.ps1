# Kurulum paketini temiz bir makinede dener: sessizce kurar, açar, kaldırır.
# Bilgisayara gerçekten kurulum yaptığı için yalnızca CI'da çalışır.
param(
    [Parameter(Mandatory)] [string] $Installer,
    [Parameter(Mandatory)] [string] $Version
)

$ErrorActionPreference = 'Stop'
if ($env:CI -ne 'true') { throw 'Bu betik yalnızca CI içindir; bilgisayara kurulum yapar.' }

$installDir = Join-Path $env:LOCALAPPDATA 'Piril'
$exe = Join-Path $installDir 'piril.exe'
$uninstaller = Join-Path $installDir 'uninstall.exe'
$uninstallKeys = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'

function Assert-True([bool] $Condition, [string] $Message) {
    if (-not $Condition) { throw "Başarısız: $Message" }
    Write-Host "Tamam: $Message"
}

function Wait-Until([scriptblock] $Condition, [int] $Seconds) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        if (& $Condition) { return $true }
        Start-Sleep -Milliseconds 250
    }
    return $false
}

function Get-InstalledEntry {
    Get-ItemProperty $uninstallKeys -ErrorAction SilentlyContinue |
        Where-Object { $_.PSObject.Properties['DisplayName'] -and $_.DisplayName -eq 'Piril' }
}

$setup = Start-Process $Installer -ArgumentList '/S' -Wait -PassThru
Assert-True ($setup.ExitCode -eq 0) 'kurulum hatasız bitti'
Assert-True (Test-Path $exe) 'program kullanıcının klasörüne kuruldu'
Assert-True (Test-Path (Join-Path $installDir 'THIRD-PARTY-NOTICES.txt')) 'lisans bildirimleri kuruldu'
Assert-True ((Get-InstalledEntry).DisplayVersion -eq $Version) "yüklü uygulamalarda sürüm $Version"

$app = Start-Process $exe -PassThru
$opened = Wait-Until { $app.Refresh(); $app.HasExited -or $app.MainWindowTitle -eq 'Pırıl' } 60
Assert-True ($opened -and -not $app.HasExited) 'uygulama penceresi açıldı'
Stop-Process -Id $app.Id -Force
$app.WaitForExit()

Start-Process $uninstaller -ArgumentList '/S' -Wait
Assert-True (Wait-Until { -not (Test-Path $exe) } 60) 'program kaldırıldı'
Assert-True (Wait-Until { $null -eq (Get-InstalledEntry) } 30) 'yüklü uygulamalar kaydı silindi'
