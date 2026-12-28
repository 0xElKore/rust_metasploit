use crate::module::{Module, ModuleError, Result};
use crate::utils::{parse_ipv4, parse_ports};
use std::net::Ipv4Addr;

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
            rports: (0..=1000).collect(),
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
                    .map_err(|_| ModuleError::ParsingError("erreur parsing threads".to_string()))?;
                self.threads = value;
                Ok(())
            }
            _ => Err(ModuleError::InvalidOption("argument invalide ".to_string())),
        }
    }

    fn run(&mut self) -> Result<()> {
        // a implementer

        Ok(())
    }
}
