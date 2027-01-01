use crate::module::{Module, ModuleError, Result};
use crate::utils::{parse_ipv4, parse_ports};

use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::thread;
use std::time::Duration;

pub struct TcpScanner {
    rhost: Ipv4Addr,
    rports: Vec<u16>,
    threads: u16,
}

impl TcpScanner {
    pub fn new(rhost: Ipv4Addr, rports: Vec<u16>, threads: u16) -> Self {
        Self {
            rhost,
            rports,
            threads,
        }
    }
}
impl Default for TcpScanner {
    fn default() -> Self {
        Self {
            rhost: Ipv4Addr::LOCALHOST,
            rports: (1..=1000).collect(),
            threads: 10,
        }
    }
}

impl Module for TcpScanner {
    fn name(&self) -> &str {
        "auxiliary/TcpScanner"
    }
    fn description(&self) -> &str {
        "Scan TCP ports for open, closed, or filtered responses"
    }

    fn list_args(&self) -> Vec<String> {
        vec![
            "RHOST".to_string(),
            "RPORTS".to_string(),
            "THREADS".to_string(),
        ]
    }

    fn set_param(&mut self, key: &str, value: &str) -> Result<()> {
        match key.to_uppercase().as_str() {
            "RHOST" => {
                self.rhost = parse_ipv4(value)?;

                Ok(())
            }
            "RPORTS" => {
                self.rports = parse_ports(value)?;

                Ok(())
            }
            "THREADS" => {
                let value = value
                    .parse::<u16>()
                    .map_err(|_| ModuleError::ParsingError(key.to_string()))?;
                self.threads = value;
                Ok(())
            }
            _ => Err(ModuleError::InvalidOption(key.to_string())),
        }
    }

    fn run(&mut self) -> Result<()> {
        println!(
            "Scanning {} ({} ports, {} threads)...",
            self.rhost,
            self.rports.len(),
            self.threads
        );
        if self.rports.is_empty() {
            return Err(ModuleError::MissingOption(
                "ports a scanner introuvable ".to_string(),
            ));
        } else if self.threads == 0 {
            return Err(ModuleError::InvalidOption(
                "ne peux pas etre un zero".to_string(),
            ));
        }

        let chunk_size = self.rports.len().div_ceil(usize::from(self.threads));
        let mut chunks = self.rports.chunks(chunk_size);
        let mut handles = Vec::new();

        for _ in 0..self.threads {
            let Some(chunk) = chunks.next() else {
                break;
            };
            let chunk = chunk.to_vec();
            let ip = self.rhost;

            let handle = thread::spawn(move || {
                for port in chunk {
                    let _ = scan_port(ip, port);
                }
            });

            handles.push(handle);
        }

        for handle in handles {
            let _ = handle.join();
        }
        println!("scan terminé");
        Ok(())
    }
}

fn scan_port(ip: Ipv4Addr, port: u16) -> Result<()> {
    let timeout = Duration::from_millis(200);
    let addr = SocketAddr::from((ip, port));
    match TcpStream::connect_timeout(&addr, timeout) {
        Ok(_) => {
            println!("{}:{} is open", ip, port);
            Ok(())
        }
        Err(_) => Err(ModuleError::ExecutionFailed(
            "tcp connexion erreur".to_string(),
        )),
    }
}
