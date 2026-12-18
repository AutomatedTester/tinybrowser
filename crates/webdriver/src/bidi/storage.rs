// https://w3c.github.io/webdriver-bidi/#module-storage

use crate::bidi::protocol::encode;
use serde_json::Value;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use bidi_protocol::JsUint;
use bidi_protocol::network::{
    BytesValue, Cookie as BidiCookie, CookieHeader, SameSite as BidiSameSite, StringValue,
    StringValueType,
};
use bidi_protocol::storage::{
    CookieFilter as BidiCookieFilter, DeleteCookiesParameters, DeleteCookiesResult,
    GetCookiesParameters, GetCookiesResult, PartitionDescriptor, PartitionKey, SetCookieParameters,
    SetCookieResult,
};
use browser::{Cookie, CookieDomain, CookieFilter, DirectCookie, SameSite, Site, UserContextId};
use serde_json::Map;

use crate::bidi::BidiState;
use crate::bidi::browsing_context::resolve_context;
use crate::bidi::network::decode_bytes_value;
use crate::bidi::protocol::{BidiError, BidiResult};

// https://w3c.github.io/webdriver-bidi/#module-storage
pub(crate) async fn dispatch(
    state: &Arc<BidiState>,
    command: bidi_protocol::storage::Command,
) -> BidiResult<Value> {
    match command {
        bidi_protocol::storage::Command::GetCookies(params) => {
            encode(get_cookies(state, params).await)
        }
        bidi_protocol::storage::Command::SetCookie(params) => {
            encode(set_cookie(state, params).await)
        }
        bidi_protocol::storage::Command::DeleteCookies(params) => {
            encode(delete_cookies(state, params).await)
        }
    }
}

struct ResolvedPartition {
    user_context: UserContextId,
    source_origin: Option<String>,
    scope_by_origin: bool,
}

impl ResolvedPartition {
    fn key(&self) -> PartitionKey {
        PartitionKey {
            user_context: Some(self.user_context.as_str().to_owned()),
            source_origin: self.source_origin.clone(),
            extensible: Map::new(),
        }
    }

    fn cookie_partition_key(&self) -> Option<String> {
        if self.scope_by_origin {
            self.source_origin.clone()
        } else {
            None
        }
    }
}

async fn resolve_partition(
    state: &Arc<BidiState>,
    partition: Option<&PartitionDescriptor>,
) -> Result<ResolvedPartition, BidiError> {
    let Some(partition) = partition else {
        return Ok(ResolvedPartition {
            user_context: UserContextId::default_context(),
            source_origin: None,
            scope_by_origin: false,
        });
    };
    match partition {
        PartitionDescriptor::BrowsingContextPartitionDescriptor(descriptor) => {
            let (tab, frame) = resolve_context(state, &descriptor.context.0).await?;
            let url = tab.document_url(frame).await.unwrap_or_default();
            let source_origin = url::Url::parse(&url).ok().and_then(|u| {
                matches!(u.scheme(), "http" | "https").then(|| u.origin().ascii_serialization())
            });
            Ok(ResolvedPartition {
                user_context: tab.user_context().clone(),
                source_origin,
                scope_by_origin: false,
            })
        }
        PartitionDescriptor::StorageKeyPartitionDescriptor(descriptor) => {
            let user_context = match descriptor.user_context.as_deref() {
                Some(raw) => {
                    let Some(uc) = UserContextId::parse(raw) else {
                        return Err(BidiError::no_such_user_context(raw));
                    };
                    let known = state.browser.user_contexts().unwrap_or_default();
                    if !known.contains(&uc) {
                        return Err(BidiError::no_such_user_context(raw));
                    }
                    uc
                }
                None => UserContextId::default_context(),
            };
            let scope_by_origin = descriptor.source_origin.is_some();
            Ok(ResolvedPartition {
                user_context,
                scope_by_origin,
                source_origin: descriptor.source_origin.clone(),
            })
        }
    }
}

#[must_use]
pub(crate) const fn bidi_same_site(same_site: SameSite) -> BidiSameSite {
    match same_site {
        SameSite::Strict => BidiSameSite::Strict,
        SameSite::Lax => BidiSameSite::Lax,
        SameSite::None => BidiSameSite::None,
        SameSite::Default => BidiSameSite::Default,
    }
}

#[must_use]
pub(crate) const fn browser_same_site(same_site: BidiSameSite) -> SameSite {
    match same_site {
        BidiSameSite::Strict => SameSite::Strict,
        BidiSameSite::Lax => SameSite::Lax,
        BidiSameSite::None => SameSite::None,
        BidiSameSite::Default => SameSite::Default,
    }
}

fn bytes_string(value: &BytesValue) -> Result<String, BidiError> {
    String::from_utf8(decode_bytes_value(value)?)
        .map_err(|_| BidiError::invalid_argument("cookie value must be UTF-8"))
}

// https://w3c.github.io/webdriver-bidi/#type-network-CookieHeader
pub(crate) fn cookie_name_and_value(header: &CookieHeader) -> Result<(String, String), BidiError> {
    Ok((header.name.clone(), bytes_string(&header.value)?))
}

fn parse_cookie_filter(filter: Option<BidiCookieFilter>) -> Result<CookieFilter, BidiError> {
    let Some(filter) = filter else {
        return Ok(CookieFilter::default());
    };
    Ok(CookieFilter {
        name: filter.name,
        value: match filter.value {
            None => None,
            Some(value) => Some(bytes_string(&value)?),
        },
        domain: filter.domain,
        path: filter.path,
        size: match filter.size {
            None => None,
            Some(size) => {
                Some(usize::try_from(size.get()).map_err(|_| {
                    BidiError::invalid_argument("size must be a non-negative integer")
                })?)
            }
        },
        http_only: filter.http_only,
        secure: filter.secure,
        same_site: filter.same_site.map(browser_same_site),
        expiry: filter.expiry.map(bidi_protocol::JsUint::get),
        partition_key: None,
    })
}

// https://w3c.github.io/webdriver-bidi/#type-storage-Cookie
pub(crate) fn bidi_cookie(record: &Cookie) -> BidiCookie {
    // https://w3c.github.io/webdriver-bidi/#type-storage-Cookie — Chrome and Firefox report a Domain cookie with a leading dot
    let domain = if record.domain.is_host_only() {
        record.domain.host().to_owned()
    } else {
        format!(".{}", record.domain.host())
    };
    BidiCookie {
        name: record.name.clone(),
        value: BytesValue::StringValue(StringValue {
            r#type: StringValueType::String,
            value: record.value.clone(),
        }),
        domain,
        path: record.path.clone(),
        size: JsUint::saturating(
            u64::try_from(record.name.len())
                .unwrap_or(u64::MAX)
                .saturating_add(u64::try_from(record.value.len()).unwrap_or(u64::MAX)),
        ),
        http_only: record.http_only,
        secure: record.secure,
        same_site: bidi_same_site(record.same_site),
        expiry: record
            .expiry
            .and_then(|expiry| expiry.duration_since(UNIX_EPOCH).ok())
            .map(|since| JsUint::saturating(since.as_secs())),
        extensible: Map::new(),
    }
}

// https://w3c.github.io/webdriver-bidi/#command-storage-getCookies
pub(crate) async fn get_cookies(
    state: &Arc<BidiState>,
    params: GetCookiesParameters,
) -> BidiResult<GetCookiesResult> {
    let partition = resolve_partition(state, params.partition.as_ref()).await?;
    let mut filter = parse_cookie_filter(params.filter)?;
    if let Some(key) = partition
        .cookie_partition_key()
        .and_then(|key| Site::parse(&key))
    {
        filter.partition_key = Some(Some(key));
    }
    let records = state
        .browser
        .matching_cookie_records(&partition.user_context, &filter)
        .map_err(|err| BidiError::unknown_error(err.to_string()))?;
    Ok(GetCookiesResult {
        cookies: records.iter().map(bidi_cookie).collect(),
        partition_key: partition.key(),
    })
}

// https://w3c.github.io/webdriver-bidi/#command-storage-setCookie
pub(crate) async fn set_cookie(
    state: &Arc<BidiState>,
    params: SetCookieParameters,
) -> BidiResult<SetCookieResult> {
    let partition = resolve_partition(state, params.partition.as_ref()).await?;
    let cookie = params.cookie;
    let header = CookieHeader {
        name: cookie.name,
        value: cookie.value,
    };
    let (name, value) = cookie_name_and_value(&header)?;
    let domain = CookieDomain::from_attribute(&cookie.domain)
        .ok_or_else(|| BidiError::invalid_argument("invalid domain"))?;
    let path = cookie.path.unwrap_or_else(|| "/".to_owned());
    let http_only = cookie.http_only.unwrap_or(false);
    let secure = cookie.secure.unwrap_or(false);
    let same_site = cookie.same_site.map_or_default(browser_same_site);
    let expiry = match cookie.expiry {
        None => None,
        Some(secs) => {
            let time = UNIX_EPOCH
                .checked_add(Duration::from_secs(secs.get()))
                .ok_or_else(|| BidiError::invalid_argument("expiry out of range"))?;
            Some(time)
        }
    };
    let stored = state
        .browser
        .set_direct_cookie(
            &partition.user_context,
            &DirectCookie {
                name,
                value,
                domain,
                path,
                secure,
                http_only,
                same_site,
                expiry,
                partition_key: partition
                    .cookie_partition_key()
                    .and_then(|key| Site::parse(&key)),
            },
        )
        .map_err(|err| BidiError::unknown_error(err.to_string()))?;
    if !stored {
        return Err(BidiError::unable_to_set_cookie("cookie rejected"));
    }
    Ok(SetCookieResult {
        partition_key: partition.key(),
    })
}

// https://w3c.github.io/webdriver-bidi/#command-storage-deleteCookies
pub(crate) async fn delete_cookies(
    state: &Arc<BidiState>,
    params: DeleteCookiesParameters,
) -> BidiResult<DeleteCookiesResult> {
    let partition = resolve_partition(state, params.partition.as_ref()).await?;
    let mut filter = parse_cookie_filter(params.filter)?;
    if let Some(key) = partition
        .cookie_partition_key()
        .and_then(|key| Site::parse(&key))
    {
        filter.partition_key = Some(Some(key));
    }
    let _ = state
        .browser
        .delete_cookies(&partition.user_context, &filter)
        .map_err(|err| BidiError::unknown_error(err.to_string()))?;
    Ok(DeleteCookiesResult {
        partition_key: partition.key(),
    })
}
