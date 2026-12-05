use std::io;
use std::sync::Arc;

use super::store::ProfileStore;
use crate::storage::{CookieStore, StorageAreas};

pub(crate) async fn persist(
    store: Arc<ProfileStore>,
    cookies: Arc<CookieStore>,
    local_storage: Arc<StorageAreas>,
    indexed_db: Arc<StorageAreas>,
) -> io::Result<()> {
    tokio::task::spawn_blocking(move || {
        store.save_cookies(&cookies)?;
        store.save_local_storage(&local_storage)?;
        store.save_indexed_db(&indexed_db)
    })
    .await
    .map_err(io::Error::other)?
}
