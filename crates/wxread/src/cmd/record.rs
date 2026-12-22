//! Merged forwarded records (合并转发): full item parsing from a `query` JSON envelope.

use std::path::Path;

use serde::Serialize;

pub type RecordError = Box<dyn std::error::Error>;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecordItem {
    pub index: usize,
    #[serde(rename = "type")]
    pub kind: String,
    pub time: Option<String>,
    pub text: String,
    pub filename: String,
    pub md5: String,
    pub bytes: String,
}

/// One merged record selected from a saved `query --format json` envelope.
#[derive(Debug)]
pub struct SelectedRecord {
    pub talker: String,
    /// `md5(talker)`: the chat directory name under `msg/attach/`.
    pub chat_hash: String,
    pub create_time: i64,
    pub server_id: Option<i64>,
    pub sort_seq: Option<i64>,
    pub raw_xml: String,
}

/// Parse every item of a merged forwarded record, not the outer preview.
pub fn parse_record(raw_xml: &str) -> Result<Vec<RecordItem>, RecordError> {
    let outer = roxmltree::Document::parse(raw_xml.trim())?;
    let recorditem = outer
        .descendants()
        .find(|n| n.has_tag_name("recorditem"))
        .ok_or("Selected message is not a merged forwarded record")?;

    if let Some(info) = recorditem.children().find(|n| n.is_element()) {
        return items_from_recordinfo(info);
    }
    let inner: String = recorditem
        .children()
        .filter_map(|n| n.text())
        .collect::<String>();
    if inner.trim().is_empty() {
        return Err("Selected message is not a merged forwarded record".into());
    }
    let doc = roxmltree::Document::parse(inner.trim())?;
    items_from_recordinfo(doc.root_element())
}

fn items_from_recordinfo(info: roxmltree::Node<'_, '_>) -> Result<Vec<RecordItem>, RecordError> {
    let datalist = info
        .children()
        .find(|n| n.has_tag_name("datalist"))
        .ok_or("Merged record has no datalist")?;
    let child_text = |node: roxmltree::Node<'_, '_>, tag: &str| {
        node.children()
            .find(|n| n.has_tag_name(tag))
            .map(|n| n.text().unwrap_or_default().to_string())
    };
    let items: Vec<RecordItem> = datalist
        .children()
        .filter(|n| n.has_tag_name("dataitem"))
        .enumerate()
        .map(|(index, n)| RecordItem {
            index,
            kind: n.attribute("datatype").unwrap_or_default().to_string(),
            time: child_text(n, "sourcetime"),
            text: child_text(n, "datadesc").unwrap_or_default(),
            filename: child_text(n, "datatitle").unwrap_or_default(),
            md5: child_text(n, "fullmd5").unwrap_or_default(),
            bytes: child_text(n, "datasize").unwrap_or_default(),
        })
        .collect();
    if let Some(count) = datalist.attribute("count") {
        if count.parse::<usize>().ok() != Some(items.len()) {
            return Err("Merged-record item count mismatch".into());
        }
    }
    Ok(items)
}

/// Select item `index` from a saved `query --format json` envelope.
pub fn select_record(results: &Path, index: usize) -> Result<SelectedRecord, RecordError> {
    let envelope: serde_json::Value = serde_json::from_slice(&std::fs::read(results)?)?;
    let rows = envelope
        .get("items")
        .and_then(|v| v.as_array())
        .ok_or("Results must be a `query --format json` envelope with `items`")?;
    let row = rows.get(index).ok_or("Record index out of range")?;
    let raw_xml = row
        .pointer("/content/MergedMessages/raw_xml")
        .and_then(|v| v.as_str())
        .ok_or("Use query JSON with a full MergedMessages record, not search snippets or text messages")?;
    let talker = row
        .get("talker")
        .and_then(|v| v.as_str())
        .filter(|t| !t.trim().is_empty())
        .ok_or("Record is missing its exact conversation identity (talker)")?;
    parse_record(raw_xml)?;
    Ok(SelectedRecord {
        talker: talker.to_string(),
        chat_hash: format!("{:x}", wx_media::md5_hash(talker.as_bytes())),
        create_time: row.get("create_time").and_then(|v| v.as_i64()).unwrap_or(0),
        server_id: row.get("server_id").and_then(|v| v.as_i64()),
        sort_seq: row.get("sort_seq").and_then(|v| v.as_i64()),
        raw_xml: raw_xml.to_string(),
    })
}

pub fn cmd_forward(results: &Path, index: usize) -> Result<(), RecordError> {
    let record = select_record(results, index)?;
    let items = parse_record(&record.raw_xml)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "talker": record.talker,
            "create_time": record.create_time,
            "server_id": record.server_id,
            "sort_seq": record.sort_seq,
            "items": items,
        }))?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CDATA: &str = r#"<msg><des>preview only</des><appmsg><recorditem><![CDATA[<recordinfo><datalist count="2"><dataitem datatype="1"><datadesc>first</datadesc><sourcetime>2026-09-12 10:00</sourcetime></dataitem><dataitem datatype="8"><datatitle>poster.psd</datatitle><fullmd5>abc</fullmd5><datasize>12</datasize></dataitem></datalist></recordinfo>]]></recorditem></appmsg></msg>"#;

    #[test]
    fn full_items_not_outer_preview() {
        let items = parse_record(CDATA).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].text, "first");
        assert_eq!(items[0].time.as_deref(), Some("2026-09-12 10:00"));
        assert_eq!(items[1].kind, "8");
        assert_eq!(items[1].filename, "poster.psd");
        assert_eq!(items[1].md5, "abc");
        assert_eq!(items[1].bytes, "12");
    }

    #[test]
    fn escaped_inner_xml_is_parsed() {
        let xml = r#"<msg><appmsg><recorditem>&lt;recordinfo&gt;&lt;datalist count="1"&gt;&lt;dataitem datatype="1"&gt;&lt;datadesc&gt;escaped&lt;/datadesc&gt;&lt;/dataitem&gt;&lt;/datalist&gt;&lt;/recordinfo&gt;</recorditem></appmsg></msg>"#;
        assert_eq!(parse_record(xml).unwrap()[0].text, "escaped");
    }

    #[test]
    fn count_mismatch_rejected() {
        assert!(parse_record(&CDATA.replace("count=\"2\"", "count=\"3\"")).is_err());
    }

    #[test]
    fn plain_message_rejected() {
        assert!(parse_record("<msg><appmsg/></msg>").is_err());
    }

    fn envelope(row: serde_json::Value) -> tempfile::NamedTempFile {
        let f = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(f.path(), serde_json::json!({ "items": [row] }).to_string()).unwrap();
        f
    }

    #[test]
    fn select_preserves_identity_and_chat_hash() {
        let f = envelope(serde_json::json!({
            "talker": "test@chatroom", "create_time": 1789142400, "server_id": 123,
            "sort_seq": 456, "content": { "MergedMessages": { "title": "t", "raw_xml": CDATA } }
        }));
        let r = select_record(f.path(), 0).unwrap();
        assert_eq!(r.server_id, Some(123));
        assert_eq!(r.sort_seq, Some(456));
        assert_eq!(
            r.chat_hash,
            format!("{:x}", wx_media::md5_hash(b"test@chatroom"))
        );
        assert!(select_record(f.path(), 1).is_err());
    }

    #[test]
    fn select_rejects_snippets_text_and_missing_talker() {
        for row in [
            serde_json::json!({ "snippet": "[聊天记录] title" }),
            serde_json::json!({ "talker": "a", "content": { "Text": "not a forward" } }),
            serde_json::json!({ "content": { "MergedMessages": { "raw_xml": CDATA } } }),
            serde_json::json!({ "talker": "a", "content": { "MergedMessages": { "raw_xml": "<msg/>" } } }),
        ] {
            let f = envelope(row);
            assert!(select_record(f.path(), 0).is_err());
        }
    }
}
