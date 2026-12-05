use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use net::{CookieRecord, CookieSameSite};

use super::Profile;
use super::store::ProfileStorage;
use crate::storage::{CookieStore, StorageAreas};

const COOKIES_VERSION: &str = "tinybrowser-cookies-v1";
const LOCAL_STORAGE_VERSION: &str = "tinybrowser-localstorage-v1";
const INDEXED_DB_VERSION: &str = "tinybrowser-indexeddb-v1";
static COOKIE_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

impl ProfileStorage for ProfileStore {
    fn load_cookies(&self, cookies: &CookieStore) -> io::Result<()> {
        ProfileStore::load_cookies(self, cookies)
    }

    fn save_cookies(&self, cookies: &CookieStore) -> io::Result<()> {
        ProfileStore::save_cookies(self, cookies)
    }

    fn load_local_storage(&self, storage: &StorageAreas) -> io::Result<()> {
        ProfileStore::load_local_storage(self, storage)
    }

    fn save_local_storage(&self, storage: &StorageAreas) -> io::Result<()> {
        ProfileStore::save_local_storage(self, storage)
    }

    fn load_indexed_db(&self, storage: &StorageAreas) -> io::Result<()> {
        ProfileStore::load_indexed_db(self, storage)
    }

    fn save_indexed_db(&self, storage: &StorageAreas) -> io::Result<()> {
        ProfileStore::save_indexed_db(self, storage)
    }
}

pub(crate) struct ProfileStore {
    root: PathBuf,
    _lock: File,
    disk: Mutex<()>,
}

impl ProfileStore {
    pub(crate) fn open_in(data_home: &Path, profile: &Profile) -> io::Result<Self> {
        let root = data_home
            .join("tinybrowser")
            .join("profiles")
            .join(profile.name().as_str());
        create_private_dir(&root)?;
        let lock = private_options().create(true).open(root.join("lock"))?;
        lock.try_lock().map_err(io::Error::from)?;
        Ok(Self {
            root,
            _lock: lock,
            disk: Mutex::new(()),
        })
    }

    pub(crate) fn load_cookies(&self, cookies: &CookieStore) -> io::Result<()> {
        let path = self.cookies_path();
        let _disk = self.lock_disk();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        let records = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|text| parse_cookies(text).ok());
        if let Some(records) = records {
            cookies.import(records);
            return Ok(());
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        fs::rename(
            &path,
            path.with_file_name(format!("cookies.corrupt.{stamp}")),
        )?;
        Ok(())
    }

    pub(crate) fn save_cookies(&self, cookies: &CookieStore) -> io::Result<()> {
        let _disk = self.lock_disk();
        let encoded = encode_cookies(&cookies.export());
        let seq = COOKIE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        write_atomically(&self.root, "cookies", seq, &encoded)
    }

    fn lock_disk(&self) -> std::sync::MutexGuard<'_, ()> {
        self.disk
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(crate) fn load_local_storage(&self, storage: &StorageAreas) -> io::Result<()> {
        self.load_areas("localstorage", LOCAL_STORAGE_VERSION, storage)
    }

    pub(crate) fn load_indexed_db(&self, storage: &StorageAreas) -> io::Result<()> {
        self.load_areas("indexeddb", INDEXED_DB_VERSION, storage)
    }

    fn load_areas(&self, file: &str, version: &str, storage: &StorageAreas) -> io::Result<()> {
        let path = self.root.join(file);
        let _disk = self.lock_disk();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        let rows = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|text| parse_areas(text, version).ok());
        if let Some(rows) = rows {
            storage.import(rows);
            return Ok(());
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        fs::rename(
            &path,
            path.with_file_name(format!("{file}.corrupt.{stamp}")),
        )?;
        Ok(())
    }

    pub(crate) fn save_local_storage(&self, storage: &StorageAreas) -> io::Result<()> {
        self.save_areas("localstorage", LOCAL_STORAGE_VERSION, storage)
    }

    pub(crate) fn save_indexed_db(&self, storage: &StorageAreas) -> io::Result<()> {
        self.save_areas("indexeddb", INDEXED_DB_VERSION, storage)
    }

    fn save_areas(&self, file: &str, version: &str, storage: &StorageAreas) -> io::Result<()> {
        let _disk = self.lock_disk();
        if !storage.is_dirty() {
            return Ok(());
        }
        let encoded = encode_areas(&storage.export(), version);
        let seq = COOKIE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        write_atomically(&self.root, file, seq, &encoded)?;
        storage.mark_clean();
        Ok(())
    }

    fn cookies_path(&self) -> PathBuf {
        self.root.join("cookies")
    }
}

fn create_private_dir(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(path)
}

fn private_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    options
}

fn write_atomically(dir: &Path, name: &str, seq: u64, body: &str) -> io::Result<()> {
    create_private_dir(dir)?;
    let path = dir.join(name);
    let tmp = dir.join(format!("{name}.{}.{seq}.tmp", std::process::id()));
    let write_result = (|| {
        let mut file = private_options().create_new(true).open(&tmp)?;
        file.write_all(body.as_bytes())?;
        file.sync_all()?;
        fs::rename(&tmp, &path)?;
        File::open(dir)?.sync_all()
    })();
    if let Err(error) = write_result {
        let _remove_result = fs::remove_file(&tmp);
        return Err(error);
    }
    Ok(())
}

fn encode_cookies(records: &[CookieRecord]) -> String {
    let mut out = String::from(COOKIES_VERSION);
    out.push('\n');
    for record in records {
        push_escaped(&mut out, &record.name);
        out.push('\t');
        push_escaped(&mut out, &record.value);
        out.push('\t');
        out.push_str(&optional_millis(record.expiry));
        out.push('\t');
        push_escaped(&mut out, &record.domain);
        out.push('\t');
        push_escaped(&mut out, &record.path);
        out.push('\t');
        out.push_str(&unix_millis(record.created).to_string());
        out.push('\t');
        out.push_str(&unix_millis(record.last_access).to_string());
        out.push('\t');
        out.push(if record.host_only { '1' } else { '0' });
        out.push('\t');
        out.push(if record.secure { '1' } else { '0' });
        out.push('\t');
        out.push(if record.http_only { '1' } else { '0' });
        out.push('\t');
        out.push_str(same_site_token(record.same_site));
        out.push('\t');
        if let Some(key) = &record.partition_key {
            push_escaped(&mut out, key);
        }
        out.push('\n');
    }
    out
}

fn parse_cookies(text: &str) -> io::Result<Vec<CookieRecord>> {
    let mut lines = text.lines();
    let Some(version) = lines.next() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "empty cookie file",
        ));
    };
    if version != COOKIES_VERSION {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unsupported cookie file",
        ));
    }
    let mut records = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        records.push(parse_cookie_line(line)?);
    }
    Ok(records)
}

fn parse_cookie_line(line: &str) -> io::Result<CookieRecord> {
    let mut parts = line.split('\t');
    let name = unescape(next_field(&mut parts, "name")?);
    let value = unescape(next_field(&mut parts, "value")?);
    let expiry = parse_optional_millis(next_field(&mut parts, "expiry")?)?;
    let domain = unescape(next_field(&mut parts, "domain")?);
    let path = unescape(next_field(&mut parts, "path")?);
    let created = millis_to_time(parse_i64(next_field(&mut parts, "created")?)?);
    let last_access = millis_to_time(parse_i64(next_field(&mut parts, "last_access")?)?);
    let host_only = parse_flag(next_field(&mut parts, "host_only")?)?;
    let secure = parse_flag(next_field(&mut parts, "secure")?)?;
    let http_only = parse_flag(next_field(&mut parts, "http_only")?)?;
    let same_site = parse_same_site(next_field(&mut parts, "same_site")?)?;
    let partition_key = parts.next().map(unescape).filter(|key| !key.is_empty());
    Ok(CookieRecord {
        name,
        value,
        expiry,
        domain,
        path,
        created,
        last_access,
        host_only,
        secure,
        http_only,
        same_site,
        partition_key,
    })
}

fn next_field<'a>(parts: &mut std::str::Split<'a, char>, name: &str) -> io::Result<&'a str> {
    parts.next().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("missing cookie field {name}"),
        )
    })
}

fn push_escaped(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
}

fn unescape(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('\\') | None => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
        }
    }
    out
}

fn unix_millis(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_millis()).unwrap_or(i64::MAX),
        Err(error) => -i64::try_from(error.duration().as_millis()).unwrap_or(i64::MAX),
    }
}

fn millis_to_time(millis: i64) -> SystemTime {
    let duration = Duration::from_millis(millis.unsigned_abs());
    if millis >= 0 {
        UNIX_EPOCH + duration
    } else {
        UNIX_EPOCH.checked_sub(duration).unwrap_or(UNIX_EPOCH)
    }
}

fn optional_millis(time: Option<SystemTime>) -> String {
    time.map_or_default(|expiry| unix_millis(expiry).to_string())
}

fn parse_optional_millis(raw: &str) -> io::Result<Option<SystemTime>> {
    if raw.is_empty() {
        return Ok(None);
    }
    Ok(Some(millis_to_time(parse_i64(raw)?)))
}

fn parse_i64(raw: &str) -> io::Result<i64> {
    raw.parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "cookie timestamp"))
}

fn parse_flag(raw: &str) -> io::Result<bool> {
    match raw {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(io::Error::new(io::ErrorKind::InvalidData, "cookie flag")),
    }
}

fn same_site_token(value: CookieSameSite) -> &'static str {
    match value {
        CookieSameSite::Strict => "Strict",
        CookieSameSite::Lax => "Lax",
        CookieSameSite::None => "None",
        CookieSameSite::Default => "Default",
    }
}

fn parse_same_site(raw: &str) -> io::Result<CookieSameSite> {
    match raw {
        "Strict" => Ok(CookieSameSite::Strict),
        "Lax" => Ok(CookieSameSite::Lax),
        "None" => Ok(CookieSameSite::None),
        "Default" => Ok(CookieSameSite::Default),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "cookie same-site",
        )),
    }
}

fn encode_areas(rows: &[(String, String, String)], version: &str) -> String {
    let mut out = String::from(version);
    out.push('\n');
    for (origin, key, value) in rows {
        push_escaped(&mut out, origin);
        out.push('\t');
        push_escaped(&mut out, key);
        out.push('\t');
        push_escaped(&mut out, value);
        out.push('\n');
    }
    out
}

fn parse_areas(text: &str, version: &str) -> io::Result<Vec<(String, String, String)>> {
    let mut lines = text.lines();
    let Some(found) = lines.next() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "empty storage area file",
        ));
    };
    if found != version {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unsupported storage area file",
        ));
    }
    let mut rows = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split('\t');
        let mut field = |name: &str| {
            parts.next().map(unescape).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("missing storage area field {name}"),
                )
            })
        };
        let origin = field("origin")?;
        let key = field("key")?;
        let value = field("value")?;
        rows.push((origin, key, value));
    }
    Ok(rows)
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(prefix: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "tinybrowser-{prefix}-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            ));
            fs::create_dir_all(&dir).expect("temp dir");
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).expect("metadata").permissions().mode() & 0o777
    }

    #[test]
    fn saved_profile_files_and_directories_are_private() {
        let temp = TempDir::new("profile-private");
        let root = temp.path().join("profile");
        write_atomically(&root, "cookies", 0, "body").expect("cookies");
        assert_eq!(mode(&root), 0o700, "profile directory mode");
        assert_eq!(mode(&root.join("cookies")), 0o600, "saved file mode");
        let lock = private_options()
            .create(true)
            .open(root.join("lock"))
            .expect("lock");
        drop(lock);
        assert_eq!(mode(&root.join("lock")), 0o600, "lock file mode");
    }
}
