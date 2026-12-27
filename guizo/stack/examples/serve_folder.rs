// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Serves the files of a folder over HTTP, and sends back each message of a WebSocket that opens `/echo`.
//!
//! Usage: serve_folder FOLDER [ADDRESS]
//! The address is 127.0.0.1:8080 if none is given. With port 0 the system chooses one, and the first line that
//! this prints says which.
//!
//! There is no TLS and no login here: whoever reaches the address reads the folder.

use files::serve::Files;
use http::response::Response;
use http::router::Router;
use server::{Call, Handler};
use std::env;
use std::net::TcpListener;
use std::process::ExitCode;
use std::time::Duration;
use ws::blocking::Socket;
use ws::connection::Connection;
use ws::decode::{Limits, Message};
use ws::handshake;

/// The most bytes that one message of a WebSocket may have.
const MAX_MESSAGE: usize = 1 << 20;
/// How long a WebSocket may say nothing before it is closed.
const SILENCE: Duration = Duration::from_secs(60);

/// The other end hears only what it said itself, so the page that opened it, its `Origin`, is not asked for.
fn echo(call: &Call) -> Response {
    let handshake = match handshake::accept(call.request, &[]) {
        Ok(handshake) => handshake,
        Err(refusal) => return refusal.response(),
    };
    handshake.response().switching(|stream, early| {
        if stream.set_read_timeout(Some(SILENCE)).is_err() {
            return;
        }
        let mut socket = Socket::new(stream, Connection::server(Limits::new(MAX_MESSAGE)), early);
        // An error here is a client that went away or broke the protocol. The connection ends in both cases.
        while let Ok(Some(message)) = socket.recv() {
            let sent = match message {
                Message::Text(text) => socket.send_text(&text),
                Message::Binary(data) => socket.send_binary(&data),
            };
            if sent.is_err() {
                return;
            }
        }
    })
}

fn run(folder: &str, address: &str) -> std::io::Result<()> {
    let files = Files::new(folder, "")?.redirect(true);
    let router = files.mount(Router::new().route("GET", "/echo", Box::new(echo) as Handler));
    let listener = TcpListener::bind(address)?;
    println!("http://{}/", listener.local_addr()?);
    // A thread for each connection. `server::serve_async` keeps to a few threads, and speaks only HTTP/1.1.
    server::serve(listener, router)
}

fn main() -> ExitCode {
    let words: Vec<String> = env::args().skip(1).collect();
    let (folder, address) = match words.as_slice() {
        [folder] => (folder.as_str(), "127.0.0.1:8080"),
        [folder, address] => (folder.as_str(), address.as_str()),
        _ => {
            eprintln!("usage: serve_folder FOLDER [ADDRESS]");
            return ExitCode::from(2);
        }
    };
    match run(folder, address) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("serve_folder: {error}");
            ExitCode::FAILURE
        }
    }
}
