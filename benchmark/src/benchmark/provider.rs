use super::process::Process;
use std::error::Error;
use std::fmt::Write;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{Instant, sleep, timeout};

async fn check_server_ready(address: SocketAddr) -> bool {
    let check = async {
        let mut stream = TcpStream::connect(address).await?;
        stream
            .write_all(b"GET /v1/models HTTP/1.0\r\nHost: localhost\r\n\r\n")
            .await?;
        let mut response = [0; 12];
        stream.read_exact(&mut response).await?;
        Ok::<_, io::Error>(response == *b"HTTP/1.1 200" || response == *b"HTTP/1.0 200")
    };
    matches!(timeout(Duration::from_secs(2), check).await, Ok(Ok(true)))
}

pub async fn wait_for_server(
    server: &mut Process,
    address: SocketAddr,
) -> Result<(), Box<dyn Error>> {
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        if let Some(status) = server.child.try_wait()? {
            return Err(format!("provider exited before becoming ready: {status}").into());
        }
        if check_server_ready(address).await {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(
                format!("provider at {address} did not become ready within 120 seconds").into(),
            );
        }
        sleep(Duration::from_millis(250)).await;
    }
}

pub async fn load_llama_model(address: SocketAddr, model: &str) -> Result<(), Box<dyn Error>> {
    let mut encoded_model = String::new();
    for byte in model.bytes() {
        write!(encoded_model, "%{byte:02X}").expect("writing to a string succeeds");
    }
    let load = async {
        let mut stream = TcpStream::connect(address).await?;
        let request = format!(
            "GET /props?model={encoded_model}&autoload=true HTTP/1.0\r\nHost: localhost\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).await?;
        let mut response = [0; 12];
        stream.read_exact(&mut response).await?;
        if response != *b"HTTP/1.1 200" && response != *b"HTTP/1.0 200" {
            return Err(io::Error::other(format!(
                "model {model} failed to load; check the provider log"
            )));
        }
        Ok::<(), io::Error>(())
    };
    timeout(Duration::from_secs(120), load)
        .await
        .map_err(|_| format!("model {model} did not load within 120 seconds"))??;
    Ok(())
}
