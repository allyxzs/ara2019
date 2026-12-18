//! Minimal JSON parser (std only).
#[derive(Debug, Clone)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }
impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self { Value::Obj(p) => p.iter().find(|(k, _)| k == key).map(|(_, v)| v), _ => None }
    }
}
pub struct Parser<'a> { b: &'a [u8], i: usize }
pub fn parse(s: &str) -> Result<Value, String> {
    let mut p = Parser { b: s.as_bytes(), i: 0 };
    let v = p.value()?; p.ws();
    if p.i != p.b.len() { return Err("trailing characters".into()); }
    Ok(v)
}
impl<'a> Parser<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn peek(&mut self) -> Result<u8, String> { self.ws(); self.b.get(self.i).copied().ok_or("unexpected end".into()) }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek()? {
            b'{' => { self.i += 1; let mut pairs = Vec::new();
                if self.peek()? == b'}' { self.i += 1; return Ok(Value::Obj(pairs)); }
                loop { let k = match self.value()? { Value::Str(s) => s, _ => return Err("object key must be string".into()) };
                    if self.peek()? != b':' { return Err("expected :".into()); } self.i += 1;
                    let v = self.value()?; pairs.push((k, v));
                    match self.peek()? { b',' => self.i += 1, b'}' => { self.i += 1; break; } _ => return Err("expected , or }".into()) } }
                Ok(Value::Obj(pairs)) }
            b'[' => { self.i += 1; let mut items = Vec::new();
                if self.peek()? == b']' { self.i += 1; return Ok(Value::Arr(items)); }
                loop { items.push(self.value()?);
                    match self.peek()? { b',' => self.i += 1, b']' => { self.i += 1; break; } _ => return Err("expected , or ]".into()) } }
                Ok(Value::Arr(items)) }
            b'"' => Ok(Value::Str(self.string()?)),
            b't' => self.lit("true", Value::Bool(true)),
            b'f' => self.lit("false", Value::Bool(false)),
            b'n' => self.lit("null", Value::Null),
            _ => self.number(),
        }
    }
    fn lit(&mut self, s: &str, v: Value) -> Result<Value, String> {
        if self.b[self.i..].starts_with(s.as_bytes()) { self.i += s.len(); Ok(v) } else { Err("bad literal".into()) }
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
        std::str::from_utf8(&self.b[start..self.i]).map_err(|e| e.to_string())?
            .parse::<f64>().map(Value::Num).map_err(|e| e.to_string())
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; let mut out = String::new();
        loop {
            let c = *self.b.get(self.i).ok_or("unterminated string")?; self.i += 1;
            match c {
                b'"' => break,
                b'\\' => { let e = *self.b.get(self.i).ok_or("bad escape")?; self.i += 1;
                    match e { b'n' => out.push('\n'), b't' => out.push('\t'), b'r' => out.push('\r'),
                        b'u' => { let h = std::str::from_utf8(&self.b[self.i..self.i+4]).map_err(|e| e.to_string())?;
                            let cp = u32::from_str_radix(h, 16).map_err(|e| e.to_string())?; self.i += 4;
                            out.push(char::from_u32(cp).unwrap_or('\u{fffd}')); }
                        other => out.push(other as char) } }
                _ => { // copy full UTF-8 char
                    let mut buf = vec![c];
                    while self.i < self.b.len() && (self.b[self.i] & 0xC0) == 0x80 { buf.push(self.b[self.i]); self.i += 1; }
                    out.push_str(&String::from_utf8(buf).map_err(|e| e.to_string())?); }
            }
        }
        Ok(out)
    }
}
