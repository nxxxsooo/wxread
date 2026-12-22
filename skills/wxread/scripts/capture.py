"""Capture the WeChat database key on macOS, then store it with `wxread key recover`.

This interrupts WeChat. The original app is quit, a private copy is ad-hoc signed
and launched, and Frida records 32-byte PBKDF2 passwords from that copy only. The
original app is reopened at the end. SIP stays on and /Applications/WeChat.app is
never modified.
"""
import argparse
import json
import os
import plistlib
import shutil
import subprocess
import sys
import time
from pathlib import Path

RUNTIME = Path(os.environ.get('WXREAD_HOME', '~/Library/Application Support/wxread')).expanduser()
ORIGINAL = Path('/Applications/WeChat.app')
ACCOUNTS = Path('~/Library/Containers/com.tencent.xinWeChat/Data/Documents/xwechat_files').expanduser()

# CCKeyDerivationPBKDF(algorithm, password, passwordLen, ...)
HOOK = """
const target = Module.getGlobalExportByName('CCKeyDerivationPBKDF');
Interceptor.attach(target, {
  onEnter(args) {
    if (args[2].toUInt32() === 32 && !args[1].isNull()) {
      send('candidate', args[1].readByteArray(32));
    }
  }
});
send('ready');
"""


def attach(pid, timeout=15):
    """Attach as soon as possible; a process that is still loading rejects it."""
    import frida

    deadline = time.monotonic() + timeout
    while True:
        try:
            return frida.attach(pid)
        except (frida.NotSupportedError, frida.TransportError):
            if time.monotonic() > deadline:
                raise
            time.sleep(0.1)


class Capture:
    """Hooks one process and appends each distinct candidate to a private log."""

    def __init__(self, pid, log):
        self.log = log
        self.candidates = set()
        self.ready = False
        self.session = attach(pid)
        script = self.session.create_script(HOOK)
        script.on('message', self._on_message)
        script.load()

    def _on_message(self, message, data):
        if message['type'] == 'error':
            print(f"hook error: {message.get('description')}", file=sys.stderr)
        elif message['payload'] == 'ready':
            self.ready = True
        elif data and data not in self.candidates:
            self.candidates.add(data)
            row = {'type': 'pbkdf2', 'password_len': len(data), 'password': data.hex()}
            with self.log.open('a') as out:
                out.write(json.dumps(row) + '\n')

    def close(self):
        import frida

        try:
            self.session.detach()
        except frida.InvalidOperationError:
            pass


def find_account(explicit):
    if explicit:
        path = Path(explicit).expanduser()
        if not (path / 'db_storage').is_dir():
            raise SystemExit('--account-dir must contain db_storage')
        return path
    found = [p.parents[2] for p in ACCOUNTS.glob('*/db_storage/message/message_0.db')]
    if len(found) != 1:
        raise SystemExit(f'{len(found)} WeChat accounts found; pass --account-dir')
    return found[0]


def build_number(app):
    return plistlib.loads((app / 'Contents/Info.plist').read_bytes())['CFBundleVersion']


def quit_wechat():
    subprocess.run(['osascript', '-e', f'tell application "{ORIGINAL}" to quit'],
                   capture_output=True, timeout=15)
    deadline = time.monotonic() + 15
    while subprocess.run(['pgrep', '-x', 'WeChat'], capture_output=True).returncode == 0:
        if time.monotonic() > deadline:
            raise SystemExit('WeChat is still running; quit it fully, then retry')
        time.sleep(0.25)


def signed_copy():
    copy = RUNTIME / 'WeChat.app'
    if copy.exists() and build_number(copy) != build_number(ORIGINAL):
        raise SystemExit(f'{copy} is from another WeChat build; delete it, then retry')
    if not copy.exists():
        # -c clones on APFS, so the copy is quick and takes almost no space.
        subprocess.run(['cp', '-Rc', str(ORIGINAL), str(copy)], check=True)
    subprocess.run(['codesign', '--force', '--deep', '--sign', '-', str(copy)],
                   check=True, capture_output=True)
    return copy


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--restart-wechat', action='store_true',
                        help='required: confirms that WeChat may be quit and restarted')
    parser.add_argument('--duration', type=int, default=120, help='maximum seconds to wait')
    parser.add_argument('--account-dir', help='account directory, when several exist')
    parser.add_argument('--wxread', default=shutil.which('wxread') or '~/.local/bin/wxread')
    args = parser.parse_args()

    if sys.platform != 'darwin':
        raise SystemExit('Key capture runs on macOS only')
    if not args.restart_wechat:
        raise SystemExit('Pass --restart-wechat to confirm that WeChat may be restarted')
    wxread = Path(args.wxread).expanduser()
    if not wxread.is_file():
        raise SystemExit(f'wxread not found at {wxread}; install it or pass --wxread')
    try:
        import frida  # noqa: F401
    except ImportError:
        raise SystemExit('frida is missing; install scripts/requirements.txt first')

    account = find_account(args.account_dir)
    os.umask(0o077)
    RUNTIME.mkdir(parents=True, exist_ok=True)
    log = RUNTIME / 'capture.jsonl'
    log.unlink(missing_ok=True)
    recover = [str(wxread), 'key', 'recover', '--capture', str(log), '--account', account.name]

    process = capture = None
    result = None
    try:
        quit_wechat()
        copy = signed_copy()
        process = subprocess.Popen([str(copy / 'Contents/MacOS/WeChat')],
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        capture = Capture(process.pid, log)
        print('Log in to the WeChat window that just opened, then wait.')
        tried = 0
        deadline = time.monotonic() + args.duration
        while time.monotonic() < deadline and process.poll() is None:
            time.sleep(2)
            if len(capture.candidates) > tried:
                tried = len(capture.candidates)
                result = subprocess.run(recover, capture_output=True, text=True)
                if result.returncode == 0:
                    break
    finally:
        if capture:
            capture.close()
        if process and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
        subprocess.run(['open', str(ORIGINAL)], check=False)

    if result is None:
        raise SystemExit('No key candidates captured; make sure you log in to the copy')
    print(result.stderr.strip())
    return result.returncode


if __name__ == '__main__':
    sys.exit(main())
