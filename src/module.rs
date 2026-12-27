use std::fmt;

#[derive(Debug)]
pub enum ModuleError {
    MissingOption(String),
    ExecutionFailed(String),
}

impl fmt::Display for ModuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOption(k) => write!(f, "option manquante: {k}"),
            Self::ExecutionFailed(msg) => write!(f, "échec d'exécution: {msg}"),
        }
    }
}

pub type Result<T> = std::result::Result<T, ModuleError>;

pub trait Module {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    //fn run(&mut self) -> Result<()>;
    fn run(&self);
}
