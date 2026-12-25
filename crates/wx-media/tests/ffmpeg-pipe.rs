use std::process::{Command, Output, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

static CHILD_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn run_ffmpeg_drains_stdout_while_streaming_stdin() {
    let _guard = CHILD_LOCK.lock().unwrap();

    let output = run_child("ffmpeg", Duration::from_secs(3));
    assert!(
        output.status.success(),
        "child failed: stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("ffmpeg-ok"));
}

#[test]
fn run_ffprobe_drains_stdout_while_streaming_stdin() {
    let _guard = CHILD_LOCK.lock().unwrap();

    let output = run_child("ffprobe", Duration::from_secs(3));
    assert!(
        output.status.success(),
        "child failed: stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("ffprobe-ok"));
}

#[test]
fn ffmpeg_pipe_child_mode() {
    let Ok(mode) = std::env::var("WECHAT_MEDIA_PIPE_CHILD_MODE") else {
        return;
    };

    let temp = tempfile::TempDir::new().unwrap();
    let source = temp.path().join("fake-ffmpeg.rs");
    let tool_path = source.with_extension(std::env::consts::EXE_EXTENSION);
    std::fs::write(&source, FAKE_FFMPEG).unwrap();
    let compiler = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(compiler)
        .arg(source)
        .arg("-o")
        .arg(&tool_path)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");

    unsafe {
        std::env::set_var("FFMPEG_PATH", &tool_path);
        std::env::set_var("FFPROBE_PATH", &tool_path);
    }
    wx_media::reset_ffmpeg_cache();

    let input = vec![b'i'; 1024 * 1024];
    match mode.as_str() {
        "ffmpeg" => {
            let output = wx_media::run_ffmpeg(&input, &["-i", "pipe:0", "pipe:1"]).unwrap();
            assert_eq!(output.len(), 262_144);
            println!("ffmpeg-ok {}", output.len());
        }
        "ffprobe" => {
            let output = wx_media::run_ffprobe(&input, &["-i", "pipe:0"]).unwrap();
            assert_eq!(output.len(), 262_144);
            println!("ffprobe-ok {}", output.len());
        }
        other => panic!("unexpected child mode: {other}"),
    }
}

fn run_child(mode: &str, timeout: Duration) -> Output {
    let current_exe = std::env::current_exe().unwrap();
    let mut child = Command::new(current_exe)
        .arg("--exact")
        .arg("ffmpeg_pipe_child_mode")
        .arg("--nocapture")
        .arg("--test-threads=1")
        .env("WECHAT_MEDIA_PIPE_CHILD_MODE", mode)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let start = Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            return child.wait_with_output().unwrap();
        }

        if start.elapsed() >= timeout {
            let _ = child.kill();
            let output = child.wait_with_output().unwrap();
            panic!(
                "child timed out after {:?}: stdout={}\nstderr={}",
                timeout,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }

        std::thread::sleep(Duration::from_millis(25));
    }
}

const FAKE_FFMPEG: &str = r#"
use std::io::{self, Write};

fn main() -> io::Result<()> {
    if std::env::args().any(|arg| arg == "-version") {
        println!("fake ffmpeg 1.0");
    } else {
        let mut stdout = io::stdout().lock();
        stdout.write_all(&vec![b'x'; 262_144])?;
        stdout.flush()?;
        io::copy(&mut io::stdin().lock(), &mut io::sink())?;
    }
    Ok(())
}
"#;
