//! PTY-backed web terminal sessions.
//!
//! Each `/ws/term` WebSocket gets its own embedded `ntc` shell (the same one
//! the TUI terminal panel spawns) running in the workspace root. PTY output
//! is sent as binary WebSocket frames straight to xterm.js; client text
//! messages carry JSON `{type:"input",data}` and `{type:"resize",cols,rows}`.

use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use serde_json::{json, Value};

use super::state::EditorServer;
use super::ws::{WsMessage, WsStream};

fn spawn_shell(server: &EditorServer) -> Result<(Box<dyn portable_pty::Child + Send + Sync>, Box<dyn Read + Send>, Box<dyn Write + Send>, Box<dyn portable_pty::MasterPty + Send>), String> {
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {}", e))?;
    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| format!("openpty: {}", e))?;
    let mut cmd = CommandBuilder::new(exe.to_string_lossy().as_ref());
    cmd.cwd(server.root());
    cmd.env("NTC_IN_EDITOR", "1");
    let term_unset = std::env::var("TERM")
        .map(|t| t.is_empty() || t == "dumb")
        .unwrap_or(true);
    if term_unset {
        cmd.env("TERM", "xterm-256color");
    }
    let child = pair
        .slave
        .spawn_command(cmd)
        .map_err(|e| format!("spawn: {}", e))?;
    let reader = pair
        .master
        .try_clone_reader()
        .map_err(|e| format!("pty reader: {}", e))?;
    let writer = pair
        .master
        .take_writer()
        .map_err(|e| format!("pty writer: {}", e))?;
    Ok((child, reader, writer, pair.master))
}

/// Drive one WebSocket terminal session until the client disconnects or the
/// shell exits.
pub fn serve(ws: WsStream, server: Arc<EditorServer>) {
    let writer = ws.writer();
    let (mut child, mut reader, pty_writer, master) = match spawn_shell(&server) {
        Ok(v) => v,
        Err(e) => {
            let _ = writer.send_text(&json!({ "type": "error", "message": e }).to_string());
            writer.send_close(1011);
            return;
        }
    };
    let pty_writer = Arc::new(Mutex::new(pty_writer));
    server.register_terminal(writer.clone());

    let out_writer = writer.clone();
    let out_thread = std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if out_writer.send_binary(&buf[..n]).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let _ = out_writer.send_text(&json!({ "type": "exit" }).to_string());
        out_writer.close_transport();
    });

    let mut ws = ws;
    loop {
        match ws.read_message() {
            Ok(Some(WsMessage::Text(text))) => {
                let Ok(value) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                match value.get("type").and_then(Value::as_str) {
                    Some("input") => {
                        if let Some(data) = value.get("data").and_then(Value::as_str) {
                            if let Ok(mut w) = pty_writer.lock() {
                                let _ = w.write_all(data.as_bytes());
                                let _ = w.flush();
                            }
                        }
                    }
                    Some("resize") => {
                        let cols = value
                            .get("cols")
                            .and_then(Value::as_u64)
                            .unwrap_or(80)
                            .clamp(20, 400) as u16;
                        let rows = value
                            .get("rows")
                            .and_then(Value::as_u64)
                            .unwrap_or(24)
                            .clamp(5, 200) as u16;
                        let _ = master.resize(PtySize {
                            rows,
                            cols,
                            pixel_width: 0,
                            pixel_height: 0,
                        });
                    }
                    _ => {}
                }
            }
            Ok(Some(WsMessage::Binary(data))) => {
                if let Ok(mut w) = pty_writer.lock() {
                    let _ = w.write_all(&data);
                    let _ = w.flush();
                }
            }
            Ok(None) | Err(_) => break,
        }
    }

    writer.close_transport();
    let _ = child.kill();
    let _ = child.wait();
    let _ = out_thread.join();
}

#[cfg(test)]
mod tests {
    #[test]
    fn pty_pair_is_available() {
        let pty = portable_pty::native_pty_system();
        let pair = pty.openpty(portable_pty::PtySize {
            rows: 10,
            cols: 40,
            pixel_width: 0,
            pixel_height: 0,
        });
        assert!(pair.is_ok());
    }
}
