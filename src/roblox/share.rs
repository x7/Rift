use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};

use crate::roblox::games;
use crate::roblox::http::call_json;
use crate::roblox::links::Target;

const SHARE_PAGES: [&str; 3] = ["/share", "/share-links", "/share_links"];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    PrivateServer,
    Invite,
    Game,
}

impl Kind {
    fn from_name(name: &str) -> Option<Self> {
        [Self::PrivateServer, Self::Invite, Self::Game].into_iter().find(|kind| kind.name().eq_ignore_ascii_case(name))
    }

    fn name(self) -> &'static str {
        match self {
            Self::PrivateServer => "Server",
            Self::Invite => "ExperienceInvite",
            Self::Game => "ExperienceDetails",
        }
    }

    fn answer_field(self) -> &'static str {
        match self {
            Self::PrivateServer => "privateServerInviteData",
            Self::Invite => "experienceInviteData",
            Self::Game => "experienceDetailsInviteData",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShareLink {
    kind: Kind,
    code: String,
}

pub fn pasted_share(input: &str) -> Option<ShareLink> {
    let (page, query) = input.trim().split_once('?')?;
    let page = page.trim_end_matches('/').to_ascii_lowercase();
    if !page.contains("roblox") || !SHARE_PAGES.iter().any(|share_page| page.ends_with(share_page)) {
        return None;
    }

    let code = parameter(query, "code")?;
    let kind = Kind::from_name(parameter(query, "type")?)?;

    Some(ShareLink { kind, code: code.to_string() })
}

fn parameter<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    let value = query.split('&').filter_map(|pair| pair.split_once('=')).find(|(key, _)| key.eq_ignore_ascii_case(name))?.1;
    let end = value.find(|character: char| !character.is_ascii_alphanumeric() && !"-_".contains(character)).unwrap_or(value.len());

    Some(&value[..end]).filter(|text| !text.is_empty())
}

pub fn deep_link(share: &ShareLink) -> String {
    format!("roblox://navigation/share_links?code={}&type={}", share.code, share.kind.name())
}

pub fn resolve(cookie: &str, share: &ShareLink) -> Result<Target> {
    let body = json!({ "linkId": share.code, "linkType": share.kind.name() });
    let answer: Value = call_json("https://apis.roblox.com/sharelinks/v1/resolve-link", Some(cookie), Some(&body))?;

    shared_target(share.kind, &answer, games::root_place)
}

fn shared_target(kind: Kind, answer: &Value, root_place: impl FnOnce(u64) -> Result<u64>) -> Result<Target> {
    let shared = &answer[kind.answer_field()];
    if shared["status"] != "Valid" {
        bail!("That share link doesn't work anymore");
    }

    let text = |field: &str| shared[field].as_str().filter(|value| !value.is_empty()).map(str::to_string);
    let place = match (shared["placeId"].as_u64(), shared["universeId"].as_u64()) {
        (Some(place), _) => place,
        (None, Some(universe)) => root_place(universe)?,
        (None, None) => bail!("Roblox didn't say which game that link is for"),
    };

    match kind {
        Kind::PrivateServer => {
            let code = text("linkCode").ok_or_else(|| anyhow!("Roblox didn't say which private server that link is for"))?;

            Ok(Target::Private(place, code))
        }
        Kind::Invite => Ok(text("instanceId").map_or(Target::Place(place), |id| Target::Server(place, id))),
        Kind::Game => Ok(Target::Place(place)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: &str = "0123456789abcdef0123456789abcdef";

    fn pasted_deep_link(input: &str) -> Option<String> {
        pasted_share(input).as_ref().map(deep_link)
    }

    fn target(kind: Kind, shared: Value) -> Result<Target> {
        shared_target(kind, &json!({ kind.answer_field(): shared }), |universe| Ok(universe + 1))
    }

    #[test]
    fn a_pasted_share_link_opens_what_was_shared() {
        for kind in ["Server", "ExperienceInvite", "ExperienceDetails"] {
            let expected = Some(format!("roblox://navigation/share_links?code={CODE}&type={kind}"));

            assert_eq!(pasted_deep_link(&format!(" https://www.roblox.com/share?code={CODE}&type={kind} ")), expected);
            assert_eq!(pasted_deep_link(&format!("roblox.com/share-links?type={kind}&code={CODE}&pid=share#top")), expected);
            assert_eq!(pasted_deep_link(&format!("roblox://navigation/share_links?code={CODE}&type={kind}")), expected);
        }
    }

    #[test]
    fn other_links_are_not_share_links() {
        for input in [
            "https://www.roblox.com/games/920587237/Adopt-Me?code=abc&type=Server",
            "https://www.roblox.com/share?code=abc&type=Profile",
            "https://www.roblox.com/share?code=&type=Server",
            "https://www.roblox.com/share?code=abc",
            "https://example.com/share?code=abc&type=Server",
            "920587237",
        ] {
            assert_eq!(pasted_share(input), None, "{input}");
        }
    }

    #[test]
    fn a_shared_private_server_keeps_its_code() {
        let server = json!({ "status": "Valid", "universeId": 7, "placeId": 77, "linkCode": "1234" });
        assert_eq!(target(Kind::PrivateServer, server).unwrap(), Target::Private(77, "1234".into()));

        assert!(target(Kind::PrivateServer, json!({ "status": "Valid", "placeId": 77 })).is_err());
        assert!(target(Kind::PrivateServer, json!({ "status": "Expired", "placeId": 77, "linkCode": "1234" })).is_err());
        assert!(target(Kind::PrivateServer, Value::Null).is_err());
    }

    #[test]
    fn invites_and_shared_games_join_the_right_place() {
        let invite = json!({ "status": "Valid", "placeId": 77, "instanceId": "9d95b884" });
        assert_eq!(target(Kind::Invite, invite).unwrap(), Target::Server(77, "9d95b884".into()));
        assert_eq!(target(Kind::Invite, json!({ "status": "Valid", "placeId": 77, "instanceId": null })).unwrap(), Target::Place(77));
        assert_eq!(target(Kind::Game, json!({ "status": "Valid", "universeId": 7 })).unwrap(), Target::Place(8));
    }
}
