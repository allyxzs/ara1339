//! Minimal JSON helpers (no external crates): escape + parse studio input
//! {"seed":1339,"verses":["...","..."]} or {"seed":1,"poem":"l1\nl2"}.

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Parse a JSON string starting at the opening quote; returns value + rest.
fn parse_string(s: &str) -> Option<(String, &str)> {
    let s = s.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = s.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &s[i + 1..])),
            '\\' => match chars.next()?.1 {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).map(|(_, c)| c).collect();
                    let code = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(code).unwrap_or('?'));
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

fn after_key<'a>(input: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{}\"", key);
    let i = input.find(&pat)? + pat.len();
    input[i..].trim_start().strip_prefix(':').map(|r| r.trim_start())
}

pub fn parse_seed(input: &str) -> u64 {
    if let Some(rest) = after_key(input, "seed") {
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(v) = digits.parse() {
            return v;
        }
    }
    crate::nucleo::DEMO_SEED
}

/// Verses from "verses":[...] or a single "poem":"line1\nline2" string.
pub fn parse_verses(input: &str) -> Result<Vec<String>, String> {
    if let Some(rest) = after_key(input, "verses") {
        let mut rest = rest.strip_prefix('[').ok_or("verses must be an array")?;
        let mut out = Vec::new();
        loop {
            rest = rest.trim_start();
            if let Some(r) = rest.strip_prefix(']') {
                let _ = r;
                break;
            }
            if let Some(r) = rest.strip_prefix(',') {
                rest = r;
                continue;
            }
            let (value, r) = parse_string(rest).ok_or("bad verse string")?;
            out.push(value);
            rest = r;
        }
        if out.is_empty() {
            return Err("no verses".into());
        }
        return Ok(out);
    }
    if let Some(rest) = after_key(input, "poem") {
        let (poem, _) = parse_string(rest).ok_or("bad poem string")?;
        let out: Vec<String> = poem.lines().map(|l| l.to_string()).collect();
        if out.iter().all(|l| l.trim().is_empty()) {
            return Err("no verses".into());
        }
        return Ok(out);
    }
    Err("missing verses or poem".into())
}

pub fn parse_studio_input(input: &str) -> Result<(u64, Vec<String>), String> {
    Ok((parse_seed(input), parse_verses(input)?))
}
