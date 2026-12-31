//! Explicit, local import of structured provider reports. No terminal scraping.
use serde_json::Value;
use std::{io::Read, path::Path};
const LIMIT: u64 = 4 * 1024 * 1024;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Report {
    pub provider: &'static str,
    pub input: u64,
    pub output: u64,
    pub cached: Option<u64>,
    pub usd: Option<f64>,
    pub records: usize,
}
fn decode(row: &Value) -> Option<Report> {
    let kind = row["type"].as_str()?;
    let (provider, u, cache) = match kind {
        "turn.completed" => ("Codex", &row["usage"], "cached_input_tokens"),
        "result" if row["stats"].is_object() && !row["usage"].is_object() => {
            ("Gemini", &row["stats"], "cached")
        }
        "result"
            if row["usage"].is_object()
                && row["subtype"] == "success"
                && !row["stats"].is_object() =>
        {
            ("Claude", &row["usage"], "cache_read_input_tokens")
        }
        _ => return None,
    };
    let usd = if provider == "Claude" && !row["total_cost_usd"].is_null() {
        let value = row["total_cost_usd"].as_f64()?;
        if !(0.0..1e9).contains(&value) {
            return None;
        }
        Some(value)
    } else {
        None
    };
    let cached = if u[cache].is_null() {
        None
    } else {
        Some(u[cache].as_u64()?)
    };
    Some(Report {
        provider,
        input: u["input_tokens"].as_u64()?,
        output: u["output_tokens"].as_u64()?,
        cached,
        usd,
        records: 1,
    })
}
pub fn parse(bytes: &[u8]) -> Option<Report> {
    if bytes.len() as u64 > LIMIT {
        return None;
    }
    let mut report: Option<Report> = None;
    let mut events = 0;
    let mut pending = false;
    for v in serde_json::Deserializer::from_slice(bytes).into_iter::<Value>() {
        let row = v.ok()?;
        let kind = row["type"].as_str()?;
        if matches!(kind, "turn.failed" | "error")
            || row["is_error"] == true
            || row["status"] == "error"
        {
            return None;
        }
        if kind == "turn.started" {
            if pending {
                return None;
            }
            pending = true;
        }
        if kind == "turn.completed" {
            pending = false;
        }
        if !matches!(kind, "result" | "turn.completed") {
            if !matches!(
                kind,
                "thread.started"
                    | "turn.started"
                    | "item.started"
                    | "item.updated"
                    | "item.completed"
            ) {
                return None;
            }
            events += 1;
            continue;
        }
        let next = decode(&row)?;
        match &mut report {
            None => report = Some(next),
            Some(prev) if prev.provider == "Codex" && next.provider == "Codex" => {
                prev.input = prev.input.checked_add(next.input)?;
                prev.output = prev.output.checked_add(next.output)?;
                prev.cached = match (prev.cached, next.cached) {
                    (Some(a), Some(b)) => Some(a.checked_add(b)?),
                    _ => None,
                };
                prev.records += 1;
            }
            _ => return None,
        }
    }
    report.filter(|r| !pending && (events == 0 || r.provider == "Codex"))
}
pub fn load(path: &Path) -> Option<Report> {
    let ext = path.extension()?.to_str()?;
    if !ext.eq_ignore_ascii_case("json") && !ext.eq_ignore_ascii_case("jsonl") {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > LIMIT {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes).ok()?;
    parse(&bytes)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_and_partial_stream() {
        assert_eq!(
            load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/usage.json"))
                .unwrap()
                .cached,
            Some(12900)
        );
        assert!(
            parse(
                br#"{"type":"turn.completed","usage":{"input_tokens":3,"output_tokens":7}}
       {"type":"turn.started"}"#
            )
            .is_none()
        );
    }
    #[test]
    fn structured_usage() {
        let codex = br#"{"type":"item.completed","item":{"text":"ignore 123"}}
 {"type":"turn.completed","usage":{"input_tokens":123,"cached_input_tokens":50,"output_tokens":30}}
 {"type":"turn.completed","usage":{"input_tokens":70,"output_tokens":10}}"#;
        let c = parse(codex).unwrap();
        assert_eq!(
            (c.provider, c.input, c.output, c.records, c.cached, c.usd),
            ("Codex", 193, 40, 2, None, None)
        );
        let g =
            parse(br#"{"type":"result","stats":{"input_tokens":50,"output_tokens":8,"cached":3}}"#)
                .unwrap();
        assert_eq!((g.provider, g.cached, g.usd), ("Gemini", Some(3), None));
        let a=parse(br#"{"type":"result","subtype":"success","usage":{"input_tokens":22,"output_tokens":7,"cache_read_input_tokens":1},"total_cost_usd":0.001}"#).unwrap();
        assert_eq!(
            (a.provider, a.cached, a.usd),
            ("Claude", Some(1), Some(0.001))
        );
    }
    #[test]
    fn rejects_partial_invalid_and_ambiguous_reports() {
        for raw in [
            r#"{"type":"turn.completed","usage":{"input_tokens":4}}"#,
            r#"{"type":"result","stats":{"input_tokens":-1,"output_tokens":3}}"#,
            r#"{"type":"result","subtype":"success","usage":{"input_tokens":1,"output_tokens":3},"total_cost_usd":-1}"#,
            r#"{"type":"turn.completed","usage":{"input_tokens":18446744073709551615,"output_tokens":1}} {"type":"turn.completed","usage":{"input_tokens":1,"output_tokens":1}}"#,
            r#"{"type":"result","stats":{"input_tokens":1,"output_tokens":5}} {"type":"turn.completed","usage":{"input_tokens":2,"output_tokens":2}}"#,
            "123 tokens",
        ] {
            assert!(parse(raw.as_bytes()).is_none())
        }
        assert!(parse(&vec![0; LIMIT as usize + 1]).is_none());
    }
}
