//! Minimal RFC 6455 WebSocket implementation for the web terminal.
//!
//! Only what xterm.js needs: HTTP upgrade handshake, client frames (masked),
//! server frames (unmasked), fragmentation reassembly, ping/pong and close.
//! Keeping this local avoids adding a full async server stack for a single
//! endpoint.

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use sha1::{Digest, Sha1};

const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
/// Largest client message accepted (terminal input is tiny; cap protects the
/// server from a malformed or hostile frame length).
pub const MAX_FRAME_PAYLOAD: usize = 1024 * 1024;

pub fn is_upgrade(headers: &HashMap<String, String>) -> bool {
    let upgrade = headers
        .get("upgrade")
        .map(|v| v.eq_ignore_ascii_case("websocket"))
        .unwrap_or(false);
    let connection = headers
        .get("connection")
        .map(|v| {
            v.split(',')
                .any(|part| part.trim().eq_ignore_ascii_case("upgrade"))
        })
        .unwrap_or(false);
    upgrade && connection && headers.contains_key("sec-websocket-key")
}

/// Compute `Sec-WebSocket-Accept` from the client key.
pub fn accept_key(client_key: &str) -> String {
    let mut hasher = Sha1::new();
    hasher.update(client_key.trim().as_bytes());
    hasher.update(WS_GUID.as_bytes());
    base64::engine::general_purpose::STANDARD.encode(hasher.finalize())
}

#[derive(Debug, Clone)]
pub enum WsMessage {
    Text(String),
    Binary(Vec<u8>),
}

struct Frame {
    fin: bool,
    opcode: u8,
    payload: Vec<u8>,
}

fn encode_frame(fin: bool, opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 10);
    out.push(if fin { 0x80 } else { 0 } | (opcode & 0x0f));
    let len = payload.len();
    if len < 126 {
        out.push(len as u8);
    } else if len <= u16::MAX as usize {
        out.push(126);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        out.push(127);
        out.extend_from_slice(&(len as u64).to_be_bytes());
    }
    out.extend_from_slice(payload);
    out
}

fn read_frame<R: Read>(reader: &mut R) -> io::Result<Frame> {
    let mut head = [0u8; 2];
    reader.read_exact(&mut head)?;
    let fin = head[0] & 0x80 != 0;
    let opcode = head[0] & 0x0f;
    let masked = head[1] & 0x80 != 0;
    let len_marker = head[1] & 0x7f;
    let len: usize = match len_marker {
        126 => {
            let mut b = [0u8; 2];
            reader.read_exact(&mut b)?;
            u16::from_be_bytes(b) as usize
        }
        127 => {
            let mut b = [0u8; 8];
            reader.read_exact(&mut b)?;
            let n = u64::from_be_bytes(b);
            if n > MAX_FRAME_PAYLOAD as u64 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "websocket frame too large",
                ));
            }
            n as usize
        }
        n => n as usize,
    };
    if len > MAX_FRAME_PAYLOAD {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "websocket frame too large",
        ));
    }
    let mut mask = [0u8; 4];
    if masked {
        reader.read_exact(&mut mask)?;
    }
    let mut payload = vec![0u8; len];
    if len > 0 {
        reader.read_exact(&mut payload)?;
    }
    if masked {
        for (i, byte) in payload.iter_mut().enumerate() {
            *byte ^= mask[i % 4];
        }
    }
    Ok(Frame {
        fin,
        opcode,
        payload,
    })
}

/// Cloneable write handle for a connected WebSocket.
#[derive(Clone)]
pub struct WsWriter {
    stream: Arc<Mutex<TcpStream>>,
    closed: Arc<AtomicBool>,
}

impl WsWriter {
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Relaxed)
    }

    fn write_frame(&self, fin: bool, opcode: u8, payload: &[u8]) -> io::Result<()> {
        if self.is_closed() {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "socket closed"));
        }
        let frame = encode_frame(fin, opcode, payload);
        let mut guard = self
            .stream
            .lock()
            .map_err(|_| io::Error::new(io::ErrorKind::Other, "socket lock poisoned"))?;
        guard.write_all(&frame)?;
        guard.flush()
    }

    pub fn send_text(&self, text: &str) -> io::Result<()> {
        self.write_frame(true, 0x1, text.as_bytes())
    }

    pub fn send_binary(&self, data: &[u8]) -> io::Result<()> {
        self.write_frame(true, 0x2, data)
    }

    pub fn send_pong(&self, data: &[u8]) -> io::Result<()> {
        self.write_frame(true, 0xA, data)
    }

    pub fn send_close(&self, code: u16) {
        let mut payload = Vec::new();
        payload.extend_from_slice(&code.to_be_bytes());
        let _ = self.write_frame(true, 0x8, &payload);
        self.close_transport();
    }

    pub fn close_transport(&self) {
        self.closed.store(true, Ordering::Relaxed);
        if let Ok(stream) = self.stream.lock() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

/// Connected WebSocket: owns the read half and hands out [`WsWriter`] clones.
pub struct WsStream {
    reader: TcpStream,
    writer: WsWriter,
}

impl WsStream {
    /// Complete the HTTP 101 handshake. `stream` must already have had its
    /// request head read; it is consumed into the WebSocket transport.
    pub fn accept(mut stream: TcpStream, headers: &HashMap<String, String>) -> io::Result<Self> {
        let key = headers
            .get("sec-websocket-key")
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing websocket key"))?;
        let accept = accept_key(&key);
        let response = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
            accept
        );
        stream.write_all(response.as_bytes())?;
        stream.flush()?;
        // Block until the peer sends a frame or the transport is closed. The
        // HTTP read timeout from the handshake must not leak into the socket:
        // an idle terminal would otherwise wake up twice a second forever.
        let _ = stream.set_read_timeout(None);
        let reader = stream.try_clone()?;
        let writer = WsWriter {
            stream: Arc::new(Mutex::new(stream)),
            closed: Arc::new(AtomicBool::new(false)),
        };
        Ok(Self { reader, writer })
    }

    pub fn writer(&self) -> WsWriter {
        self.writer.clone()
    }

    pub fn is_closed(&self) -> bool {
        self.writer.is_closed()
    }

    /// Read the next complete data message. `Ok(None)` means the peer closed
    /// or the transport was closed locally. Ping frames are answered
    /// automatically; fragmented text/binary frames are reassembled.
    pub fn read_message(&mut self) -> io::Result<Option<WsMessage>> {
        let mut assembled: Vec<u8> = Vec::new();
        let mut msg_opcode: Option<u8> = None;
        loop {
            if self.is_closed() {
                return Ok(None);
            }
            let frame = match read_frame(&mut self.reader) {
                Ok(f) => f,
                Err(e)
                    if e.kind() == io::ErrorKind::WouldBlock
                        || e.kind() == io::ErrorKind::TimedOut =>
                {
                    if self.is_closed() {
                        return Ok(None);
                    }
                    continue;
                }
                Err(e)
                    if e.kind() == io::ErrorKind::UnexpectedEof
                        || e.kind() == io::ErrorKind::ConnectionReset
                        || e.kind() == io::ErrorKind::BrokenPipe =>
                {
                    return Ok(None);
                }
                Err(e) => return Err(e),
            };
            match frame.opcode {
                0x8 => {
                    // Close: echo close and end the session.
                    let code = if frame.payload.len() >= 2 {
                        u16::from_be_bytes([frame.payload[0], frame.payload[1]])
                    } else {
                        1000
                    };
                    let _ = self.writer.write_frame(true, 0x8, &code.to_be_bytes());
                    self.writer.close_transport();
                    return Ok(None);
                }
                0x9 => {
                    let _ = self.writer.send_pong(&frame.payload);
                    continue;
                }
                0xA => continue,
                0x1 | 0x2 => {
                    msg_opcode = Some(frame.opcode);
                    assembled = frame.payload;
                    if frame.fin {
                        break;
                    }
                }
                0x0 => {
                    if msg_opcode.is_none() {
                        continue;
                    }
                    if assembled.len() + frame.payload.len() > MAX_FRAME_PAYLOAD {
                        let _ = self.writer.send_close(1009);
                        return Ok(None);
                    }
                    assembled.extend_from_slice(&frame.payload);
                    if frame.fin {
                        break;
                    }
                }
                _ => continue,
            }
        }
        match msg_opcode {
            Some(0x1) => Ok(Some(WsMessage::Text(
                String::from_utf8_lossy(&assembled).into_owned(),
            ))),
            Some(0x2) => Ok(Some(WsMessage::Binary(assembled))),
            _ => Ok(None),
        }
    }
}

/// Write a frame with masking, used by tests and as the exact inverse of
/// [`read_frame`].
#[cfg(test)]
pub fn encode_masked_frame(opcode: u8, payload: &[u8], mask: [u8; 4]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 14);
    out.push(0x80 | (opcode & 0x0f));
    let len = payload.len();
    if len < 126 {
        out.push(0x80 | len as u8);
    } else if len <= u16::MAX as usize {
        out.push(0x80 | 126);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        out.push(0x80 | 127);
        out.extend_from_slice(&(len as u64).to_be_bytes());
    }
    out.extend_from_slice(&mask);
    for (i, b) in payload.iter().enumerate() {
        out.push(b ^ mask[i % 4]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc6455_handshake_example() {
        assert_eq!(
            accept_key("dGhlIHNhbXBsZSBub25jZQ=="),
            "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
        );
    }

    #[test]
    fn frame_roundtrip_and_unmask() {
        let payload = b"{\"type\":\"input\",\"data\":\"hi\"}";
        let mask = [0x12, 0x34, 0x56, 0x78];
        let wire = encode_masked_frame(0x1, payload, mask);
        let mut cursor = std::io::Cursor::new(wire);
        let frame = read_frame(&mut cursor).unwrap();
        assert!(frame.fin);
        assert_eq!(frame.opcode, 0x1);
        assert_eq!(frame.payload, payload);
    }

    #[test]
    fn long_payload_uses_16bit_length() {
        let payload = vec![b'a'; 300];
        let wire = encode_masked_frame(0x2, &payload, [1, 2, 3, 4]);
        let mut cursor = std::io::Cursor::new(wire);
        let frame = read_frame(&mut cursor).unwrap();
        assert_eq!(frame.payload, payload);
    }

    #[test]
    fn upgrade_header_detection() {
        let mut headers = HashMap::new();
        assert!(!is_upgrade(&headers));
        headers.insert("upgrade".into(), "websocket".into());
        headers.insert("connection".into(), "keep-alive, Upgrade".into());
        headers.insert("sec-websocket-key".into(), "abc".into());
        assert!(is_upgrade(&headers));
    }
}
