use std::sync::Arc;
use tokio::sync::RwLock;

use crate::Item;

/// Swap this for a DB pool, HTTP client, config -- whatever your app needs.
/// We use an in-memory Vec so the template works with zero setup.
#[derive(Clone)]
pub struct AppState {
    pub items: Arc<RwLock<Vec<Item>>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            items: Arc::new(RwLock::new(Vec::new())),
        }
    }
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }
}
