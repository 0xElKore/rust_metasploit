use crate::module::Module;

pub struct TcpScanner {}

impl TcpScanner {
    pub fn new() -> Self {
        Self {}
    }
}

impl Module for TcpScanner {
    fn name(&self) -> &str {
        "auxiliary/TcpScanner"
    }
    fn description(&self) -> &str {
        "scan ports for Open close response"
    }
    fn run(&self) {
        println!(
            " module : {} , description : {} is running",
            self.name(),
            self.description()
        )
    }
}
