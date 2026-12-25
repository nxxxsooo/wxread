# 安装 wxread

这份文档写给执行安装的 AI，也可以自己照着做。以下步骤适用于 Apple 芯片的 Mac；Windows x64 请看 [Windows 离线安装与使用](docs/windows.md)。

**给 AI 的规则**

- 标有「需要用户」的步骤，先说明会发生什么，等用户同意再执行。
- 不显示密钥、`keys.toml` 或 `capture.jsonl` 的内容。
- 不关闭 SIP，不给 `/Applications/WeChat.app` 重新签名，不使用 `wxread key extract` 和 `wxread key scan`。

## 1. 检查环境

```bash
uname -sm                 # 应为 Darwin arm64
python3 --version         # 3.9 或更新，取密钥时使用
defaults read /Applications/WeChat.app/Contents/Info CFBundleShortVersionString   # 4.1 或更新
```

## 2. 安装命令和 Skill

```bash
curl -fsSL https://raw.githubusercontent.com/nxxxsooo/wxread/main/install.sh | sh
npx skills@latest add nxxxsooo/wxread --skill wxread -g -y
~/.local/bin/wxread --version
```

`npx` 需要 Node.js。没有 Node.js 时，克隆仓库，把 `skills/wxread` 复制到 AI 工具的 skills 目录。

如果提示找不到 `wxread`，把 `~/.local/bin` 加进 `PATH`。

## 3. 允许读取微信数据（需要用户）

```bash
wxread status
```

如果显示 `access denied`，错误信息会写出要授权的应用。请用户打开「系统设置 → 隐私与安全性 → 完全磁盘访问权限」，给该应用授权并重启它，再运行一次 `wxread status`。

## 4. 取密钥（需要用户）

先告诉用户：微信会退出，随后打开一个微信副本，可能需要在副本里重新登录；完成后副本关闭，原来的微信重新打开。整个过程最多两分钟左右。

```bash
SKILL="$HOME/.agents/skills/wxread"      # 按实际安装位置调整
RT="$HOME/Library/Application Support/wxread"
mkdir -p "$RT" && chmod 700 "$RT"
python3 -m venv "$RT/venv"
"$RT/venv/bin/pip" install -r "$SKILL/scripts/requirements.txt"
"$RT/venv/bin/python" "$SKILL/scripts/capture.py" --restart-wechat
```

看到 `key saved` 就成功了。失败时查看 [capture.md](skills/wxread/references/capture.md)。

## 5. 验证

```bash
wxread status                                   # 账号后面应显示 key ✅
wxread sessions --no-server --limit 1 > /dev/null && echo OK
```

图片（wxgf 格式）和语音转换需要 ffmpeg：`brew install ffmpeg`。

## 卸载

```bash
rm ~/.local/bin/wxread
rm -r ~/Library/Application\ Support/wxread ~/Library/Caches/wxread ~/Library/Logs/wxread
```

第二条会删除已保存的密钥和放在该目录下的导出文件。
