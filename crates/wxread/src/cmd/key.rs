#[cfg(not(windows))]
use std::time::Duration;

#[cfg(not(windows))]
use crate::util::lookup_or_resolve_nickname;
use crate::util::parse_hex_key_32;

#[cfg(not(windows))]
pub async fn cmd_key_extract(timeout_secs: u64) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Running pre-flight checks...");
    wx_keychain::preflight_checks()?;
    eprintln!("  All checks passed.");

    let version = wx_keychain::ensure_supported_wechat_version()?;
    eprintln!("  WeChat version: {version}");

    let accounts = wx_keychain::find_account_dirs()?;
    if accounts.is_empty() {
        return Err("no WeChat account directories found".into());
    }

    let mut store = wx_keychain::KeyStore::load_default()?;
    let mut store_dirty = false;

    eprintln!("Detected accounts:");
    for a in &accounts {
        let nick = lookup_or_resolve_nickname(&mut store, a);
        if nick.is_some() {
            store_dirty = true;
        }
        eprintln!(
            "  {} ({})",
            a.account_id,
            nick.unwrap_or_else(|| "昵称未知".to_string())
        );
    }
    if store_dirty {
        store.save_default()?;
    }

    let result = wx_keychain::capture_key(&accounts, Duration::from_secs(timeout_secs)).await?;

    let matched = &result.matched_account;
    let hex_key = hex::encode(result.raw_key);
    eprintln!("Key captured after {} PBKDF2 calls.", result.call_count);
    eprintln!("Matched account: {}", matched.account_id);
    println!("{hex_key}");

    let nickname = wx_keychain::resolve_nickname(
        &matched.data_dir,
        &wx_decrypt::KeyMaterial::RawKey(result.raw_key),
        &matched.base_wxid,
    )
    .unwrap_or_else(|e| {
        eprintln!("  Warning: nickname resolution failed: {e}");
        None
    });

    if let Some(ref n) = nickname {
        eprintln!("Account nickname: {n}");
    }

    store.set(
        &matched.account_id,
        &hex_key,
        &version,
        nickname,
        Some(matched.base_wxid.clone()),
    );
    store.save_default()?;
    eprintln!("Key saved to {:?}", wx_keychain::KeyStore::default_path()?);

    Ok(())
}

#[cfg(target_os = "macos")]
pub fn cmd_key_scan() -> Result<(), Box<dyn std::error::Error>> {
    // SIP check — task_for_pid fails with kern_return=5 when SIP is enabled,
    // even as root. This is a hard requirement (tested 2026-03-08).
    let sip = wx_keychain::check_sip();
    if !sip.passed {
        return Err(format!(
            "{} — task_for_pid requires SIP disabled. Disable in Recovery Mode: csrutil disable",
            sip.detail
        )
        .into());
    }

    // Find WeChat process (PID + version only).
    let (pid, version) = wx_keychain::find_wechat_pid()?;
    eprintln!("Found WeChat PID {} (v{})", pid, version);

    // Load account directories.
    let accounts = wx_keychain::find_account_dirs()?;
    if accounts.is_empty() {
        return Err("no WeChat account directories found".into());
    }
    eprintln!(
        "Found {} account director{}",
        accounts.len(),
        if accounts.len() == 1 { "y" } else { "ies" }
    );

    // Scan process memory.
    eprintln!("Scanning WeChat process memory...");
    let results = wx_keychain::capture_key_mach(pid, &accounts, &wx_decrypt::MACOS_4_1_7_31)?;

    // Count total pairs across all results
    let total_pairs: usize = results
        .iter()
        .map(|r| match &r.key_material {
            wx_decrypt::KeyMaterial::EncKeys(pairs) => pairs.len(),
            _ => unreachable!("capture_key_mach always returns EncKeys"),
        })
        .sum();
    eprintln!(
        "Found {} valid key{} for {} account{}",
        total_pairs,
        if total_pairs == 1 { "" } else { "s" },
        results.len(),
        if results.len() == 1 { "" } else { "s" },
    );

    // Store results.
    let mut store = wx_keychain::KeyStore::load_default()?;
    for r in &results {
        let matched = &r.matched_account;

        let nickname =
            wx_keychain::resolve_nickname(&matched.data_dir, &r.key_material, &matched.base_wxid)
                .unwrap_or_else(|e| {
                    eprintln!(
                        "  Warning: nickname resolution failed for {}: {e}",
                        matched.account_id
                    );
                    None
                });

        let pairs = match &r.key_material {
            wx_decrypt::KeyMaterial::EncKeys(pairs) => pairs,
            _ => unreachable!("capture_key_mach always returns EncKeys"),
        };

        store.set_enc_keys(
            &matched.account_id,
            pairs,
            &version,
            nickname.clone(),
            Some(matched.base_wxid.clone()),
        );

        let display = nickname
            .as_ref()
            .map(|n| format!("{} ({})", matched.account_id, n))
            .unwrap_or_else(|| matched.account_id.clone());
        eprintln!(
            "  {} — {} enc_key{} stored",
            display,
            pairs.len(),
            if pairs.len() == 1 { "" } else { "s" }
        );
        for pair in pairs {
            println!(
                "{}\t{}\t{}",
                matched.account_id,
                hex::encode(pair.key),
                hex::encode(pair.salt)
            );
        }
    }

    store.save_default()?;
    eprintln!("Keys saved to {:?}", wx_keychain::KeyStore::default_path()?);

    Ok(())
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn cmd_key_scan() -> Result<(), Box<dyn std::error::Error>> {
    Err("key scan is only supported on macOS".into())
}

pub fn cmd_key_list() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(not(windows))]
    let accounts = wx_keychain::find_account_dirs()?;
    let store = wx_keychain::KeyStore::load_default()?;
    if store.accounts.is_empty() {
        eprintln!("No keys stored.");
        return Ok(());
    }

    #[cfg(not(windows))]
    let store = {
        let mut store = store;
        let mut store_dirty = false;
        for account in &accounts {
            if lookup_or_resolve_nickname(&mut store, account).is_some() {
                store_dirty = true;
            }
        }
        if store_dirty {
            store.save_default()?;
        }
        store
    };

    let mut ids: Vec<_> = store.accounts.keys().cloned().collect();
    ids.sort();
    for id in ids {
        let key = store
            .get(&id)
            .ok_or_else(|| format!("missing key entry for account {id}"))?;

        let raw_status = if key.data_key.is_empty() { "no" } else { "yes" };
        let enc_count = key.enc_keys.len();
        let has_legacy_enc = key.enc_key.as_ref().is_some_and(|k| !k.is_empty());
        let enc_status = if enc_count > 0 {
            format!("{enc_count}")
        } else if has_legacy_enc {
            "1".to_string()
        } else {
            "no".to_string()
        };
        let img_status = if key.image_aes_key.is_some() {
            "yes"
        } else {
            "no"
        };

        let display_key = if !key.data_key.is_empty() {
            key.data_key.clone()
        } else if enc_count > 0 {
            let first = &key.enc_keys[0].enc_key;
            if enc_count > 1 {
                format!("{} (+{} more)", first, enc_count - 1)
            } else {
                first.clone()
            }
        } else if let Some(ref ek) = key.enc_key {
            ek.clone()
        } else {
            "(no key)".to_string()
        };

        println!(
            "{}  {}  (v{}, {}, raw={} enc={} img={})",
            key.display_name(),
            display_key,
            key.wechat_version,
            key.extracted_at.format("%Y-%m-%d %H:%M:%S UTC"),
            raw_status,
            enc_status,
            img_status,
        );
    }
    Ok(())
}

pub fn cmd_key_set(account: &str, hex_key: &str) -> Result<(), Box<dyn std::error::Error>> {
    parse_hex_key_32(hex_key, "manual key")?;

    let mut store = wx_keychain::KeyStore::load_default()?;
    store.set(account, hex_key, "manual", None, None);
    store.save_default()?;
    eprintln!("Key saved for {account}.");
    Ok(())
}

pub fn cmd_key_set_image(account: &str, image_key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let key_hex = if image_key.len() == 32 && image_key.chars().all(|c| c.is_ascii_hexdigit()) {
        image_key.to_string()
    } else if image_key.len() == 16 && image_key.is_ascii() {
        hex::encode(image_key.as_bytes())
    } else {
        return Err(format!(
            "image key must be 16-byte ASCII string or 32-char hex, got {} chars",
            image_key.len()
        )
        .into());
    };

    let mut store = wx_keychain::KeyStore::load_default()?;
    store.set_image_key(account, &key_hex);
    store.save_default()?;
    eprintln!("Image AES key saved for {account}.");
    Ok(())
}

/// Recover the raw database key from a private PBKDF2 capture log (JSON lines),
/// validate it against first-page HMACs and store it. The key is never printed.
#[cfg(not(windows))]
pub fn cmd_key_recover(
    capture: &std::path::Path,
    account: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let info = crate::util::select_account(account)?;
    let candidates = capture_candidates(&std::fs::read_to_string(capture)?);
    if candidates.is_empty() {
        return Err("capture log has no 32-byte PBKDF2 password candidates".into());
    }

    let params = &wx_decrypt::MACOS_4_1_7_31;
    let pages = ["message/message_0.db", "contact/contact.db"]
        .iter()
        .map(|rel| {
            first_page(
                &info.data_dir.join("db_storage").join(rel),
                params.page_size,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let matched: Vec<&[u8; 32]> = candidates
        .iter()
        .filter(|k| {
            pages
                .iter()
                .all(|p| wx_decrypt::validate_key(p, k, params).is_some())
        })
        .collect();
    let key = match matched.as_slice() {
        [one] => **one,
        [] => {
            return Err(format!(
                "none of {} candidates validates against {}; a new capture is required",
                candidates.len(),
                info.account_id
            )
            .into())
        }
        _ => return Err("multiple candidates validate; refusing an ambiguous key".into()),
    };

    let hex_key = hex::encode(key);
    let mut store = wx_keychain::KeyStore::load_default()?;
    if store.get(&info.account_id).map(|k| k.data_key.as_str()) == Some(hex_key.as_str()) {
        eprintln!(
            "Validated {} of {} candidates; stored key for {} is already current.",
            matched.len(),
            candidates.len(),
            info.account_id
        );
        return Ok(());
    }
    store.set(
        &info.account_id,
        &hex_key,
        "capture",
        None,
        Some(info.base_wxid.clone()),
    );
    store.save_default()?;
    eprintln!(
        "Validated 1 of {} candidates against message_0 and contact; key saved for {}.",
        candidates.len(),
        info.account_id
    );
    Ok(())
}

#[cfg(any(not(windows), test))]
fn capture_candidates(log: &str) -> Vec<[u8; 32]> {
    let mut out: Vec<[u8; 32]> = Vec::new();
    for line in log.lines() {
        let Ok(row) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if row.get("type").and_then(|v| v.as_str()) != Some("pbkdf2")
            || row.get("password_len").and_then(|v| v.as_u64()) != Some(32)
        {
            continue;
        }
        let Some(Ok(bytes)) = row
            .get("password")
            .and_then(|v| v.as_str())
            .map(hex::decode)
        else {
            continue;
        };
        if let Ok(key) = <[u8; 32]>::try_from(bytes.as_slice()) {
            if !out.contains(&key) {
                out.push(key);
            }
        }
    }
    out
}

#[cfg(not(windows))]
fn first_page(path: &std::path::Path, size: usize) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    use std::io::Read;
    let mut page = vec![0u8; size];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut page))
        .map_err(|e| format!("cannot read first page of {}: {e}", path.display()))?;
    Ok(page)
}

#[cfg(test)]
mod recover_tests {
    use super::capture_candidates;

    #[test]
    fn only_unique_32_byte_pbkdf2_passwords() {
        let k = "11".repeat(32);
        let log = format!(
            "{{\"type\":\"pbkdf2\",\"password_len\":32,\"password\":\"{k}\"}}\n\
             {{\"type\":\"pbkdf2\",\"password_len\":32,\"password\":\"{k}\"}}\n\
             {{\"type\":\"pbkdf2\",\"password_len\":16,\"password\":\"{}\"}}\n\
             {{\"type\":\"status\"}}\nnot json\n",
            "22".repeat(16)
        );
        assert_eq!(capture_candidates(&log), vec![[0x11u8; 32]]);
    }
}
