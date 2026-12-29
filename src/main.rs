use tokio::io::{AsyncWriteExt, AsyncReadExt, BufReader};

#[tokio::main]


async fn main()->anyhow::Result<()>{    
    let listener = tokio::net::TcpListener::bind("127.0.0.9=:8080").await?;
    println!("server listening on port 8080");
    loop {
        let (mut socket, addr) = listener.accept().await?;
        println!("New connection from: {}", addr);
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


async fn handle_client(mut socket: tokio::net::TcpStream) -> anyhow::Result<()> {
    let (reader, mut writer) = socket.split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    loop {
        line.clear();
        let bytes_read = reader.read_line(&mut line).await?;
        if bytes_read == 0 {
            break; // Connection closed
        }
        println!("Received: {}", line.trim_end());
        writer.write_all(line.as_bytes()).await?;
    }
    Ok(())
}