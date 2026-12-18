use std::io::{Read, Write};
use std::net::TcpListener;
use crate::json;
use crate::nucleo::{analyze, demo, esc, to_json, AGENT, PORT};
use crate::pagina::PAGE;
fn respond(stream: &mut std::net::TcpStream, code: u32, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 2019 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
    Ok(())
}
fn handle(s: &mut std::net::TcpStream) {
    let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
    let mut header_end = None; let mut content_len = 0usize;
    loop {
        match s.read(&mut chunk) { Ok(0) => break, Ok(m) => buf.extend_from_slice(&chunk[..m]), Err(_) => return }
        if header_end.is_none() {
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                for line in head.lines() {
                    if let Some(v) = line.strip_prefix("content-length:") { content_len = v.trim().parse().unwrap_or(0); }
                }
            }
        }
        if let Some(he) = header_end { if buf.len() >= he + content_len { break; } }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
    let mut line = head.lines().next().unwrap_or("").split_whitespace();
    let method = line.next().unwrap_or(""); let path = line.next().unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(s, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(s, 200, "application/json",
            &format!("{{\"ok\":true,\"agente\":\"{}\",\"porta\":{}}}", AGENT, PORT)),
        ("GET", "/api/demo") => respond(s, 200, "application/json", &to_json(&demo())),
        ("POST", "/api/lab") => {
            match json::parse(body).and_then(|v| analyze(v.get("items").cloned().as_ref().unwrap_or(&json::Value::Null))) {
                Ok(r) => respond(s, 200, "application/json", &to_json(&r)),
                Err(e) => respond(s, 400, "application/json", &format!("{{\"error\":\"{}\"}}", esc(&e))),
            }
        }
        _ => respond(s, 404, "application/json", "{\"error\":\"not found\"}"),
    }
}
