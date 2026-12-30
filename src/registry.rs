use crate::auxiliary::tcp_scanner::TcpScanner;
use crate::module::Module;
use std::collections::HashMap;

pub struct Registry {
    modules: HashMap<String, Box<dyn Module>>,
}

impl Registry {
    /// Initialise le registre et y enregistre tous les modules disponibles.
    pub fn new() -> Self {
        let mut registry: Registry = Self {
            modules: HashMap::new(),
        };

        let modules: Vec<Box<dyn Module>> = vec![
            Box::new(TcpScanner::default()),
            // Box::new(VsftpdExploit::new()) // exemple
        ];

        for module in modules {
            registry.register(module);
        }

        registry
    }

    pub fn register(&mut self, module: Box<dyn Module>) {
        self.modules.insert(module.name().to_string(), module);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Module> {
        if let Some(m) = self.modules.get(name) {
            Some(m.as_ref())
        } else {
            None
        }
    }

    // pub fn get_mut(&mut self, name: &str) -> Option<&mut dyn Module> {
    //     if let Some(m) = self.modules.get_mut(name) {
    //         Some(m.as_mut())
    //     } else {
    //         None
    //     }
    // }

    pub fn list(&self, prefix: &str) -> Vec<&str> {
        self.modules
            .keys()
            .map(String::as_str)
            .filter(|name| name.starts_with(prefix))
            .collect()
    }
}
