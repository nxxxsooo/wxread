# Windows x64：安装与离线使用

Windows 版 `wxread.exe` 使用 x64 MSVC 构建，只支持读取你手动提供的兼容离线副本。它沿用已有的 macOS 4.1.x 数据库格式和查询逻辑。Windows 微信生成的数据库没有经过兼容性验证；也不支持从正在运行的微信读取数据、自动寻找账号、取密钥、`watch` 或在 Windows 上运行 `server`。

## 安装

从 [GitHub Releases](https://github.com/nxxxsooo/wxread/releases) 下载 `wxread-x86_64-pc-windows-msvc.zip` 及同名的 `.zip.sha256` 文件（从 v0.2.0 起提供）。从旧版升级时同样先校验下载，再解压覆盖程序和脚本；不会自动更新。

在下载目录打开 PowerShell，核对 SHA-256，再解压：

```powershell
$zip = 'wxread-x86_64-pc-windows-msvc.zip'
$expected = (Get-Content -LiteralPath "$zip.sha256") -split '\s+'
if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ine $expected[0]) {
    throw "SHA-256 mismatch: $zip"
}
$installDir = "$env:LOCALAPPDATA\Programs\wxread"
Expand-Archive -LiteralPath $zip -DestinationPath $installDir -Force
$wxread = Join-Path $installDir 'wxread.exe'
& $wxread --help
& $wxread status
```

### 在 Windows PowerShell 5.1 中读取 JSON

旧版 Windows PowerShell 可能按当前控制台代码页读取程序的 UTF-8 输出，导致中文路径变成乱码。使用 ZIP 里的 `wxread-utf8.ps1`，把它和 `wxread.exe` 放在同一目录：

```powershell
$wxreadUtf8 = Join-Path $installDir 'wxread-utf8.ps1'
$paths = & $wxreadUtf8 paths --json | ConvertFrom-Json
$paths.config_dir
```

脚本只在命令运行期间使用 UTF-8，结束后恢复控制台输出编码。如果环境不允许运行脚本，可以直接在当前 PowerShell 窗口运行同样的设置：

```powershell
$previousEncoding = [Console]::OutputEncoding
try {
    [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
    $paths = & $wxread paths --json | ConvertFrom-Json
} finally {
    [Console]::OutputEncoding = $previousEncoding
}
$paths.config_dir
```

PowerShell 7 可以直接运行 `& $wxread paths --json | ConvertFrom-Json`。

`paths` 显示实际使用的位置：配置在 `%APPDATA%\wxread`，缓存和运行数据在 `%LOCALAPPDATA%\wxread` 下。`status` 只显示离线模式和路径，不检查微信进程、安装或账号。语音转码与部分图片转码还需要自行安装 FFmpeg 并加入 `PATH`。

## 指定离线副本

将你有权读取的兼容数据放在单独的账号目录中，保留目录名及内部结构。`--data-dir` 指向直接包含 `db_storage` 的目录；数据库如果需要密钥，请使用你已经持有的对应密钥或自己的 `keys.toml`（位置见 `paths --json`）。`keys.toml` 中的账号名应与目录名一致。

```powershell
$copy = 'D:\Offline copies\account'
& $wxread sessions --no-server --data-dir $copy --limit 10
& $wxread query '联系人或群名' --no-server --data-dir $copy --limit 20
```

以上命令不会启动服务器。Windows 默认使用本地查询；`--no-server` 也会阻止环境变量里设置的远程连接。

## 从源码构建

在 x64 的 Visual Studio 2022 开发者环境中，安装 C++ 桌面开发工具、Windows SDK、Rust 1.100.1 MSVC、LLVM（含 `libclang.dll`）和 Strawberry Perl。确保 `perl.exe` 在 `PATH` 中；NASM 可用于构建 OpenSSL 的汇编实现。在仓库根目录运行：

```powershell
$env:LIBCLANG_PATH = "$env:ProgramFiles\LLVM\bin"
rustup toolchain install 1.100.1-x86_64-pc-windows-msvc --profile minimal
cargo +1.100.1-x86_64-pc-windows-msvc build --release --locked --target x86_64-pc-windows-msvc -p wxread
```

产物在 `target\x86_64-pc-windows-msvc\release\wxread.exe`。
