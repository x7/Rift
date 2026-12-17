# Rift

A native Roblox launcher written in Rust with egui. It opens fast, looks clean, and gets you into a game with as few clicks as possible.

## What it does

- **Discover and search.** Browse Roblox's own sorts, search for experiences, or paste any game link or place ID to join straight away.
- **Game pages.** Screenshots, description, likes, visits, favourites, genre, public servers you can join directly, and the game's passes.
- **Accounts.** Sign in with Roblox Quick Login by scanning a QR code or typing a code, keep several accounts, and switch between them from the titlebar.
- **Friends.** See who's online or in a game and jump into their server.
- **Fast flags.** Add, edit and remove FFlags without touching JSON by hand.

## Platforms

| Platform | How Rift plays | Studio |
| --- | --- | --- |
| Linux | Through [Sober](https://sober.vinegarhq.org), installed from Flathub for you if it's missing | [Vinegar](https://vinegarhq.org) |
| Windows | Downloads and updates the official client itself and registers `roblox://` links | Official Studio |
| macOS | Downloads and updates the official client itself | Official Studio |

On Linux, Sober keeps its own Roblox login, so the Rift account you pick doesn't change who Sober plays as.

## Install

Download the [latest build](https://github.com/x7/Rift/releases/latest).

- **Windows:** unpack `rift-windows.zip` and run `rift.exe`.
- **macOS:** unpack `rift-macos.zip` and move `Rift.app` to Applications. It runs on Apple silicon and Intel. The app isn't notarized, so macOS will ask you to allow it in Privacy & Security the first time.
- **Linux (x86-64):** unpack `rift-linux.tar.gz` and run `rift`, or `install.sh` to add it to your app menu.

## Building

You need Rust 1.85 or newer.

```sh
git clone https://github.com/x7/Rift
cd Rift
cargo run --release
```

The binary ends up in `target/release/rift`. On Linux you need the usual X11 or Wayland development libraries that any egui app needs.

## Where things are stored

Settings, recent games, favourites and fast flags live in your local data folder under `Rift`:

- Linux: `~/.local/share/Rift`
- Windows: `%LOCALAPPDATA%\Rift`
- macOS: `~/Library/Application Support/Rift`

Signed in accounts are kept in `accounts.json` in the same folder. On Linux and macOS the file is only readable by you. It holds your Roblox session cookies, so don't share it.

## License

MIT. Figtree and JetBrains Mono are bundled under the SIL Open Font License, see `assets/fonts`.

Rift isn't affiliated with or endorsed by Roblox Corporation.
