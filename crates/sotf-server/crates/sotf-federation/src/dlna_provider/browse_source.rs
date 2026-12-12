use super::misc::MAX_BROWSE_ITERATIONS;
use super::types::BrowsePage;
use crate::provider::ProviderError;
use std::collections::HashSet;

/// Source of paged `ContentDirectory` results.
pub trait BrowseSource {
    /// Requests one page of browse results.
    ///
    /// # Errors
    /// Returns an error if the server cannot return or parse the requested page.
    fn browse_page(&mut self, start: u32, count: u32) -> Result<BrowsePage, ProviderError>;
}

/// Returns all containers only when the server reports a complete snapshot.
///
/// # Errors
/// Returns an error for failed, inconsistent, or incomplete pages.
pub fn paginate_browse<B: BrowseSource>(
    source: &mut B,
    page_size: u32,
) -> Result<Vec<(String, String)>, ProviderError> {
    paginate(
        page_size,
        |start, count| {
            let page = source.browse_page(start, count)?;
            Ok((page.containers, page.number_returned, page.total_matches))
        },
        |container| container.0.clone(),
    )
}

pub(super) fn paginate<T>(
    page_size: u32,
    mut fetch: impl FnMut(u32, u32) -> Result<(Vec<T>, Option<u32>, Option<u32>), ProviderError>,
    id: impl Fn(&T) -> String,
) -> Result<Vec<T>, ProviderError> {
    let invalid = || {
        ProviderError::Other("DLNA Browse returned an incomplete or inconsistent snapshot".into())
    };
    if page_size == 0 {
        return Err(invalid());
    }
    let mut all = Vec::new();
    let mut seen = HashSet::new();
    let mut start = 0u32;
    let mut expected_total = None;
    for _ in 0..MAX_BROWSE_ITERATIONS {
        let (items, returned, total) = fetch(start, page_size)?;
        let (returned, total) = (returned.ok_or_else(invalid)?, total.ok_or_else(invalid)?);
        if expected_total.is_some_and(|expected| expected != total)
            || returned > page_size
            || items.len() > returned as usize
            || start.checked_add(returned).is_none_or(|end| end > total)
            || (returned == 0 && start != total)
        {
            return Err(invalid());
        }
        expected_total = Some(total);
        for item in items {
            if !seen.insert(id(&item)) {
                return Err(invalid());
            }
            all.push(item);
        }
        start += returned;
        if start == total {
            return Ok(all);
        }
    }
    Err(invalid())
}
