use std::collections::HashMap;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use futures_util::stream::SplitSink;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::broadcast::error::RecvError;
use uuid::Uuid;

use crate::features::platform::auth::token::infrastructure::config::jwt_token_service::decode_access_token;
use crate::features::platform::notifications::infrastructure::messaging::notification_broadcaster;

pub async fn ws_handler(upgrade: WebSocketUpgrade) -> Response {
    let (socket_sender, mut socket_receiver) = tokio::sync::mpsc::unbounded_channel();
    laravel::task::spawn(async move {
        if let Some(socket) = socket_receiver.recv().await {
            handle_socket(socket).await;
        }
    });
    upgrade
        .protocols(["v12.stomp", "v11.stomp", "v10.stomp"])
        .on_upgrade(move |socket| async move {
            let _ = socket_sender.send(socket);
        })
}

struct StompFrame {
    command: String,
    headers: HashMap<String, String>,
    body: String,
}

enum FrameFlow {
    Continue,
    Close,
}

struct Session {
    allowed_destination: String,
    connected: bool,
    subscriptions: HashMap<String, String>,
}

async fn handle_socket(socket: WebSocket) {
    let (mut sender, mut receiver) = socket.split();
    let mut buffer = String::new();
    let mut session = Session {
        allowed_destination: String::new(),
        connected: false,
        subscriptions: HashMap::new(),
    };
    let mut events = notification_broadcaster::subscribe();
    let mut heartbeat = tokio::time::interval(Duration::from_secs(10));

    loop {
        tokio::select! {
            _ = heartbeat.tick(), if session.connected => {
                if sender.send(Message::Text("\n".into())).await.is_err() {
                    break;
                }
            }
            incoming = receiver.next() => {
                let Some(Ok(message)) = incoming else { break; };
                match message {
                    Message::Text(text) => {
                        buffer.push_str(&text);
                        if let FrameFlow::Close = process_buffer(&mut buffer, &mut session, &mut sender).await {
                            break;
                        }
                    }
                    Message::Binary(bytes) => {
                        buffer.push_str(&String::from_utf8_lossy(&bytes));
                        if let FrameFlow::Close = process_buffer(&mut buffer, &mut session, &mut sender).await {
                            break;
                        }
                    }
                    Message::Ping(payload) => {
                        let _ = sender.send(Message::Pong(payload)).await;
                    }
                    Message::Pong(_) => {}
                    Message::Close(_) => break,
                }
            }
            event = events.recv() => {
                match event {
                    Ok(event) if session.connected => {
                        for (subscription_id, destination) in &session.subscriptions {
                            if destination != &event.destination {
                                continue;
                            }
                            let message = encode_frame(
                                "MESSAGE",
                                &[
                                    ("destination", destination.clone()),
                                    ("message-id", Uuid::new_v4().to_string()),
                                    ("subscription", subscription_id.clone()),
                                    ("content-type", "application/json".to_owned()),
                                ],
                                &event.payload.to_string(),
                            );
                            if sender.send(Message::Text(message.into())).await.is_err() {
                                return;
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => break,
                }
            }
        }
    }

    let _ = sender.close().await;
}

async fn process_buffer(
    buffer: &mut String,
    session: &mut Session,
    sender: &mut SplitSink<WebSocket, Message>,
) -> FrameFlow {
    loop {
        trim_heartbeats(buffer);
        let Some(end) = buffer.find('\0') else {
            break;
        };
        let raw: String = buffer.drain(..=end).collect();
        let raw = &raw[..raw.len() - 1];
        let Some(frame) = parse_frame(raw) else {
            continue;
        };
        if let FrameFlow::Close = handle_frame(frame, session, sender).await {
            return FrameFlow::Close;
        }
    }
    FrameFlow::Continue
}

fn trim_heartbeats(buffer: &mut String) {
    loop {
        if buffer.starts_with("\r\n") {
            buffer.drain(..2);
        } else if buffer.starts_with('\n') {
            buffer.drain(..1);
        } else {
            break;
        }
    }
}

fn parse_frame(raw: &str) -> Option<StompFrame> {
    let normalized = raw.replace("\r\n", "\n");
    let trimmed = normalized.trim_start_matches('\n');
    if trimmed.trim().is_empty() {
        return None;
    }
    let (head, body) = trimmed.split_once("\n\n").unwrap_or((trimmed, ""));
    let mut lines = head.split('\n');
    let command = lines.next()?.trim().to_ascii_uppercase();
    let mut headers = HashMap::new();
    for line in lines {
        if let Some((key, value)) = line.split_once(':') {
            headers.insert(key.trim().to_ascii_lowercase(), value.trim().to_owned());
        }
    }
    Some(StompFrame {
        command,
        headers,
        body: body.to_owned(),
    })
}

async fn handle_frame(
    frame: StompFrame,
    session: &mut Session,
    sender: &mut SplitSink<WebSocket, Message>,
) -> FrameFlow {
    match frame.command.as_str() {
        "CONNECT" | "STOMP" => {
            let token = frame
                .headers
                .get("authorization")
                .and_then(|value| value.strip_prefix("Bearer ").or_else(|| value.strip_prefix("bearer ")))
                .map(str::trim);
            let Some(token) = token else {
                send_error(sender, "Missing authorization token").await;
                return FrameFlow::Close;
            };
            let Ok(user) = decode_access_token(token) else {
                send_error(sender, "Invalid authorization token").await;
                return FrameFlow::Close;
            };
            session.allowed_destination = if user.role == "PORTAL_CUSTOMER" {
                notification_broadcaster::customer_destination(user.id)
            } else {
                notification_broadcaster::user_destination(user.id)
            };
            session.connected = true;
            let connected = encode_frame(
                "CONNECTED",
                &[
                    ("version", "1.2".to_owned()),
                    ("heart-beat", "10000,10000".to_owned()),
                    ("server", "Parsun".to_owned()),
                    ("content-type", "text/plain".to_owned()),
                ],
                "",
            );
            if sender.send(Message::Text(connected.into())).await.is_err() {
                return FrameFlow::Close;
            }
            FrameFlow::Continue
        }
        "SUBSCRIBE" => {
            if !session.connected {
                return FrameFlow::Close;
            }
            let destination = frame.headers.get("destination").cloned().unwrap_or_default();
            let subscription_id = frame
                .headers
                .get("id")
                .cloned()
                .unwrap_or_else(|| Uuid::new_v4().to_string());
            if destination != session.allowed_destination {
                send_error(sender, "Forbidden destination").await;
                return FrameFlow::Continue;
            }
            session.subscriptions.insert(subscription_id, destination);
            if let Some(receipt) = frame.headers.get("receipt") {
                let receipt_frame = encode_frame("RECEIPT", &[("receipt-id", receipt.clone())], "");
                let _ = sender.send(Message::Text(receipt_frame.into())).await;
            }
            FrameFlow::Continue
        }
        "UNSUBSCRIBE" => {
            if let Some(id) = frame.headers.get("id") {
                session.subscriptions.remove(id);
            }
            if let Some(receipt) = frame.headers.get("receipt") {
                let receipt_frame = encode_frame("RECEIPT", &[("receipt-id", receipt.clone())], "");
                let _ = sender.send(Message::Text(receipt_frame.into())).await;
            }
            FrameFlow::Continue
        }
        "DISCONNECT" => {
            if let Some(receipt) = frame.headers.get("receipt") {
                let receipt_frame = encode_frame("RECEIPT", &[("receipt-id", receipt.clone())], "");
                let _ = sender.send(Message::Text(receipt_frame.into())).await;
            }
            FrameFlow::Close
        }
        _ => FrameFlow::Continue,
    }
}

async fn send_error(sender: &mut SplitSink<WebSocket, Message>, message: &str) {
    let frame = encode_frame(
        "ERROR",
        &[
            ("message", message.to_owned()),
            ("content-type", "text/plain".to_owned()),
        ],
        message,
    );
    let _ = sender.send(Message::Text(frame.into())).await;
}

fn encode_frame(command: &str, headers: &[(&str, String)], body: &str) -> String {
    let mut frame = String::with_capacity(64 + body.len());
    frame.push_str(command);
    frame.push('\n');
    for (key, value) in headers {
        frame.push_str(key);
        frame.push(':');
        frame.push_str(value);
        frame.push('\n');
    }
    frame.push('\n');
    frame.push_str(body);
    frame.push('\0');
    frame
}
