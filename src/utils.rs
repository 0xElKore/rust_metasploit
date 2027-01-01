use crate::module::ModuleError;
use crate::module::Result;
use std::net::Ipv4Addr;
use std::vec;

pub(crate) fn parse_ipv4(ip_arg: &str) -> Result<Ipv4Addr> {
    let addr: Ipv4Addr = ip_arg
        .parse()
        .map_err(|_| ModuleError::ParsingError(format!("adresse IPv4 invalide: {ip_arg}")))?;
    Ok(addr)
}

pub(crate) fn parse_ports(ports: &str) -> Result<Vec<u16>> {
    let ports = ports.trim();

    if ports.contains('-') {
        let (start_s, end_s) = ports
            .split_once('-')
            .ok_or_else(|| ModuleError::ParsingError("plage invalide".to_string()))?;
        let start = start_s
            .trim()
            .parse::<u16>()
            .map_err(|_| ModuleError::ParsingError("borne de début invalide".to_string()))?;
        let end = end_s
            .trim()
            .parse::<u16>()
            .map_err(|_| ModuleError::ParsingError("borne de fin invalide".to_string()))?;
        if start > end {
            return Err(ModuleError::ParsingError("plage invalide".to_string()));
        }
        Ok((start..=end).collect())
    } else if ports.contains(',') {
        let ports_vec: Vec<u16> = ports
            .split(',')
            .map(|p| {
                p.trim()
                    .parse::<u16>()
                    .map_err(|_| ModuleError::ParsingError("port invalide".to_string()))
            })
            .collect::<Result<Vec<u16>>>()?;

        Ok(ports_vec)
    } else {
        let port = ports
            .parse::<u16>()
            .map_err(|_| ModuleError::ParsingError("port invalide".to_string()))?;
        Ok(vec![port])
    }
}
