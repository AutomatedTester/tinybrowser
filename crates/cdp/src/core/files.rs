use std::future::Future;
use std::pin::Pin;

use serde_json::Value;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Debug)]
pub enum FileReadError {
    Failed(String),
    Invalid(String),
}

pub trait FileReader: Send + Sync {
    fn read_files(&self, paths: Vec<String>) -> BoxFuture<'_, Result<Vec<Value>, FileReadError>>;
}
