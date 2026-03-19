use serde::de::DeserializeOwned;

use crate::error::{Error, Result};
use crate::models::{
    BulkShortenLinksRequest, BulkUpdateLinksRequest, CreatePixelRequest, CreateShortLinkRequest,
    CreateTagRequest, CreateUtmPresetRequest, DeleteShortUrlRequest, ExpandShortLinkRequest,
    ExpandShortLinkResponse, ListOneLinksParams, ListShortLinksParams, OneLink, OneLinkStats,
    PaginatedResponse, Pixel, QrCodeConfiguration, ShortLink, ShortLinkResponseFormat,
    ShortLinkStats, StatsRequest, Tag, UpdatePixelRequest, UpdateQrCodeRequest,
    UpdateShortLinkRequest, UpdateTagRequest, UpdateUtmPresetRequest, UtmPreset,
};
use reqwest::{Method, RequestBuilder, Url};

const DEFAULT_BASE_URL: &str = "https://api.t.ly/";

/// Async client for the T.LY API.
#[derive(Clone, Debug)]
pub struct TlyClient {
    http: reqwest::Client,
    base_url: Url,
    api_token: String,
}

impl TlyClient {
    /// Creates a client using the default `https://api.t.ly/` API base URL.
    pub fn new(api_token: impl Into<String>) -> Result<Self> {
        Self::with_base_url(api_token, DEFAULT_BASE_URL)
    }

    /// Creates a client using a custom base URL.
    pub fn with_base_url(api_token: impl Into<String>, base_url: impl AsRef<str>) -> Result<Self> {
        let base_url = Url::parse(base_url.as_ref())
            .map_err(|error| Error::InvalidBaseUrl(error.to_string()))?;
        let http = reqwest::Client::builder()
            .user_agent(format!(
                "{}/{}",
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION")
            ))
            .build()?;

        Ok(Self {
            http,
            base_url,
            api_token: api_token.into(),
        })
    }

    /// Creates a client from a preconfigured `reqwest::Client`.
    pub fn from_parts(api_token: impl Into<String>, base_url: Url, http: reqwest::Client) -> Self {
        Self {
            http,
            base_url,
            api_token: api_token.into(),
        }
    }

    pub async fn list_one_links(
        &self,
        params: &ListOneLinksParams,
    ) -> Result<PaginatedResponse<OneLink>> {
        let mut query = Vec::new();
        push_opt(&mut query, "page", params.page.as_ref());
        let request = self
            .request(Method::GET, "api/v1/onelink/list")?
            .query(&query);
        self.send_jsonish(request).await
    }

    pub async fn get_one_link_stats(&self, request: &StatsRequest) -> Result<OneLinkStats> {
        let request = self
            .request(Method::GET, "api/v1/onelink/stats")?
            .query(&stats_query(request));
        self.send_jsonish(request).await
    }

    pub async fn delete_one_link_stats(&self, short_url: impl Into<String>) -> Result<()> {
        let request =
            self.request(Method::DELETE, "api/v1/onelink/stat")?
                .json(&DeleteShortUrlRequest {
                    short_url: short_url.into(),
                });
        self.send_empty(request).await
    }

    pub async fn create_pixel(&self, request: &CreatePixelRequest) -> Result<Pixel> {
        let request = self
            .request(Method::POST, "api/v1/link/pixel")?
            .json(request);
        self.send_jsonish(request).await
    }

    pub async fn list_pixels(&self) -> Result<Vec<Pixel>> {
        let request = self.request(Method::GET, "api/v1/link/pixel")?;
        self.send_jsonish(request).await
    }

    pub async fn get_pixel(&self, id: u64) -> Result<Pixel> {
        let request = self.request(Method::GET, &format!("api/v1/link/pixel/{id}"))?;
        self.send_jsonish(request).await
    }

    pub async fn update_pixel(&self, id: u64, request: &UpdatePixelRequest) -> Result<Pixel> {
        let request = self
            .request(Method::PUT, &format!("api/v1/link/pixel/{id}"))?
            .json(request);
        self.send_jsonish(request).await
    }

    pub async fn delete_pixel(&self, id: u64) -> Result<()> {
        let request = self.request(Method::DELETE, &format!("api/v1/link/pixel/{id}"))?;
        self.send_empty(request).await
    }

    pub async fn get_qr_code_image(&self, short_url: impl AsRef<str>) -> Result<Vec<u8>> {
        let query = vec![("short_url".to_string(), short_url.as_ref().to_string())];
        let request = self
            .request(Method::GET, "api/v1/link/qr-code")?
            .header(reqwest::header::ACCEPT, "image/png")
            .query(&query);
        self.send_bytes(request).await
    }

    pub async fn get_qr_code_base64(&self, short_url: impl AsRef<str>) -> Result<String> {
        let query = vec![
            ("short_url".to_string(), short_url.as_ref().to_string()),
            ("output".to_string(), "base64".to_string()),
        ];
        let request = self
            .request(Method::GET, "api/v1/link/qr-code")?
            .query(&query);
        self.send_text(request).await
    }

    pub async fn update_qr_code(
        &self,
        request: &UpdateQrCodeRequest,
    ) -> Result<QrCodeConfiguration> {
        let request = self
            .request(Method::PUT, "api/v1/link/qr-code")?
            .json(request);
        self.send_jsonish(request).await
    }

    pub async fn create_short_link(&self, request: &CreateShortLinkRequest) -> Result<ShortLink> {
        ensure_json_short_link_response(request)?;
        let request = self
            .request(Method::POST, "api/v1/link/shorten")?
            .json(request);
        self.send_jsonish(request).await
    }

    /// Creates a short link and returns the plain-text response body.
    ///
    /// Use this when the request `format` is `text`.
    pub async fn create_short_link_text(&self, request: &CreateShortLinkRequest) -> Result<String> {
        ensure_text_short_link_response(request)?;
        let request = self
            .request(Method::POST, "api/v1/link/shorten")?
            .json(request);
        self.send_text(request).await
    }

    pub async fn list_short_links(
        &self,
        params: &ListShortLinksParams,
    ) -> Result<PaginatedResponse<ShortLink>> {
        let request = self
            .request(Method::GET, "api/v1/link/list")?
            .query(&build_short_link_list_query(params));
        self.send_jsonish(request).await
    }

    pub async fn expand_short_link(
        &self,
        request: &ExpandShortLinkRequest,
    ) -> Result<ExpandShortLinkResponse> {
        let request = self
            .request(Method::POST, "api/v1/link/expand")?
            .json(request);
        self.send_jsonish(request).await
    }

    pub async fn bulk_shorten_links(&self, request: &BulkShortenLinksRequest) -> Result<bool> {
        let request = self
            .request(Method::POST, "api/v1/link/bulk")?
            .json(request);
        self.send_boolish(request).await
    }

    pub async fn bulk_update_links(&self, request: &BulkUpdateLinksRequest) -> Result<bool> {
        let request = self
            .request(Method::POST, "api/v1/link/bulk/update")?
            .json(request);
        self.send_boolish(request).await
    }

    pub async fn get_short_link(&self, short_url: impl AsRef<str>) -> Result<ShortLink> {
        let query = vec![("short_url".to_string(), short_url.as_ref().to_string())];
        let request = self.request(Method::GET, "api/v1/link")?.query(&query);
        self.send_jsonish(request).await
    }

    pub async fn update_short_link(&self, request: &UpdateShortLinkRequest) -> Result<ShortLink> {
        let request = self.request(Method::PUT, "api/v1/link")?.json(request);
        self.send_jsonish(request).await
    }

    pub async fn delete_short_link(&self, short_url: impl Into<String>) -> Result<()> {
        let request = self
            .request(Method::DELETE, "api/v1/link")?
            .json(&DeleteShortUrlRequest {
                short_url: short_url.into(),
            });
        self.send_empty(request).await
    }

    pub async fn get_short_link_stats(&self, request: &StatsRequest) -> Result<ShortLinkStats> {
        let request = self
            .request(Method::GET, "api/v1/link/stats")?
            .query(&stats_query(request));
        self.send_jsonish(request).await
    }

    pub async fn create_tag(&self, request: &CreateTagRequest) -> Result<Tag> {
        let request = self.request(Method::POST, "api/v1/link/tag")?.json(request);
        self.send_jsonish(request).await
    }

    pub async fn list_tags(&self) -> Result<Vec<Tag>> {
        let request = self.request(Method::GET, "api/v1/link/tag")?;
        self.send_jsonish(request).await
    }

    pub async fn get_tag(&self, id: u64) -> Result<Tag> {
        let request = self.request(Method::GET, &format!("api/v1/link/tag/{id}"))?;
        self.send_jsonish(request).await
    }

    pub async fn update_tag(&self, id: u64, request: &UpdateTagRequest) -> Result<Tag> {
        let request = self
            .request(Method::PUT, &format!("api/v1/link/tag/{id}"))?
            .json(request);
        self.send_jsonish(request).await
    }

    pub async fn delete_tag(&self, id: u64) -> Result<()> {
        let request = self.request(Method::DELETE, &format!("api/v1/link/tag/{id}"))?;
        self.send_empty(request).await
    }

    pub async fn create_utm_preset(
        &self,
        request: &CreateUtmPresetRequest,
    ) -> Result<Option<UtmPreset>> {
        let request = self
            .request(Method::POST, "api/v1/link/utm-preset")?
            .json(request);
        self.send_optional_jsonish(request).await
    }

    pub async fn list_utm_presets(&self) -> Result<Vec<UtmPreset>> {
        let request = self.request(Method::GET, "api/v1/link/utm-preset")?;
        self.send_jsonish(request).await
    }

    pub async fn get_utm_preset(&self, id: u64) -> Result<UtmPreset> {
        let request = self.request(Method::GET, &format!("api/v1/link/utm-preset/{id}"))?;
        self.send_jsonish(request).await
    }

    pub async fn update_utm_preset(
        &self,
        id: u64,
        request: &UpdateUtmPresetRequest,
    ) -> Result<Option<UtmPreset>> {
        let request = self
            .request(Method::PUT, &format!("api/v1/link/utm-preset/{id}"))?
            .json(request);
        self.send_optional_jsonish(request).await
    }

    pub async fn delete_utm_preset(&self, id: u64) -> Result<()> {
        let request = self.request(Method::DELETE, &format!("api/v1/link/utm-preset/{id}"))?;
        self.send_empty(request).await
    }

    fn request(&self, method: Method, path: &str) -> Result<RequestBuilder> {
        let url = self
            .base_url
            .join(path)
            .map_err(|error| Error::InvalidBaseUrl(error.to_string()))?;

        Ok(self
            .http
            .request(method, url)
            .bearer_auth(&self.api_token)
            .header(reqwest::header::ACCEPT, "application/json"))
    }

    async fn send_jsonish<T: DeserializeOwned>(&self, request: RequestBuilder) -> Result<T> {
        let body = self.send_text(request).await?;
        parse_jsonish(&body)
    }

    async fn send_optional_jsonish<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
    ) -> Result<Option<T>> {
        let body = self.send_text(request).await?;
        parse_optional_jsonish(&body)
    }

    async fn send_boolish(&self, request: RequestBuilder) -> Result<bool> {
        let body = self.send_text(request).await?;
        parse_boolish(&body)
    }

    async fn send_empty(&self, request: RequestBuilder) -> Result<()> {
        let response = request.send().await?;
        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            return Err(Error::Api { status, body });
        }

        Ok(())
    }

    async fn send_text(&self, request: RequestBuilder) -> Result<String> {
        let response = request.send().await?;
        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            return Err(Error::Api { status, body });
        }

        Ok(body)
    }

    async fn send_bytes(&self, request: RequestBuilder) -> Result<Vec<u8>> {
        let response = request.send().await?;
        let status = response.status();
        let body = response.bytes().await?;

        if !status.is_success() {
            return Err(Error::Api {
                status,
                body: String::from_utf8_lossy(&body).into_owned(),
            });
        }

        Ok(body.to_vec())
    }
}

fn stats_query(request: &StatsRequest) -> Vec<(String, String)> {
    let mut query = vec![("short_url".to_string(), request.short_url.clone())];
    push_opt(&mut query, "start_date", request.start_date.as_ref());
    push_opt(&mut query, "end_date", request.end_date.as_ref());
    query
}

fn build_short_link_list_query(params: &ListShortLinksParams) -> Vec<(String, String)> {
    let mut query = Vec::new();
    push_opt(&mut query, "search", params.search.as_ref());
    push_opt_array(&mut query, "tag_ids", params.tag_ids.as_deref());
    push_opt_array(&mut query, "pixel_ids", params.pixel_ids.as_deref());
    push_opt(&mut query, "start_date", params.start_date.as_ref());
    push_opt(&mut query, "end_date", params.end_date.as_ref());
    push_opt_array(&mut query, "domains", params.domains.as_deref());
    push_opt_array(&mut query, "user_ids", params.user_ids.as_deref());
    push_opt(&mut query, "limit", params.limit.as_ref());
    push_opt(&mut query, "page", params.page.as_ref());
    query
}

fn push_opt<T: ToString>(query: &mut Vec<(String, String)>, key: &str, value: Option<&T>) {
    if let Some(value) = value {
        query.push((key.to_string(), value.to_string()));
    }
}

fn push_opt_array<T: ToString>(query: &mut Vec<(String, String)>, key: &str, values: Option<&[T]>) {
    if let Some(values) = values {
        for value in values {
            query.push((format!("{key}[]"), value.to_string()));
        }
    }
}

fn parse_jsonish<T: DeserializeOwned>(body: &str) -> Result<T> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Err(Error::InvalidResponse("response body was empty".into()));
    }

    serde_json::from_str(trimmed).map_err(|source| Error::InvalidJsonBody {
        body: body_preview(trimmed),
        source,
    })
}

fn parse_optional_jsonish<T: DeserializeOwned>(body: &str) -> Result<Option<T>> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    parse_jsonish(trimmed).map(Some)
}

fn parse_boolish(body: &str) -> Result<bool> {
    let trimmed = body.trim();
    let normalized = trimmed
        .trim_start_matches('{')
        .trim_end_matches('}')
        .trim()
        .trim_matches('"');

    match normalized {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(Error::InvalidResponse(format!(
            "expected a boolean-like response, got: {}",
            body_preview(trimmed)
        ))),
    }
}

fn body_preview(body: &str) -> String {
    const MAX_LEN: usize = 160;
    let preview: String = body.chars().take(MAX_LEN).collect();
    if body.chars().count() > MAX_LEN {
        format!("{preview}...")
    } else {
        preview
    }
}

fn ensure_json_short_link_response(request: &CreateShortLinkRequest) -> Result<()> {
    if matches!(request.format, Some(ShortLinkResponseFormat::Text)) {
        return Err(Error::InvalidRequest(
            "create_short_link expects JSON output; use create_short_link_text when format is text"
                .into(),
        ));
    }

    Ok(())
}

fn ensure_text_short_link_response(request: &CreateShortLinkRequest) -> Result<()> {
    if !matches!(request.format, Some(ShortLinkResponseFormat::Text)) {
        return Err(Error::InvalidRequest(
            "create_short_link_text requires request.format = Some(ShortLinkResponseFormat::Text)"
                .into(),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_text_plain_json_payloads() {
        let parsed: ShortLink =
            parse_jsonish(r#"{"short_url":"https://t.ly/c55j","long_url":"https://example.com"}"#)
                .unwrap();

        assert_eq!(parsed.short_url, "https://t.ly/c55j");
        assert_eq!(parsed.long_url, "https://example.com");
    }

    #[test]
    fn parses_bulk_boolean_wrappers() {
        assert!(parse_boolish("{\ntrue\n}").unwrap());
        assert!(!parse_boolish("false").unwrap());
    }

    #[test]
    fn serializes_list_filters_as_repeated_array_params() {
        let query = build_short_link_list_query(&ListShortLinksParams {
            search: Some("launch".into()),
            tag_ids: Some(vec![1, 2]),
            pixel_ids: Some(vec![9]),
            page: Some(3),
            ..Default::default()
        });

        assert_eq!(
            query,
            vec![
                ("search".to_string(), "launch".to_string()),
                ("tag_ids[]".to_string(), "1".to_string()),
                ("tag_ids[]".to_string(), "2".to_string()),
                ("pixel_ids[]".to_string(), "9".to_string()),
                ("page".to_string(), "3".to_string()),
            ]
        );
    }

    #[test]
    fn parses_empty_optional_json_body() {
        let parsed: Option<UtmPreset> = parse_optional_jsonish("").unwrap();
        assert!(parsed.is_none());
    }

    #[test]
    fn rejects_text_mode_for_json_short_link_method() {
        let error = ensure_json_short_link_response(&CreateShortLinkRequest {
            long_url: "https://example.com".into(),
            format: Some(ShortLinkResponseFormat::Text),
            ..Default::default()
        })
        .unwrap_err();

        assert!(matches!(error, Error::InvalidRequest(_)));
    }
}
