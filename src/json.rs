
// Minimal JSON field extraction (std only, flat objects).
pub fn get_bool(s: &str, key: &str) -> Option<bool> {
    let i = s.find(&format!("\"{}\"", key))?; let rest = &s[i..];
    let c = rest.find(':')?; let v = rest[c + 1..].trim_start();
    if v.starts_with("true") { Some(true) } else if v.starts_with("false") { Some(false) } else { None }
}
pub fn get_num(s: &str, key: &str) -> Option<f64> {
    let i = s.find(&format!("\"{}\"", key))?; let rest = &s[i..];
    let c = rest.find(':')?; let v: String = rest[c + 1..].trim_start()
        .chars().take_while(|ch| ch.is_ascii_digit() || *ch == '.' || *ch == '-').collect();
    v.parse().ok()
}
pub fn get_str(s: &str, key: &str) -> Option<String> {
    let i = s.find(&format!("\"{}\"", key))?; let rest = &s[i..];
    let c = rest.find(':')?; let v = rest[c + 1..].trim_start();
    if !v.starts_with('"') { return None; }
    let mut out = String::new(); let mut esc = false;
    for ch in v[1..].chars() {
        if esc { out.push(ch); esc = false; }
        else if ch == '\\' { esc = true; }
        else if ch == '"' { return Some(out); }
        else { out.push(ch); }
    }
    None
}
pub fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
