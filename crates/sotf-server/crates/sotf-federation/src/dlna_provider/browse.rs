use super::extract::extract_browse_result;
use super::extract::extract_xml_text;
use super::parse::soap_post;
use crate::provider::ProviderError;

pub(super) type BrowseCountsPage = (String, Option<u32>, Option<u32>, Option<String>);

/// Browse a `ContentDirectory` page and return its reported counts.
pub(super) fn browse_with_counts_blocking(
    control_url: &str,
    object_id: &str,
    start: u32,
    count: u32,
) -> Result<BrowseCountsPage, ProviderError> {
    let body = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/">
<s:Body>
<u:Browse xmlns:u="urn:schemas-upnp-org:service:ContentDirectory:1">
<ObjectID>{object_id}</ObjectID>
<BrowseFlag>BrowseDirectChildren</BrowseFlag>
<Filter>*</Filter>
<StartingIndex>{start}</StartingIndex>
<RequestedCount>{count}</RequestedCount>
<SortCriteria></SortCriteria>
</u:Browse>
</s:Body>
</s:Envelope>"#
    );

    let response = soap_post(
        control_url,
        "urn:schemas-upnp-org:service:ContentDirectory:1#Browse",
        &body,
    )?;

    let number_returned =
        extract_xml_text(&response, "NumberReturned").and_then(|s| s.parse().ok());
    let total_matches = extract_xml_text(&response, "TotalMatches").and_then(|s| s.parse().ok());

    let didl = extract_browse_result(&response).ok_or_else(|| {
        ProviderError::Other("failed to extract Browse result from SOAP response".to_string())
    })?;
    let update_id = extract_xml_text(&response, "UpdateID");
    Ok((didl, number_returned, total_matches, update_id))
}
