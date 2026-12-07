use std::collections::HashMap;

use anyhow::Result;
use serde::Deserialize;

use crate::roblox::http::{self, DataList};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Thumbnail {
    target_id: u64,
    image_url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UniverseThumbnails {
    universe_id: u64,
    thumbnails: Vec<Thumbnail>,
}

pub fn fetch_game_icons(universes: &[u64]) -> Result<HashMap<u64, String>> {
    fetch_in_batches(universes, |ids| {
        let url = format!("https://thumbnails.roblox.com/v1/games/icons?universeIds={ids}&size=256x256&format=Png&isCircular=false");
        let list: DataList<Thumbnail> = http::get_json(&url)?;

        Ok(list.data.into_iter().filter_map(|thumbnail| Some((thumbnail.target_id, thumbnail.image_url?))).collect())
    })
}

pub fn fetch_game_banners(universes: &[u64]) -> Result<HashMap<u64, String>> {
    fetch_in_batches(universes, |ids| {
        let url = format!("https://thumbnails.roblox.com/v1/games/multiget/thumbnails?universeIds={ids}&countPerUniverse=1&defaults=true&size=768x432&format=Png&isCircular=false");
        let list: DataList<UniverseThumbnails> = http::get_json(&url)?;

        Ok(list.data.into_iter().filter_map(|entry| Some((entry.universe_id, entry.thumbnails.into_iter().next()?.image_url?))).collect())
    })
}

pub fn fetch_avatars(users: &[u64]) -> Result<HashMap<u64, String>> {
    fetch_thumbnails(users, "users/avatar-headshot?userIds")
}

pub fn fetch_pass_icons(ids: &[u64]) -> Result<HashMap<u64, String>> {
    fetch_thumbnails(ids, "game-passes?gamePassIds")
}

fn fetch_thumbnails(ids: &[u64], path: &str) -> Result<HashMap<u64, String>> {
    fetch_in_batches(ids, |list| {
        let url = format!("https://thumbnails.roblox.com/v1/{path}={list}&size=150x150&format=Png&isCircular=false");
        let found: DataList<Thumbnail> = http::get_json(&url)?;

        Ok(found.data.into_iter().filter_map(|thumbnail| Some((thumbnail.target_id, thumbnail.image_url?))).collect())
    })
}

fn fetch_in_batches(universes: &[u64], fetch: impl Fn(&str) -> Result<Vec<(u64, String)>>) -> Result<HashMap<u64, String>> {
    let mut urls = HashMap::new();

    for chunk in universes.chunks(100) {
        let ids: Vec<String> = chunk.iter().map(u64::to_string).collect();
        urls.extend(fetch(&ids.join(","))?);
    }

    Ok(urls)
}

pub fn fetch_gallery_images(universe: u64) -> Result<Vec<String>> {
    let url = format!("https://thumbnails.roblox.com/v1/games/multiget/thumbnails?universeIds={universe}&countPerUniverse=10&defaults=true&size=768x432&format=Png&isCircular=false");
    let list: DataList<UniverseThumbnails> = http::get_json(&url)?;

    Ok(list.data.into_iter().flat_map(|entry| entry.thumbnails).filter_map(|thumbnail| thumbnail.image_url).collect())
}
