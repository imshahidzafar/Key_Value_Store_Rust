mod command;
mod store;
use command::Command;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use std::sync::Arc;
use store::KeyValueStore;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8079").await?;
    println!("server listening on port 8079");

    let store = Arc::new(KeyValueStore::default()); // Create a shared store instance
    loop {
        let (socket, addr) = listener.accept().await?;
        println!("New connection from: {}", addr);

        tokio::spawn(async move {
            if let Err(e) = handle_client(socket).await {
                eprintln!("Error handling client {}: {:?}", addr, e);
            }
        });
    }
}

async fn handle_client(socket: tokio::net::TcpStream) -> anyhow::Result<()> {
    let (reader, mut writer) = socket.into_split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    loop {
        line.clear();
        let bytes_read = reader.read_line(&mut line).await?;
        if bytes_read == 0 {
            break; // Connection closed
        }
        println!("Received: {}", line.trim_end());

        let command = Command::parse(&line);
        match command {
            Command::Set { key, value } => {
                // Handle SET command
                store.set(key, value).await?;
                writer.write_all(b"OK\n").await?;
            }
            Command::Get { key } => {
                // Handle GET command
                if let Some(value) = store.get(&key).await? {
                    writer
                        .write_all(format!("Value: {}\n", value).as_bytes())
                        .await?;
                } else {
                    writer.write_all(b"Key not found\n").await?;
                }
            }
            Command::Delete { key } => {
                // Handle DELETE command
               if store.delete(&key).await? {
                    writer.write_all(b"Deleted\n").await?;
                } else {
                    writer.write_all(b"Key not found\n").await?;
                }
            }
            Command::Unknown => {
                println!("Unknown command");
                writer.write_all(b"Unknown command\n").await?;
            }
        }

        writer.write_all(line.as_bytes()).await?;
    }
    Ok(())
}
