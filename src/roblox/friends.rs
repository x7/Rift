use anyhow::Result;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::roblox::games;
use crate::roblox::http::{self, call_json};

#[derive(Clone, Debug, PartialEq)]
pub enum Presence {
    Offline,
    Online,
    InGame,
    Studio,
}

#[derive(Clone, Debug)]
pub struct Friend {
    pub id: u64,
    pub name: String,
    pub display_name: String,
    pub presence: Presence,
    pub place_id: Option<u64>,
    pub server_id: Option<String>,
    pub location: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPresence {
    user_id: u64,
    #[serde(default)]
    user_presence_type: u8,
    #[serde(default)]
    last_location: Option<String>,
    root_place_id: Option<u64>,
    place_id: Option<u64>,
    game_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PresenceList {
    user_presences: Vec<RawPresence>,
}

fn friend_ids(cookie: &str, user: u64) -> Result<Vec<u64>> {
    let mut ids = Vec::new();
    let mut cursor = String::new();

    for _ in 0..4 {
        let url = format!("https://friends.roblox.com/v1/users/{user}/friends/find?limit=50&cursor={}", http::url_encode(&cursor));
        let page: Value = call_json(&url, Some(cookie), None)?;
        let items = page["PageItems"].as_array().cloned().unwrap_or_default();
        ids.extend(items.iter().filter_map(|item| item["id"].as_u64()));

        cursor = page["NextCursor"].as_str().unwrap_or_default().to_string();
        if cursor.is_empty() {
            break;
        }
    }

    Ok(ids)
}

fn presence_from_kind(kind: u8) -> Presence {
    match kind {
        1 => Presence::Online,
        2 => Presence::InGame,
        3 => Presence::Studio,
        _ => Presence::Offline,
    }
}

pub fn list(cookie: &str, user: u64) -> Result<Vec<Friend>> {
    let ids = friend_ids(cookie, user)?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let mut presence = Vec::new();
    for chunk in ids.chunks(100) {
        let list: PresenceList = call_json("https://presence.roblox.com/v1/presence/users", Some(cookie), Some(&json!({ "userIds": chunk })))?;
        presence.extend(list.user_presences);
    }

    let names = games::fetch_users(&ids)?;
    let mut friends: Vec<Friend> = names
        .into_iter()
        .map(|user_id| {
            let user_presence = presence.iter().find(|user_presence| user_presence.user_id == user_id.id);
            Friend {
                id: user_id.id,
                name: user_id.name,
                display_name: user_id.display_name,
                presence: presence_from_kind(user_presence.map_or(0, |user_presence| user_presence.user_presence_type)),
                place_id: user_presence.and_then(join_place),
                server_id: user_presence.and_then(|user_presence| user_presence.game_id.clone()),
                location: user_presence.and_then(|user_presence| user_presence.last_location.clone()).unwrap_or_default(),
            }
        })
        .collect();
    friends.sort_by_key(|friend| presence_order(&friend.presence));

    Ok(friends)
}

fn join_place(presence: &RawPresence) -> Option<u64> {
    match presence.game_id {
        Some(_) => presence.place_id.or(presence.root_place_id),
        None => presence.root_place_id.or(presence.place_id),
    }
}

fn presence_order(presence: &Presence) -> u8 {
    match presence {
        Presence::InGame => 0,
        Presence::Online => 1,
        Presence::Studio => 2,
        Presence::Offline => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_friends_by_presence() {
        let mut list = vec![Presence::Offline, Presence::Studio, Presence::InGame, Presence::Online];
        list.sort_by_key(presence_order);
        assert_eq!(list, vec![Presence::InGame, Presence::Online, Presence::Studio, Presence::Offline]);
    }

    fn in_place(place: u64, root: u64, server: Option<&str>) -> RawPresence {
        RawPresence { user_id: 1, user_presence_type: 2, last_location: None, root_place_id: Some(root), place_id: Some(place), game_id: server.map(str::to_string) }
    }

    #[test]
    fn joins_the_place_the_friend_is_in() {
        assert_eq!(join_place(&in_place(6839171747, 6516141723, Some("job"))), Some(6839171747));
        assert_eq!(join_place(&in_place(6839171747, 6516141723, None)), Some(6516141723));
        assert_eq!(join_place(&in_place(77, 77, Some("job"))), Some(77));
    }
}
