use crate::auxiliary::tcp_scanner::TcpScanner;
use crate::module::Module;
use std::collections::HashMap;

pub struct Registry {
    modules: HashMap<String, fn() -> Box<dyn Module>>,
}

impl Registry {
    /// Initialise le registre et y enregistre tous les modules disponibles.
    pub fn new() -> Self {
        let mut registry: Registry = Self {
            modules: HashMap::new(),
        };

        let modules: Vec<fn() -> Box<dyn Module>> = vec![
            || Box::new(TcpScanner::default()),
            // || Box::new(VsftpdExploit::new()), // exemple
        ];

        for module in modules {
            registry.register(module);
        }

        registry
    }

    pub fn register(&mut self, module_fn: fn() -> Box<dyn Module>) {
        let instance = module_fn();
        let name = instance.name().to_string();
        self.modules.insert(name, module_fn);
    }

    pub fn create(&self, name: &str) -> Option<Box<dyn Module>> {
        self.modules.get(name).map(|factory| factory())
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
