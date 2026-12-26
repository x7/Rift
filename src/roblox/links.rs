const LINK_MARKERS: [&str; 3] = ["/games/", "placeid=", "/experiences/"];

fn place_id(input: &str) -> Option<u64> {
    let text = input.trim();
    if let Ok(id) = text.parse::<u64>() {
        return Some(id);
    }

    let lower = text.to_ascii_lowercase();
    LINK_MARKERS.iter().find_map(|marker| {
        let position = lower.find(marker)?;

        leading_number(&text[position + marker.len()..])
    })
}

fn private_server_code(input: &str) -> Option<String> {
    let marker = "linkcode=";
    let position = input.to_ascii_lowercase().find(marker)?;
    let code: String = input[position + marker.len()..]
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || "-_".contains(*character))
        .collect();

    Some(code).filter(|code| !code.is_empty())
}

pub fn pasted_target(input: &str) -> Option<Target> {
    let place = place_id(input)?;

    Some(match private_server_code(input) {
        Some(code) => Target::Private(place, code),
        None => Target::Place(place),
    })
}

fn leading_number(text: &str) -> Option<u64> {
    let number: String = text.chars().take_while(|character| character.is_ascii_digit()).collect();

    number.parse().ok()
}

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Place(u64),
    Server(u64, String),
    Private(u64, String),
}

impl Target {
    pub fn place(&self) -> u64 {
        match self {
            Target::Place(place) | Target::Server(place, _) | Target::Private(place, _) => *place,
        }
    }
}

pub fn deep_link(target: &Target) -> String {
    match target {
        Target::Place(place) => format!("roblox://experiences/start?placeId={place}"),
        Target::Server(place, id) => format!("roblox://experiences/start?placeId={place}&gameInstanceId={id}"),
        Target::Private(place, code) => format!("roblox://experiences/start?placeId={place}&linkCode={code}"),
    }
}

pub fn player_link(ticket: &str, target: &Target, now_ms: u128, tracker: u64) -> String {
    let base = format!("https://www.roblox.com/Game/PlaceLauncher.ashx?browserTrackerId={tracker}");
    let launcher = match target {
        Target::Place(place) => format!("{base}&isPlayTogetherGame=false&request=RequestGame&placeId={place}"),
        Target::Server(place, id) => format!("{base}&isPlayTogetherGame=false&request=RequestGameJob&placeId={place}&gameId={id}"),
        Target::Private(place, code) => format!("{base}&request=RequestPrivateGame&placeId={place}&linkCode={code}"),
    };
    let url = crate::roblox::http::url_encode(&launcher);

    format!("roblox-player:1+launchmode:play+gameinfo:{ticket}+launchtime:{now_ms}+placelauncherurl:{url}+browsertrackerid:{tracker}+robloxLocale:en_us+gameLocale:en_us+channel:+LaunchExp:InApp")
}

pub fn is_roblox_link(arg: &str) -> bool {
    let lower = arg.to_ascii_lowercase();

    lower.starts_with("roblox:") || lower.starts_with("roblox-player:")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_ids_and_links() {
        assert_eq!(place_id(" 920587237 "), Some(920587237));
        assert_eq!(place_id("https://www.roblox.com/games/4924922222/Brookhaven-RP"), Some(4924922222));
        assert_eq!(place_id("roblox://placeId=123&launchData=x"), Some(123));
        assert_eq!(place_id("roblox://experiences/start?placeId=77"), Some(77));
        assert_eq!(place_id("https://www.roblox.com/home"), None);
        assert_eq!(place_id("hello"), None);
    }

    #[test]
    fn spots_roblox_links() {
        assert!(is_roblox_link("roblox-player:1+launchmode:play"));
        assert!(is_roblox_link("ROBLOX://experiences/start?placeId=1"));
        assert!(!is_roblox_link("--settings"));
    }

    #[test]
    fn builds_launch_links() {
        let server = Target::Server(920587237, "9d95b884".into());
        assert_eq!(deep_link(&Target::Place(77)), "roblox://experiences/start?placeId=77");
        assert_eq!(deep_link(&server), "roblox://experiences/start?placeId=920587237&gameInstanceId=9d95b884");

        let link = player_link("TICKET", &server, 1700, 5);
        assert!(link.starts_with("roblox-player:1+launchmode:play+gameinfo:TICKET+launchtime:1700+placelauncherurl:https%3A%2F%2Fwww.roblox.com"));
        assert!(link.contains("request%3DRequestGameJob%26placeId%3D920587237%26gameId%3D9d95b884"));
        assert!(!link.contains("&"));
    }

    #[test]
    fn a_private_server_link_joins_that_server() {
        let code = "12345678901234567890123456789012";
        let pasted = format!(" https://www.roblox.com/games/920587237/Adopt-Me?privateServerLinkCode={code}&ref=share ");
        let target = pasted_target(&pasted).unwrap();
        assert_eq!(deep_link(&target), format!("roblox://experiences/start?placeId=920587237&linkCode={code}"));

        let link = player_link("TICKET", &target, 1700, 5);
        assert!(link.contains(&format!("request%3DRequestPrivateGame%26placeId%3D920587237%26linkCode%3D{code}+")));

        assert_eq!(pasted_target(&format!("roblox://placeId=77&linkCode={code}")), Some(Target::Private(77, code.into())));
    }

    #[test]
    fn an_ordinary_link_still_joins_the_game() {
        assert_eq!(pasted_target("https://www.roblox.com/games/920587237/Adopt-Me"), Some(Target::Place(920587237)));
        assert_eq!(pasted_target("https://www.roblox.com/games/920587237/Adopt-Me?privateServerLinkCode="), Some(Target::Place(920587237)));
        assert_eq!(pasted_target("https://www.roblox.com/share?code=abc&type=Server"), None);
    }
}
