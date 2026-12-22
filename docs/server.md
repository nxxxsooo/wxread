# 在服务器上读取历史记录

适合 Mac 不常开、但偶尔要在别的机器上查历史的情况。Mac 把加密数据库推到自己的服务器，服务器上的 wxread 直接读取，不需要登录微信。

服务器能读到的内容截止到最后一次同步。Mac 关机期间的新消息，要等 Mac 开机、微信收到消息并再次同步后才有。

**安全**：服务器上同时有数据库和密钥，等于有全部聊天明文。只使用自己独占、磁盘加密、不对公网开放的机器。

## 1. 服务器：安装

```bash
curl -fsSL https://raw.githubusercontent.com/nxxxsooo/wxread/main/install.sh | sh
mkdir -p ~/.config/wxread ~/wechat && chmod 700 ~/.config/wxread ~/wechat
```

## 2. Mac：复制密钥

```bash
scp ~/Library/Application\ Support/wxread/config/keys.toml 服务器:.config/wxread/keys.toml
ssh 服务器 chmod 600 .config/wxread/keys.toml
```

重新取过密钥后要再复制一次。

## 3. Mac：同步数据库

```bash
scripts/push-snapshot.sh <账号目录> 服务器:wechat
```

`<账号目录>` 是 `~/Library/Containers/com.tencent.xinWeChat/Data/Documents/xwechat_files/` 下带 `db_storage` 的那个文件夹。脚本先在本机克隆一份数据库再上传，缩短微信写入造成不一致的时间窗口。如果某次读取报数据库损坏，重新同步一次。

脚本只同步数据库，不包含图片、语音和文件。

需要定时运行时，用 launchd 或 cron 调用它，并给对应的程序完全磁盘访问权限。

## 4. 服务器：读取

```bash
wxread sessions -d ~/wechat/<账号目录名> --no-server --limit 10
```

- `-d` 要指向账号目录本身，不能指向它的上一级。
- `~/.config/wxread` 必须可写。
