use stun::message::*;
use stun::xoraddr::*;
use tokio::net::UdpSocket;
use std::net::SocketAddr;
use log::{info, warn, error};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Logları başlat
    env_logger::init();

    let listen_addr = "0.0.0.0:3478";
    let socket = UdpSocket::bind(listen_addr).await?;
    info!("STUN server listening on {}", listen_addr);

    let mut buf = [0u8; 1500];

    loop {
        match socket.recv_from(&mut buf).await {
            Ok((len, src)) => {
                if let Err(e) = handle_request(&socket, &buf[..len], src).await {
                    warn!("Error handling request from {}: {}", src, e);
                }
            }
            Err(e) => {
                error!("UDP receive error: {}", e);
            }
        }
    }
}

async fn handle_request(socket: &UdpSocket, data: &[u8], src: SocketAddr) -> anyhow::Result<()> {
    // STUN mesajı parse et
    let mut msg = Message::new();
    if let Err(e) = msg.unmarshal_binary(data) {
        warn!("Invalid STUN message from {}: {}", src, e);
        return Ok(()); // Geçersiz paketleri sessizce yoksay
    }

    // Yalnızca Binding Request'leri yanıtla
    if msg.typ != BINDING_REQUEST {
        warn!("Ignoring non-binding request from {}", src);
        return Ok(());
    }

    info!("Received STUN Binding Request from {}", src);

    // Yanıt oluştur
    let mut res = Message::new();
    res.typ = BINDING_SUCCESS;
    res.transaction_id = msg.transaction_id;

    let xor_addr = XorMappedAddress {
        ip: match src.ip() {
            std::net::IpAddr::V4(ipv4) => ipv4.octets().into(),
            std::net::IpAddr::V6(ipv6) => ipv6.octets().into(),
        },
        port: src.port(),
    };
    xor_addr.add_to(&mut res)?;

    res.build(&[])?;
    socket.send_to(&res.raw, &src).await?;

    info!("Sent STUN Binding Success to {}", src);
    Ok(())
}
