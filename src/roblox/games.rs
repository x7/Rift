use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};

use crate::roblox::http::{self, DataList, url_encode};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Game {
    pub universe: u64,
    pub place: u64,
    pub name: String,
    #[serde(default)]
    pub players: u64,
    #[serde(default)]
    pub creator: String,
}

#[derive(Clone, Debug)]
pub struct Sort {
    pub title: String,
    pub games: Vec<Game>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListedGame {
    universe_id: Option<u64>,
    root_place_id: Option<u64>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    player_count: u64,
    #[serde(default)]
    is_sponsored: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExploreSort {
    #[serde(default)]
    content_type: String,
    #[serde(default)]
    sort_display_name: String,
    #[serde(default)]
    games: Vec<ListedGame>,
}

#[derive(Deserialize)]
struct SortsPage {
    #[serde(default)]
    sorts: Vec<ExploreSort>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchGroup {
    #[serde(default)]
    contents: Vec<ListedGame>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchPage {
    #[serde(default)]
    search_results: Vec<SearchGroup>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UniverseLookup {
    universe_id: Option<u64>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Creator {
    #[serde(default)]
    name: String,
    #[serde(default)]
    has_verified_badge: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Details {
    id: u64,
    root_place_id: u64,
    name: String,
    #[serde(default)]
    playing: u64,
    creator: Option<Creator>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    visits: u64,
    #[serde(default)]
    max_players: u64,
    #[serde(default)]
    favorited_count: u64,
    #[serde(default)]
    created: String,
    #[serde(default)]
    updated: String,
    #[serde(default)]
    genre_l1: Option<String>,
    #[serde(default)]
    genre: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct GameInfo {
    pub game: Game,
    pub description: String,
    pub verified: bool,
    pub visits: u64,
    pub favorites: u64,
    pub max_players: u64,
    pub created: String,
    pub updated: String,
    pub genre: String,
    pub up_votes: u64,
    pub down_votes: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Votes {
    #[serde(default)]
    up_votes: u64,
    #[serde(default)]
    down_votes: u64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: String,
    #[serde(default)]
    pub playing: u64,
    #[serde(default)]
    pub max_players: u64,
    pub ping: Option<u64>,
    pub fps: Option<f32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerPage {
    data: Vec<Server>,
    next_page_cursor: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pass {
    pub id: u64,
    #[serde(default)]
    pub display_name: String,
    pub price: Option<u64>,
    #[serde(default)]
    pub is_for_sale: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PassPage {
    #[serde(default)]
    game_passes: Vec<Pass>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub display_name: String,
}

pub fn fetch_discover_sorts() -> Result<Vec<Sort>> {
    let url = format!("https://apis.roblox.com/explore-api/v1/get-sorts?sessionId={}&device=computer&country=all", new_session_id());
    let page: SortsPage = http::get_json(&url)?;
    let sorts = page
        .sorts
        .into_iter()
        .filter(|sort| sort.content_type == "Games")
        .map(|sort| Sort { title: sort.sort_display_name, games: listed_to_games(sort.games) })
        .filter(|sort| !sort.games.is_empty())
        .collect();

    Ok(sorts)
}

pub fn search_games(query: &str) -> Result<Vec<Game>> {
    let url = format!("https://apis.roblox.com/search-api/omni-search?searchQuery={}&sessionId={}&pageType=all", url_encode(query), new_session_id());
    let page: SearchPage = http::get_json(&url)?;

    Ok(listed_to_games(page.search_results.into_iter().flat_map(|group| group.contents).collect()))
}

pub fn resolve_place(place: u64) -> Result<Game> {
    let found: UniverseLookup = http::get_json(&format!("https://apis.roblox.com/universes/v1/places/{place}/universe"))?;
    let universe = found.universe_id.ok_or_else(|| anyhow!("there's no game with the id {place}"))?;

    Ok(fetch_details(universe)?.game)
}

pub fn root_place(universe: u64) -> Result<u64> {
    Ok(fetch_details(universe)?.game.place)
}

fn fetch_details(universe: u64) -> Result<GameInfo> {
    let list: DataList<Details> = http::get_json(&format!("https://games.roblox.com/v1/games?universeIds={universe}"))?;
    let details = list.data.into_iter().next().filter(|details| details.id != 0).ok_or_else(|| anyhow!("Roblox didn't return details for this game"))?;
    let creator = details.creator.unwrap_or_default();
    let genre = details.genre_l1.or(details.genre).filter(|genre_name| genre_name != "All").unwrap_or_default();

    Ok(GameInfo {
        game: Game { universe: details.id, place: details.root_place_id, name: details.name, players: details.playing, creator: creator.name },
        description: details.description.unwrap_or_default(),
        verified: creator.has_verified_badge,
        visits: details.visits,
        favorites: details.favorited_count,
        max_players: details.max_players,
        created: details.created,
        updated: details.updated,
        genre,
        ..Default::default()
    })
}

pub fn fetch_game_info(universe: u64) -> Result<GameInfo> {
    let mut info = fetch_details(universe)?;
    let votes: Option<DataList<Votes>> = http::get_json(&format!("https://games.roblox.com/v1/games/votes?universeIds={universe}")).ok();
    if let Some(vote_counts) = votes.and_then(|list| list.data.into_iter().next()) {
        info.up_votes = vote_counts.up_votes;
        info.down_votes = vote_counts.down_votes;
    }

    Ok(info)
}

pub fn fetch_servers(place: u64, cursor: Option<&str>) -> Result<(Vec<Server>, Option<String>)> {
    let mut url = format!("https://games.roblox.com/v1/games/{place}/servers/Public?sortOrder=Desc&limit=25&excludeFullGames=true");
    if let Some(cursor_value) = cursor {
        url.push_str(&format!("&cursor={}", url_encode(cursor_value)));
    }

    let page: ServerPage = http::get_json(&url)?;

    Ok((page.data, page.next_page_cursor))
}

pub fn fetch_passes(universe: u64) -> Result<Vec<Pass>> {
    let url = format!("https://apis.roblox.com/game-passes/v1/universes/{universe}/game-passes?passView=Full&pageSize=50");
    let page: PassPage = http::get_json(&url)?;

    Ok(page.game_passes)
}

pub fn fetch_users(ids: &[u64]) -> Result<Vec<User>> {
    let mut users = Vec::new();

    for chunk in ids.chunks(100) {
        let body = serde_json::json!({ "userIds": chunk, "excludeBannedUsers": false });
        let list: DataList<User> = http::post_json("https://users.roblox.com/v1/users", &body)?;
        users.extend(list.data);
    }

    Ok(users)
}

fn listed_to_games(items: Vec<ListedGame>) -> Vec<Game> {
    items
        .into_iter()
        .filter(|listed| !listed.is_sponsored)
        .filter_map(|listed| {
            Some(Game {
                universe: listed.universe_id?,
                place: listed.root_place_id?,
                name: listed.name,
                players: listed.player_count,
                creator: String::new(),
            })
        })
        .collect()
}

fn new_session_id() -> String {
    format!(
        "{:08x}-{:04x}-4{:03x}-a{:03x}-{:012x}",
        fastrand::u32(..),
        fastrand::u16(..),
        fastrand::u16(..0x1000),
        fastrand::u16(..0x1000),
        fastrand::u64(..0x1_0000_0000_0000)
    )
}
