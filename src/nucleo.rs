//! ARA 2019 Restaurant Robot Kitchen Lab core: transparent weighted scoring.
use crate::json::Value;
pub const AGENT: &str = "ara2019";
pub const PORT: u16 = 20190;
pub const VERSION: &str = "1.0.0";
pub const DATE: &str = "2026-12-18";
pub const FIELDS: [(&str, f64, f64, i32); 4] = [
    ("throughput_per_hour", 240.0, 30.0, 1),
    ("temp_control_pct", 100.0, 25.0, 1),
    ("timing_variance_s", 60.0, 20.0, -1),
    ("hygiene_pct", 100.0, 25.0, 1),
];
pub const DCOEF: [f64; 6] = [0.0, 3.2, 0.0, 0.0, 0.0, 0.0]; // base, a, b, c, d, a*b
pub const DEMO_ITEMS: [(&str, [f64; 4]); 5] = [
    ("Automated fry station", [180.0, 94.0, 12.0, 92.0]),
    ("Salad assembly arm", [120.0, 88.0, 20.0, 96.0]),
    ("Noodle cooker line", [150.0, 97.0, 8.0, 90.0]),
    ("Coffee bar robot", [95.0, 92.0, 15.0, 94.0]),
    ("Dish return and sorting", [210.0, 70.0, 28.0, 78.0]),
];
#[derive(Debug, Clone)]
pub struct Row { pub name: String, pub score: f64, pub level: String, pub derived: f64, pub flags: Vec<String> }
#[derive(Debug, Clone)]
pub struct Result { pub items: Vec<Row>, pub average: f64, pub best: String, pub caution: usize, pub total_derived: f64 }
fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }
fn level(s: f64) -> &'static str { if s >= 75.0 { "strong" } else if s >= 55.0 { "steady" } else { "review" } }
pub fn analyze(items: &Value) -> std::result::Result<Result, String> {
    let arr = match items { Value::Arr(a) if !a.is_empty() => a, _ => return Err("items must be a non-empty list".into()) };
    let mut rows = Vec::new();
    for it in arr {
        let name = match it.get("name") { Some(Value::Str(s)) if !s.trim().is_empty() => s.clone(), _ => return Err("item name is required".into()) };
        let mut vals = [0.0; 4]; let mut score = 0.0; let mut flags = Vec::new();
        for (i, (key, max, weight, sign)) in FIELDS.iter().enumerate() {
            let v = match it.get(key) { Some(Value::Num(v)) if v.is_finite() && *v >= 0.0 => *v,
                _ => return Err(format!("field {} must be a finite number >= 0", key)) };
            vals[i] = v;
            let r = (v / max).min(1.0);
            score += weight * if *sign > 0 { r } else { 1.0 - r };
            if *sign < 0 && v > 0.75 * max { flags.push(format!("watch:{}", key)); }
        }
        score = round1(score);
        if score < 45.0 { flags.push("review".into()); }
        if score >= 80.0 { flags.push("strong".into()); }
        let derived = round1(DCOEF[0] + DCOEF[1]*vals[0] + DCOEF[2]*vals[1] + DCOEF[3]*vals[2] + DCOEF[4]*vals[3] + DCOEF[5]*vals[0]*vals[1]);
        rows.push(Row { name, score, level: level(score).into(), derived, flags });
    }
    let best = rows.iter().max_by(|a, b| a.score.partial_cmp(&b.score).unwrap()).unwrap().name.clone();
    let average = round1(rows.iter().map(|r| r.score).sum::<f64>() / rows.len() as f64);
    let caution = rows.iter().filter(|r| r.score < 55.0 || !r.flags.is_empty()).count();
    let total_derived = round1(rows.iter().map(|r| r.derived).sum());
    Ok(Result { items: rows, average, best, caution, total_derived })
}
pub fn demo() -> Result {
    let items: Vec<Value> = DEMO_ITEMS.iter().map(|(name, vals)| {
        let mut pairs = vec![("name".to_string(), Value::Str(name.to_string()))];
        for (i, f) in FIELDS.iter().enumerate() { pairs.push((f.0.to_string(), Value::Num(vals[i]))); }
        Value::Obj(pairs)
    }).collect();
    analyze(&Value::Arr(items)).unwrap()
}
pub fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"),
        '\n' => o.push_str("\\n"), c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) } }
    o
}
fn num(v: f64) -> String { if v == v.trunc() { format!("{:.1}", v) } else { format!("{}", v) } }
pub fn to_json(r: &Result) -> String {
    let items: Vec<String> = r.items.iter().map(|x| format!(
        "{{\"name\":\"{}\",\"score\":{},\"level\":\"{}\",\"derived\":{},\"flags\":[{}]}}",
        esc(&x.name), num(x.score), x.level, num(x.derived),
        x.flags.iter().map(|f| format!("\"{}\"", esc(f))).collect::<Vec<_>>().join(","))).collect();
    format!("{{\"agent\":\"{}\",\"date\":\"{}\",\"items\":[{}],\"summary\":{{\"count\":{},\"average\":{},\"best\":\"{}\",\"caution\":{},\"total_derived\":{}}}}}",
        AGENT, DATE, items.join(","), r.items.len(), num(r.average), esc(&r.best), r.caution, num(r.total_derived))
}
