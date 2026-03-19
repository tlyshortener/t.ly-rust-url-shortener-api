use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Pagination envelope returned by several T.LY list endpoints.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PaginatedResponse<T> {
    #[serde(default)]
    pub current_page: u64,
    #[serde(default)]
    pub data: Vec<T>,
    #[serde(default)]
    pub per_page: Option<u64>,
    #[serde(default)]
    pub total: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ShortLinkResponseFormat {
    #[default]
    Json,
    Text,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum QrCodeDotsStyle {
    #[default]
    Square,
    Dot,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum QrCodeCornerStyle {
    #[default]
    Square,
    Circle,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ListOneLinksParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatsRequest {
    pub short_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteShortUrlRequest {
    pub short_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePixelRequest {
    pub name: String,
    pub pixel_id: String,
    pub pixel_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePixelRequest {
    pub name: String,
    pub pixel_id: String,
    pub pixel_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateQrCodeRequest {
    pub short_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corner_dots_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dots_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dots_style: Option<QrCodeDotsStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corner_style: Option<QrCodeCornerStyle>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateShortLinkRequest {
    pub long_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_qr_code: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<ShortLinkResponseFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_at_time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_at_datetime: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_at_views: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_stats: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pixels: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ListShortLinksParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_ids: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pixel_ids: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domains: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_ids: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpandShortLinkRequest {
    pub short_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_qr_code: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkShortenLinksRequest {
    pub domain: String,
    pub links: Vec<BulkShortenLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pixels: Option<Vec<u64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkShortenLink {
    #[serde(rename = "LongUrl")]
    pub long_url: String,
    #[serde(rename = "Backhalf", skip_serializing_if = "Option::is_none")]
    pub backhalf: Option<String>,
    #[serde(rename = "Password", skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(rename = "Description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkUpdateLinksRequest {
    pub links: Vec<BulkUpdateLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pixels: Option<Vec<u64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkUpdateLink {
    #[serde(rename = "ShortURL")]
    pub short_url: String,
    #[serde(rename = "LongURL", skip_serializing_if = "Option::is_none")]
    pub long_url: Option<String>,
    #[serde(rename = "Backhalf", skip_serializing_if = "Option::is_none")]
    pub backhalf: Option<String>,
    #[serde(rename = "Password", skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(rename = "Description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateShortLinkRequest {
    pub short_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_at_time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_at_datetime: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_at_views: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_stats: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pixels: Option<Vec<u64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTagRequest {
    pub tag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTagRequest {
    pub tag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUtmPresetRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUtmPresetRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OneLink {
    pub id: u64,
    pub short_id: String,
    pub short_url: String,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub meta: Option<OneLinkMeta>,
    #[serde(default)]
    pub template_key: Option<String>,
    #[serde(default)]
    pub theme_overrides_json: Value,
    #[serde(default)]
    pub blocks_json: Value,
    #[serde(default)]
    pub has_password: Option<bool>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub user: Option<UserSummary>,
    #[serde(default)]
    pub links: Vec<OneLinkEntry>,
    #[serde(default)]
    pub social_links: Vec<OneLinkEntry>,
    #[serde(default)]
    pub stat_total: Option<OneLinkStatTotal>,
    #[serde(default)]
    pub tags: Vec<Tag>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OneLinkMeta {
    #[serde(default)]
    pub appearance: Option<OneLinkAppearance>,
    #[serde(default)]
    pub qr_code_options: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OneLinkAppearance {
    #[serde(default)]
    pub background_color: Option<String>,
    #[serde(default)]
    pub button_color: Option<String>,
    #[serde(default)]
    pub button_font_color: Option<String>,
    #[serde(default)]
    pub heading_font_color: Option<String>,
    #[serde(default)]
    pub social_media_icon_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OneLinkEntry {
    pub id: u64,
    #[serde(default)]
    pub title: Option<String>,
    pub url: String,
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub sub_type: Option<String>,
    #[serde(default)]
    pub sort_order: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OneLinkStatTotal {
    pub one_link_id: u64,
    pub total: u64,
    pub unique_total: u64,
    pub qr_total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserSummary {
    pub id: u64,
    pub name: String,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OneLinkStats {
    #[serde(default)]
    pub clicks: u64,
    #[serde(default)]
    pub unique_clicks: u64,
    #[serde(default)]
    pub total_qr_scans: Option<u64>,
    #[serde(default)]
    pub browsers: Vec<NamedStatBucket>,
    #[serde(default)]
    pub countries: Vec<CountryStatBucket>,
    #[serde(default)]
    pub cities: Vec<CityStatBucket>,
    #[serde(default)]
    pub referrers: Vec<ReferrerStatBucket>,
    #[serde(default)]
    pub platforms: Vec<NamedStatBucket>,
    #[serde(default)]
    pub daily_clicks: Vec<LabelStatBucket>,
    #[serde(default)]
    pub link_clicks: Vec<LinkClickBucket>,
    #[serde(default)]
    pub data: StatsLinkData,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NamedStatBucket {
    #[serde(default)]
    pub browser: Option<String>,
    #[serde(default)]
    pub platform: Option<String>,
    pub total: u64,
    #[serde(default)]
    pub unique_total: u64,
    #[serde(default)]
    pub qr_total: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CountryStatBucket {
    pub country_code: String,
    pub total: u64,
    #[serde(default)]
    pub unique_total: u64,
    #[serde(default)]
    pub qr_total: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CityStatBucket {
    pub country_code: String,
    #[serde(default)]
    pub region: Option<String>,
    pub city: String,
    pub total: u64,
    #[serde(default)]
    pub unique_total: u64,
    #[serde(default)]
    pub qr_total: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReferrerStatBucket {
    pub referrer: String,
    pub total: u64,
    #[serde(default)]
    pub unique_total: u64,
    #[serde(default)]
    pub qr_total: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LabelStatBucket {
    pub label: String,
    pub total: u64,
    #[serde(default)]
    pub unique_total: u64,
    #[serde(default)]
    pub qr_total: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkClickBucket {
    pub link_id: u64,
    #[serde(default)]
    pub title: Option<String>,
    pub url: String,
    pub total: u64,
    #[serde(default)]
    pub unique_total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatsLinkData {
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub long_url: Option<String>,
    #[serde(default)]
    pub short_url: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub last_clicked: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Pixel {
    pub id: u64,
    pub name: String,
    pub pixel_id: String,
    pub pixel_type: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QrCodeConfiguration {
    pub id: u64,
    pub short_url: String,
    #[serde(default)]
    pub qr_code_options: Value,
    #[serde(default)]
    pub team_id: Option<u64>,
    #[serde(default)]
    pub user_id: Option<u64>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ShortLink {
    pub short_url: String,
    pub long_url: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default)]
    pub short_id: Option<String>,
    #[serde(default)]
    pub user_id: Option<u64>,
    #[serde(default)]
    pub team_id: Option<u64>,
    #[serde(default)]
    pub domain_id: Option<u64>,
    #[serde(default)]
    pub expire_at_views: Option<u64>,
    #[serde(default)]
    pub expire_at_datetime: Option<String>,
    #[serde(default)]
    pub public_stats: Option<bool>,
    #[serde(default)]
    pub meta: Option<Value>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub has_password: Option<bool>,
    #[serde(default)]
    pub short_stats: Option<Value>,
    #[serde(default)]
    pub user: Option<UserSummary>,
    #[serde(default)]
    pub tags: Vec<Tag>,
    #[serde(default)]
    pub pixels: Vec<Pixel>,
    #[serde(default)]
    pub qr_code_url: Option<String>,
    #[serde(default)]
    pub qr_code_base64: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExpandShortLinkResponse {
    pub long_url: String,
    pub expired: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ShortLinkStats {
    #[serde(default)]
    pub clicks: u64,
    #[serde(default)]
    pub unique_clicks: u64,
    #[serde(default)]
    pub browsers: Vec<Value>,
    #[serde(default)]
    pub countries: Vec<Value>,
    #[serde(default)]
    pub referrers: Vec<Value>,
    #[serde(default)]
    pub platforms: Vec<Value>,
    #[serde(default)]
    pub daily_clicks: Vec<Value>,
    #[serde(default)]
    pub data: StatsLinkData,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Tag {
    pub id: u64,
    pub tag: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UtmPreset {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub medium: Option<String>,
    #[serde(default)]
    pub campaign: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub term: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}
