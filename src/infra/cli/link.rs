use std::io::IsTerminal;
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use qrcode::QrCode;
use qrcode::render::unicode::Dense1x2;

use crate::infra::tailscale;

const PROBE: Duration = Duration::from_millis(300);

fn paint(text: &str, code: &str) -> String {
    if std::io::stdout().is_terminal() { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_owned() }
}

pub fn show(port: u16) {
    let host = tailscale::host();
    let url = host.as_ref().map_or_else(|| format!("http://127.0.0.1:{port}"), |host| format!("https://{host}:{port}"));
    let running = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), PROBE).is_ok();

    if let Ok(code) = QrCode::new(&url) {
        let image = code.render::<Dense1x2>().dark_color(Dense1x2::Light).light_color(Dense1x2::Dark).build();
        println!("{image}");
    }

    let state = if running { paint("rodando", "32") } else { paint("parado", "33") };
    println!("  {} · {state}", paint("puppet", "1"));
    println!("  {}", paint(&url, "1;4"));
    if !running {
        println!("  {}", paint("suba com: systemctl --user start puppet", "2"));
    }
    if host.is_none() {
        println!("  {}", paint("sem Tailscale: o link só abre nesta máquina", "2"));
    }
    println!("  {}", paint("No celular, abra o link e use \"Adicionar à tela inicial\".", "2"));
}
