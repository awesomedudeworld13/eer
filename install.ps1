# Installs Eer for this user on Windows, or brings it up to date. Nothing needs administrator rights.
#
#   powershell -ExecutionPolicy Bypass -File install.ps1
#
# It gets eer.exe, and the C compiler that Eer needs (llvm-mingw, about 190 MB) if there is none yet.
# EER_HOME is the folder for both (default: %LOCALAPPDATA%\Eer). EER_NO_PATH=1 leaves the settings of
# the user alone. EER_URL is another place, or a folder, to get eer.exe from.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue' # it would make downloads many times slower
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$repository = 'awesomedudeworld13/eer'
$llvm = 'llvm-mingw-20261215-ucrt-x86_64'
$llvmUrl = "https://github.com/mstorsjo/llvm-mingw/releases/download/20261215/$llvm.zip"
$llvmHash = '3a8a99a53ba23f48e8f9c41214e3170a97aeb1b0b7d9dd2eb4e2c514669a2797'

function Test-Command($name) { [bool](Get-Command $name -ErrorAction SilentlyContinue) }

function Get-Eer($file, $to) {
    if ($env:EER_URL -and (Test-Path $env:EER_URL)) {
        Copy-Item (Join-Path $env:EER_URL $file) $to
        return
    }
    if (-not $env:EER_URL -and (Test-Command gh)) {
        # This also works as long as the repository is private.
        gh release download latest -R $repository -p $file -D (Split-Path $to) --clobber
        if ($LASTEXITCODE -eq 0) { return }
    }
    $url = if ($env:EER_URL) { $env:EER_URL } else { "https://github.com/$repository/releases/download/latest" }
    try { Invoke-WebRequest "$url/$file" -OutFile $to -UseBasicParsing }
    catch { throw "cannot download $file. If the repository is private, get GitHub's program gh, run 'gh auth login', and try again" }
}

function Test-Hash($file, $hash) {
    if ((Get-FileHash $file -Algorithm SHA256).Hash -ne $hash) { throw "the download $file is damaged; please try again" }
}

# Moves a new folder or file to the place of an old one. Windows does not replace a program that is
# running, but it can be renamed.
function Set-Place($new, $place) {
    $old = "$place.old"
    if (Test-Path $old) { Remove-Item $old -Recurse -Force -ErrorAction SilentlyContinue }
    if (Test-Path $place) { Move-Item $place $old -Force }
    Move-Item $new $place
    if (Test-Path $old) { Remove-Item $old -Recurse -Force -ErrorAction SilentlyContinue }
}

function Install-Eer {
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'Eer needs Windows with 64 bits' }
    $place = if ($env:EER_HOME) { $env:EER_HOME } else { Join-Path $env:LOCALAPPDATA 'Eer' }
    $bin = Join-Path $place 'bin'
    $work = Join-Path $place 'new'
    if (Test-Path $work) { Remove-Item $work -Recurse -Force }
    New-Item -ItemType Directory -Force $bin, $work | Out-Null
    try {
        Write-Host 'Downloading Eer ...'
        $file = 'eer-x86_64-windows.exe'
        Get-Eer $file (Join-Path $work $file)
        Get-Eer "$file.sha256" (Join-Path $work "$file.sha256")
        Test-Hash (Join-Path $work $file) ((Get-Content (Join-Path $work "$file.sha256") -Raw).Trim() -split '\s+')[0]
        Set-Place (Join-Path $work $file) (Join-Path $bin 'eer.exe')

        $compiler = Join-Path $place 'llvm'
        $mark = Join-Path $compiler 'eer-version.txt'
        if (-not ((Test-Path $mark) -and (Get-Content $mark -Raw).Trim() -eq $llvm)) {
            Write-Host 'Downloading the C compiler that Eer needs (190 MB) ...'
            $zip = Join-Path $work 'llvm.zip'
            Invoke-WebRequest $llvmUrl -OutFile $zip -UseBasicParsing
            Test-Hash $zip $llvmHash
            Write-Host 'Unpacking it ...'
            # Much faster than Expand-Archive. Every Windows since 2018 has it.
            $tar = Join-Path $env:SystemRoot 'System32\tar.exe'
            if (Test-Path $tar) {
                & $tar -xf $zip -C $work
                if ($LASTEXITCODE -ne 0) { throw 'cannot unpack the C compiler' }
            } else { Expand-Archive $zip $work }
            Set-Content (Join-Path $work "$llvm\eer-version.txt") $llvm
            Set-Place (Join-Path $work $llvm) $compiler
        }

        $hello = Join-Path $work 'hello.eer'
        [IO.File]::WriteAllText($hello, 'void main() { print("Eer works."); }')
        & (Join-Path $bin 'eer.exe') run $hello
        if ($LASTEXITCODE -ne 0) { throw 'a first program does not run' }
    } finally {
        Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
    }

    Write-Host "Installed $(& (Join-Path $bin 'eer.exe') --version) in $bin"
    $isNew = $false
    $path = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not $env:EER_NO_PATH -and -not (($path -split ';') -contains $bin)) {
        [Environment]::SetEnvironmentVariable('Path', "$bin;$path", 'User')
        $env:Path = "$bin;$env:Path"
        $isNew = $true
    }
    Write-Host ''
    if ($isNew) { Write-Host 'Added it to PATH. Other terminals that are open have to be opened again.' }
    Write-Host 'Try it: put this into hello.eer, and run: eer hello.eer'
    Write-Host '    void main() { print("Hello!"); }'
}

Install-Eer
