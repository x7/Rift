use anyhow::Result;
use serde::Deserialize;

use crate::roblox::http;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientVersion {
    pub version: String,
    #[serde(rename = "clientVersionUpload")]
    pub upload: String,
}

pub fn client_version(channel: &str) -> Result<ClientVersion> {
    http::get_json(&format!("https://clientsettingscdn.roblox.com/v2/client-version/{channel}"))
}
