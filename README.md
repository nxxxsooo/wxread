# wxread

在自己的电脑上，用命令行读取自己的**微信聊天记录**：查询、全文搜索、导出、拆解合并转发、提取附件和图片。附带一个 Agent Skill，Claude Code、Codex、OpenCode 等 AI 工具装上就能用。

> 本项目读取的是微信（WeChat）聊天记录，和「微信读书」没有关系。

*Read your own local WeChat chat history from the command line. macOS (Apple silicon) for daily use; Linux and Windows x64 for compatible offline copies.*

## 让 AI 帮你装

把这段话发给能操作你电脑的 AI：

```text
请按照 https://github.com/nxxxsooo/wxread/blob/main/INSTALL.md 帮我安装 wxread。
需要退出或重启微信、需要我登录的步骤，先停下来告诉我，由我确认后再继续。
不要在对话里显示任何密钥。
```

## 自己动手装

下面是 Mac 的安装方式。Windows x64 请看 [Windows 离线安装与使用](docs/windows.md)。
已安装的 Mac 或 Linux 用户可重新运行 `install.sh` 更新命令；不会自动更新。

```bash
curl -fsSL https://raw.githubusercontent.com/nxxxsooo/wxread/main/install.sh | sh
npx skills@latest add nxxxsooo/wxread --skill wxread -g -y
```

然后按 [INSTALL.md](INSTALL.md) 取一次密钥，之后就可以查询：

```bash
wxread sessions --limit 10
wxread query '联系人或群名' --limit 20
wxread search '关键词'
wxread export '联系人或群名' -o ./chat --all
```

加 `--format json` 输出 JSON。全部命令见 [commands.md](skills/wxread/references/commands.md)。

## 原理

Mac 版微信把聊天记录存在本机的加密数据库里，密钥在微信登录时出现在它的进程中。

1. **取一次密钥**：脚本复制一份微信，只给副本重新签名，在副本登录时记下密钥。`/Applications/WeChat.app` 保持原样，系统完整性保护（SIP）保持开启。
2. **之后直接读文件**：wxread 用密钥以只读方式打开数据库，微信可以照常运行。

wxread 不发消息，不操作微信界面，也不上传数据。你让 AI 读取聊天内容时，这些内容会进入该 AI 服务的对话。

## 支持范围

| 环境 | 能做什么 |
|---|---|
| macOS，Apple 芯片，微信 4.1 及以上 | 取密钥、读取、导出 |
| Linux x86_64 / arm64 | 读取从 Mac 同步过来的数据库，见 [服务器读取](docs/server.md) |
| Intel Mac | 没有预编译包，可从源码编译，未测试 |
| Windows x64（MSVC） | 读取手动提供的兼容离线副本；见 [Windows 指南](docs/windows.md) |

只能读到本机已有或已复制到本机的记录；只存在手机里的消息读不到。

## 从源码编译

需要 Rust；Linux 还需要 `libclang-dev`。

```bash
cargo build --release -p wxread
```

## 使用范围

只用于读取你本人账号的数据。聊天记录里有其他人的隐私，导出和分享前请自行判断。本项目与腾讯没有关系。

## 致谢和许可

基于 [pandorafuture/wx-cli](https://github.com/pandorafuture/wx-cli) 修改，MIT 许可。来源说明见 [NOTICE.md](NOTICE.md)。
