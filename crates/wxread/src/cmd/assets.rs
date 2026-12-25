//! Extract and verify the attachments of one merged forwarded record.

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use super::record::{parse_record, select_record, RecordItem};

type Error = Box<dyn std::error::Error>;

pub struct AssetsArgs {
    pub results: PathBuf,
    pub index: usize,
    pub rec_dir: PathBuf,
    pub output: PathBuf,
    pub accept_local_image_variant: bool,
    pub account: Option<String>,
    pub data_dir: Option<PathBuf>,
}

/// Returns `Ok(true)` when every item was exported and verified.
pub fn cmd_assets(args: AssetsArgs) -> Result<bool, Error> {
    #[cfg(unix)]
    unsafe {
        libc::umask(0o077);
    }
    let record = select_record(&args.results, args.index)?;
    let items = parse_record(&record.raw_xml)?;
    let account = resolve_account_dir(args.account.as_deref(), args.data_dir.as_deref())?;

    let rec = args
        .rec_dir
        .canonicalize()
        .map_err(|e| format!("Rec directory unavailable: {e}"))?;
    check_rec_ownership(&rec, &account, &record.chat_hash)?;

    let out = canonical_target(&args.output)?;
    if out.starts_with(&account) {
        return Err("Output cannot be inside the original WeChat account".into());
    }
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&out)?;
    if std::fs::read_dir(&out)?.next().is_some() {
        return Err("Use a new empty output directory to preserve existing files".into());
    }

    let mut keys = None;
    let mut report = Vec::with_capacity(items.len());
    for item in &items {
        let mut row = base_row(item);
        if let Err(e) = export_item(item, &rec, &account, &out, &args, &mut keys, &mut row) {
            row.insert("status".into(), json!("error"));
            row.insert("error".into(), json!(e.to_string()));
        }
        report.push(Value::Object(row));
    }

    std::fs::write(
        out.join("manifest.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    let conversation = report
        .iter()
        .map(|r| {
            let body = [&r["text"], &r["filename"]]
                .into_iter()
                .filter_map(|v| v.as_str())
                .find(|s| !s.is_empty())
                .unwrap_or("[image]");
            format!(
                "## {} · {}\n{}",
                r["index"],
                r["time"].as_str().unwrap_or_default(),
                body
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    std::fs::write(out.join("conversation.md"), conversation)?;

    let complete = report
        .iter()
        .all(|r| !matches!(r["status"].as_str(), Some("error" | "unsupported")));
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({ "output": out, "items": report }))?
    );
    Ok(complete)
}

/// Canonicalize the deepest existing ancestor so symlinks cannot hide the account.
fn canonical_target(path: &Path) -> Result<PathBuf, Error> {
    let abs = std::path::absolute(path)?;
    let mut base = abs.as_path();
    let mut rest = Vec::new();
    while !base.exists() {
        rest.push(base.file_name().ok_or("Invalid output path")?);
        base = base.parent().ok_or("Invalid output path")?;
    }
    let mut out = base.canonicalize()?;
    out.extend(rest.into_iter().rev());
    Ok(out)
}

fn base_row(item: &RecordItem) -> Map<String, Value> {
    let mut row = Map::new();
    row.insert("index".into(), json!(item.index));
    row.insert("type".into(), json!(item.kind));
    row.insert("time".into(), json!(item.time));
    row.insert("text".into(), json!(item.text));
    row.insert("filename".into(), json!(item.filename));
    row.insert("bytes".into(), json!(item.bytes));
    row
}

fn export_item(
    item: &RecordItem,
    rec: &Path,
    account: &Path,
    out: &Path,
    args: &AssetsArgs,
    keys: &mut Option<wx_media::V2ImageKeys>,
    row: &mut Map<String, Value>,
) -> Result<(), Error> {
    let idx = item.index;
    let (data, dest, is_image) = match item.kind.as_str() {
        "1" => {
            row.insert("status".into(), json!("text"));
            return Ok(());
        }
        "8" => {
            let name = safe_name(&item.filename)?;
            let path = contained(rec, &rec.join("F").join(idx.to_string()).join(name))?;
            (
                std::fs::read(path)?,
                out.join(format!("{idx:02}-{name}")),
                false,
            )
        }
        "4" => {
            let path = contained(rec, &rec.join("V").join(format!("{idx}.mp4")))?;
            (
                std::fs::read(path)?,
                out.join(format!("{idx:02}-video.mp4")),
                false,
            )
        }
        "2" => {
            let path = rec.join("Img").join(idx.to_string());
            if !path.is_file() {
                let thumb = rec.join("Img").join(format!("{idx}_t"));
                return Err(if thumb.is_file() {
                    "Only the thumbnail is stored locally; open the record in WeChat to download the original image".into()
                } else {
                    format!("Image {} not found", path.display()).into()
                });
            }
            let raw = std::fs::read(contained(rec, &path)?)?;
            if keys.is_none() {
                *keys = Some(wx_media::derive_v2_keys_from_dir(account)?);
            }
            let k = keys.expect("keys derived above");
            let decoded = wx_media::decrypt_dat(
                &raw,
                &wx_media::DatDecryptOptions {
                    v2_aes_key: Some(k.aes_key),
                    xor_key: Some(k.xor_key),
                },
            )?;
            (decoded.data, out.join(format!("{idx:02}-image")), true)
        }
        _ => {
            row.insert("status".into(), json!("unsupported"));
            row.insert(
                "error".into(),
                json!("Unsupported or nested media item; inspect manually"),
            );
            return Ok(());
        }
    };

    let mismatch = (!item.md5.is_empty() && format!("{:x}", wx_media::md5_hash(&data)) != item.md5)
        || (!item.bytes.is_empty() && item.bytes.parse::<usize>().ok() != Some(data.len()));
    if mismatch && !(is_image && args.accept_local_image_variant) {
        return Err("Original hash/size mismatch; inspect Rec selection. For a verified local image variant use --accept-local-image-variant".into());
    }

    let dest = if is_image {
        write_verified_image(&data, &dest, row)?
    } else {
        std::fs::write(&dest, &data)?;
        row.insert("sha256".into(), json!(hex::encode(Sha256::digest(&data))));
        dest
    };
    row.insert(
        "status".into(),
        json!(if mismatch {
            "local-image-variant"
        } else {
            "ok"
        }),
    );
    row.insert(
        "file".into(),
        json!(dest.file_name().map(|n| n.to_string_lossy())),
    );
    if mismatch {
        row.insert(
            "warning".into(),
            json!("Decodes locally but differs from forwarded original metadata; not a byte-identical original"),
        );
    }
    Ok(())
}

/// Decode-check an image and write it. wxgf payloads are preserved and also
/// written as a lossless PNG of the decoded pixels.
fn write_verified_image(
    data: &[u8],
    stem: &Path,
    row: &mut Map<String, Value>,
) -> Result<PathBuf, Error> {
    let (pixels, ext) = if wx_media::detect_image_type(data) == wx_media::ImageType::Wxgf {
        let t = wx_media::transcode_wxgf(data)?;
        if !t.transcoded || t.ext != "png" {
            return Err(format!(
                "wxgf needs a single-frame HEVC decode to PNG (got {}); {}",
                t.ext,
                wx_media::MediaError::ffmpeg_install_hint()
            )
            .into());
        }
        let source = stem.with_extension("wxgf");
        std::fs::write(&source, data)?;
        row.insert(
            "preserved_source".into(),
            json!(source.file_name().map(|n| n.to_string_lossy())),
        );
        (t.data, "png")
    } else {
        let format = image::guess_format(data)?;
        let ext = format.extensions_str().first().copied().unwrap_or("bin");
        (data.to_vec(), if ext == "jpeg" { "jpg" } else { ext })
    };
    let decoded = image::load_from_memory(&pixels)?;
    row.insert(
        "dimensions".into(),
        json!([decoded.width(), decoded.height()]),
    );
    row.insert("mode".into(), json!(format!("{:?}", decoded.color())));
    let dest = stem.with_extension(ext);
    std::fs::write(&dest, &pixels)?;
    row.insert("sha256".into(), json!(hex::encode(Sha256::digest(&pixels))));
    Ok(dest)
}

fn check_rec_ownership(rec: &Path, account: &Path, chat_hash: &str) -> Result<(), Error> {
    if !rec.starts_with(account.join("msg").join("attach"))
        || rec.parent().and_then(|p| p.file_name()) != Some("Rec".as_ref())
    {
        return Err("Rec directory must belong to the selected account's attachments".into());
    }
    let chat = rec
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .and_then(Path::file_name);
    if chat != Some(chat_hash.as_ref()) {
        return Err("Rec directory does not belong to the selected message chat".into());
    }
    Ok(())
}

fn contained(rec: &Path, path: &Path) -> Result<PathBuf, Error> {
    let resolved = path.canonicalize()?;
    if !resolved.starts_with(rec) {
        return Err("Attachment path escaped Rec".into());
    }
    Ok(resolved)
}

pub(crate) fn safe_name(name: &str) -> Result<&str, Error> {
    if name.is_empty() || name.contains(['/', '\\', '\0']) || name == "." || name == ".." {
        return Err("Unsafe attachment filename".into());
    }
    #[cfg(windows)]
    if name.ends_with(['.', ' '])
        || name.contains([':', '<', '>', '"', '|', '?', '*'])
        || name.chars().any(char::is_control)
        || windows_device_name(name)
    {
        return Err("Unsafe Windows attachment filename".into());
    }
    Ok(name)
}

#[cfg(windows)]
fn windows_device_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let stem = stem.to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || stem
            .strip_prefix("COM")
            .or_else(|| stem.strip_prefix("LPT"))
            .is_some_and(|suffix| {
                matches!(
                    suffix,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
}

fn resolve_account_dir(_account: Option<&str>, data_dir: Option<&Path>) -> Result<PathBuf, Error> {
    if let Some(dir) = data_dir {
        if !dir.join("db_storage").is_dir() {
            return Err("--data-dir must be an account directory containing db_storage".into());
        }
        return Ok(dir.canonicalize()?);
    }
    #[cfg(windows)]
    return Err("Windows requires --data-dir pointing to an offline account directory".into());

    #[cfg(not(windows))]
    Ok(crate::util::select_account(_account)?
        .data_dir
        .canonicalize()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsafe_names_rejected() {
        for name in ["../a", "a/b", "a\\b", "..", ".", "\0", ""] {
            assert!(safe_name(name).is_err(), "{name:?}");
        }
        assert_eq!(safe_name("poster.psd").unwrap(), "poster.psd");
    }

    #[test]
    fn rec_must_match_account_and_chat() {
        let account = Path::new("/acct");
        let ok = Path::new("/acct/msg/attach/abc/2026-09/Rec/folder");
        assert!(check_rec_ownership(ok, account, "abc").is_ok());
        assert!(check_rec_ownership(ok, account, "other").is_err());
        assert!(check_rec_ownership(
            Path::new("/elsewhere/msg/attach/abc/2026-09/Rec/f"),
            account,
            "abc"
        )
        .is_err());
        assert!(check_rec_ownership(
            Path::new("/acct/msg/attach/abc/2026-09/Img/f"),
            account,
            "abc"
        )
        .is_err());
    }

    #[cfg(unix)]
    #[test]
    fn contained_rejects_symlink_escape() {
        let tmp = tempfile::tempdir().unwrap();
        let rec = tmp.path().join("rec");
        std::fs::create_dir_all(rec.join("F/0")).unwrap();
        std::fs::write(tmp.path().join("secret"), b"x").unwrap();
        std::os::unix::fs::symlink(tmp.path().join("secret"), rec.join("F/0/link")).unwrap();
        let rec = rec.canonicalize().unwrap();
        assert!(contained(&rec, &rec.join("F/0/link")).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn rejects_windows_special_filenames() {
        for name in [
            "C:notes",
            "file:stream",
            "NUL.txt",
            "com¹",
            "prn .pdf",
            "file.",
            "file ",
        ] {
            assert!(safe_name(name).is_err(), "{name:?}");
        }
    }
}
