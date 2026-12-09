<!-- vitrine:debut -->
<p align="center">
  <img src="docs/vitrine/logo.png" width="200" alt="ZapFast Glass logo">
</p>

<h1 align="center">ZapFast Glass: native WhatsApp, in dark glass</h1>

<p align="center"><b>The native WhatsApp client ZapFast, redrawn as neutral dark glass.</b></p>

<p align="center">
  An unofficial MIT fork of <a href="https://github.com/crmne/zapfast">ZapFast</a>: floating glass cards, graphite bubbles, the same app underneath.<br>
  The interface patch is a single commit over the upstream release. Linux x86_64 builds, installed with one command.
</p>

<p align="center">
  <img src="docs/vitrine/badge-1.png" height="24" alt="Rust: egui">
  <img src="docs/vitrine/badge-2.png" height="24" alt="fork of: crmne/zapfast">
  <img src="docs/vitrine/badge-3.png" height="24" alt="Linux: x86_64 release">
  <img src="docs/vitrine/badge-4.png" height="24" alt="licence: MIT">
</p>

<p align="center">
  <a href="#install-zapfast-glass"><img src="docs/vitrine/bouton-1.png" height="36" alt="Install"></a>
  <a href="#what-glass-changes"><img src="docs/vitrine/bouton-2.png" height="36" alt="What Glass changes"></a>
</p>
<!-- vitrine:fin -->

<!-- glass:debut -->
> [!NOTE]
> **ZapFast Glass is an unofficial fork of [ZapFast](https://github.com/crmne/zapfast)**, the native WhatsApp client by Carmine Paolino. It changes how the app looks and nothing else. For the app itself (features, guides), go to the original project; its README follows this note. **Report problems with this build [here](https://github.com/PIWI10/zapfast-glass/issues)**, and to ZapFast only once you have reproduced them on an official build.
>
> 🇫🇷 [Version française](README.fr.md)

## What Glass changes

ZapFast already has glass of its own: its Messages bubble style frosts the chat header with a real blur and, on macOS, Windows and Hyprland, lets the desktop show through the window. A JSON theme can also give the window a see-through colour. Those are palettes and materials: a theme is 21 colours, and the layout stays the same.

Glass redraws the layout itself, for dark palettes that use WhatsApp's bubbles, so it lives in the code (`src/ui/chrome.rs`, `src/theme.rs`):

- **Floating glass cards.** The rail, the chat list, the chat header, the composer and the side panes are translucent cards with a sheen and a hairline rim, laid over a painted graphite backdrop with a few faint halos. The window stays opaque and nothing is blurred: the frosted look is built from layers, so it is the same on every compositor and GPU.
- **Neutral graphite bubbles.** Your messages are a slate gradient (`#2b2f36`), the others white glass. Each end of the gradient is darkened until the text reads at 4.6:1 or better, a little over WCAG AA.
- **Rounder, quieter controls.** Fields, menus and dialogs are white tints over the card beneath them, with larger radii and more room inside the bubbles.
- **No hue of its own.** Glass applies to every dark palette that uses WhatsApp's bubbles, and stays neutral grey whatever the palette's accent. Light palettes and the Messages bubble style keep ZapFast's own look.

Everything else is ZapFast: the same protocol code, encrypted archive, settings, shortcuts and languages. The interface patch is **one commit** over the upstream release (15 source files, about 1,500 lines), with tests of its own, so upstream's suite keeps guarding the stock look. The fork's other commits only add its own files: screenshots, installer, release workflow and this note.

![ZapFast Glass showing a conversation](docs/glass/glass.png)

| Settings | Contact info | Communities |
|---|---|---|
| ![Settings on glass](docs/glass/settings.png) | ![Contact info on glass](docs/glass/info.png) | ![A community on glass](docs/glass/communities.png) |

The screenshots show the demo mode's sample chats, not real conversations.

## Install ZapFast Glass

**Linux, x86_64, one command** (glibc 2.36 or newer: Debian 12, Ubuntu 22.10, Fedora 37, Arch):

```sh
curl -fsSL https://raw.githubusercontent.com/PIWI10/zapfast-glass/glass/packaging/glass/install.sh | bash
```

It downloads the latest [release](https://github.com/PIWI10/zapfast-glass/releases), checks its SHA-256, and installs for your user only, without root: the binary as `~/.local/bin/zapfast-glass`, an icon, and a **ZapFast Glass** entry in your application launcher. You can also download the archive yourself, unpack it and run `./install.sh`.

**From source** (any Linux, and the way to build for another architecture):

```sh
# Arch Linux
sudo pacman -S --needed rust alsa-lib pipewire clang libxkbcommon wayland cmake perl
# Debian 13, Ubuntu 24.04 or newer (with Rust from https://rustup.rs)
sudo apt install build-essential cmake perl clang libclang-dev libasound2-dev libpipewire-0.3-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev

git clone https://github.com/PIWI10/zapfast-glass
cd zapfast-glass
packaging/glass/install.sh        # builds with cargo, then installs as above
```

Then open **ZapFast Glass** and link your phone as described [below](#link-your-phone). To look first without a WhatsApp account, run the demo: `cargo run --features demo -- --demo`.

`packaging/glass/install.sh --uninstall` removes the binary, the icon and the launcher entry. Your chats and settings stay.

### Good to know

- **One account, two apps.** Glass installs beside the official ZapFast and uses the same account, chats and settings (`~/.config/zapfast`, `~/.local/state/zapfast`). You can switch between them without linking again, but **never run the two at once**: quit one (`zapfast quit` or `zapfast-glass quit`) before opening the other.
- **Updates are manual.** ZapFast's in-app updater only replaces official portable downloads (it looks for `zapfast-portable.txt` beside the executable), so it never overwrites a Glass install. Run the install command again when a new `glass-*` release appears.
- **GIF search needs your own GIPHY key**, as in any build made without upstream's key.
- Glass is always drawn in the bundled Inter typeface, which its spacing is tuned for, so Settings offers no font choice.
- Only Linux is tested and released. The patch touches shared interface code only, so macOS and Windows are untried rather than excluded.

## Following ZapFast

| Branch or tag | Based on |
|---|---|
| `glass` (default) | ZapFast **v0.22.0**, the latest published release |
| `glass-<version>` tags | the release builds of this fork (`glass-0.21.3` is the previous one) |

Moving to a new upstream release is one rebase, because only one commit touches ZapFast's code:

```sh
git remote add upstream https://github.com/crmne/zapfast   # once
git fetch upstream --tags
git rebase --onto vX.Y.Z vA.B.C glass                       # from the old release to the new one
cargo test --locked --all-features --lib                    # upstream's suite plus the glass tests
```

The move from 0.21.3 to 0.22.0, a release that added the Communities and Updates pages and redrew the controls, left conflicts in seven source files, a few lines each. The new pages took the glass look without a change.

## Credits and licence

ZapFast is © Carmine Paolino and its contributors, under the [MIT licence](LICENSE). The Glass changes are © 2026 PIWI10 and released under the same licence. Third-party notices are in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

This fork is not affiliated with ZapFast's maintainer, WhatsApp or Meta. WhatsApp is a trademark of its owner. The same [account risk](https://zapfast.rocks/what-is-zapfast/#account-safety) applies as with ZapFast.

The original README follows.
<!-- glass:fin -->

---

<p align="center">
  <img src="docs/assets/images/logo.svg" alt="ZapFast logo" width="88" height="88">
</p>

<h1 align="center">ZapFast</h1>

<p align="center"><strong>WhatsApp, native and fast.</strong><br>A lightweight WhatsApp app for Linux, macOS, and Windows.</p>

<p align="center">
  <a href="https://zapfast.rocks/download/"><strong>Download</strong></a> ·
  <a href="https://zapfast.rocks/getting-started/">Getting started</a> ·
  <a href="https://zapfast.rocks/using-zapfast/">User guide</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<p align="center">
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Built_with-Rust-00a884" alt="Built with Rust"></a>
  <a href="https://zapfast.rocks/download/"><img src="https://img.shields.io/badge/Linux_%C2%B7_macOS_%C2%B7_Windows-24292f" alt="Linux, macOS, and Windows"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-00a884" alt="MIT license"></a>
</p>

ZapFast is a WhatsApp client written in Rust with
[egui](https://www.egui.rs) and [fastframe](https://fastframe.dev), the
framework behind a family of native desktop apps. It links to your phone as a
companion device through
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) and has no browser
engine. In our Linux test it opens in under a second and uses about 200 MB of
idle RAM, against 1.13 GB for WhatsApp Web.
[See the measurements](https://zapfast.rocks/benchmarks/).

The interface is available in English, Chinese (Simplified and Traditional),
Dutch, French, German, Indonesian, Italian, Javanese, Polish, Portuguese
(Brazil and Portugal), Russian, Spanish, Sundanese, and Turkish.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshot-light.png">
  <img src="docs/screenshot.png" alt="ZapFast showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview">
</picture>

<details>
<summary><strong>Watch ZapFast in action</strong></summary>

https://github.com/user-attachments/assets/2bf86b54-45fc-4add-8de7-c426c3cdad9b

</details>

[Features](#your-chats-on-your-desktop) · [Install](#install) · [Link your phone](#link-your-phone) · [Help](#guides-and-help)

## Your chats, on your desktop

| Feature | What you can do |
|---|---|
| **Messages** | Send formatted text, replies, edits, reactions, forwards, pictures, files, stickers, GIFs, polls, and voice messages. |
| **Media in the chat** | Play voice messages, videos, round video messages, GIFs, and animated stickers in place. |
| **Your history** | Keep your chats in an encrypted archive on this computer, fetch older messages from your phone as you scroll, and export locally saved chat history as text or a ZIP with downloaded attachments. |
| **Several numbers** | Link more than one WhatsApp number and switch between them in one window. |
| **Desktop controls** | Use keyboard shortcuts, select and copy text across messages, and stay linked in the tray with notifications. |
| **Themes** | Choose light, dark, system appearance, or custom colours. On Omarchy, follow your desktop theme. |
| **Privacy** | Hide locked chats behind a code, or the whole window behind an app lock. Nothing goes to a server of ours. |

## Install

| Platform | Installation |
|---|---|
| **macOS** | `brew install --cask crmne/tap/zapfast`, or [download the Mac app](https://zapfast.rocks/download/#macos). |
| **Arch Linux** | `yay -S zapfast-bin` |
| **Windows** | Choose your build on the [Download page](https://zapfast.rocks/download/#windows). |
| **Other Linux** | Find Nix, AppImage, and other options on the [Download page](https://zapfast.rocks/download/#linux). |
| **From source** | Follow [Getting started](https://zapfast.rocks/getting-started/) for dependencies and commands. |

## Link your phone

1. Open ZapFast. It shows a QR code.
2. On your phone, open WhatsApp, then **Settings**, **Linked devices**,
   **Link a device**, and scan the code. Or click **Link with phone number**
   and enter the eight-character code on your phone.
3. Your recent chats arrive from the phone. Older messages follow as you
   scroll up.

The link survives restarts, and your phone does not need to stay online to
read what ZapFast has already stored. See
[Getting started](https://zapfast.rocks/getting-started/) for the full
walkthrough and [How it links](https://zapfast.rocks/how-it-links/) for the
details.

## Guides and help

The complete guide lives at **[zapfast.rocks](https://zapfast.rocks/)**.

| You want to… | Read |
|---|---|
| Know what ZapFast does and does not do yet | [What is ZapFast?](https://zapfast.rocks/what-is-zapfast/) |
| Link your phone or build from source | [Getting started](https://zapfast.rocks/getting-started/) |
| Learn messages, stickers, polls, and shortcuts | [Using ZapFast](https://zapfast.rocks/using-zapfast/) |
| Find settings, stored files, encryption, the app lock, and updates | [Settings and files](https://zapfast.rocks/settings-and-files/) |
| Make your own theme | [Making a theme](https://zapfast.rocks/themes/) |
| Understand what stays on this computer | [How it links](https://zapfast.rocks/how-it-links/) |
| Understand account risk | [Account safety](https://zapfast.rocks/what-is-zapfast/#account-safety) |
| Report a bug or propose a feature | Read [Contributing](CONTRIBUTING.md), then use the [issue forms](https://github.com/crmne/zapfast/issues/new/choose). |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or pull
request. To look at the interface without a WhatsApp account, run:

```sh
cargo run --features demo -- --demo
```

[AGENTS.md](AGENTS.md) describes the architecture, [DEMO.md](DEMO.md) the
demo pages, screenshots, and recorded tours, and
[PACKAGING.md](PACKAGING.md) releases and packages.

Native notifications use Fastframe on Linux, macOS and Windows. ZapFast keeps
its account/chat routing, privacy settings, notification limits and sound
previews. Clicks open the announced message; reading a chat withdraws its
tracked notifications. OS permissions and notification presentation still apply.


## More native apps

**Want Spotify just as fast and native?** [Spotifast](https://spotifast.rocks)
is ZapFast's sibling. Both are built on
[fastframe](https://fastframe.dev).

## Acknowledgements

ZapFast uses [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust),
[egui](https://www.egui.rs), [fastframe](https://fastframe.dev), the
[Inter](https://rsms.me/inter/) typeface and Noto Color Emoji (OFL), and
[Lucide](https://lucide.dev) icons (ISC), also used for the chat wallpaper
doodles. The notification sounds are [Pidgin](https://pidgin.im)'s, under the
GPL-2.0 (see `assets/sounds/`).

ZapFast is an unofficial client and is not affiliated with WhatsApp or Meta.
Using an unofficial client may be against WhatsApp's terms of service and
could get an account suspended. Use it at your own risk. WhatsApp is a
trademark of WhatsApp LLC.

Licensed under the [MIT License](LICENSE).

## Star history

<a href="https://www.star-history.com/?repos=crmne%2Fzapfast&amp;type=date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=crmne/zapfast&amp;type=date&amp;theme=dark">
    <img alt="ZapFast GitHub stars over time" src="https://api.star-history.com/chart?repos=crmne/zapfast&amp;type=date">
  </picture>
</a>

<!-- vitrine:famille:debut -->
---

<p align="center"><sub>
  <b>Rust apps</b>, from the same family:<br>
  <a href="https://github.com/PIWI10/marches-rs">marches-rs</a> ·
  <a href="https://github.com/PIWI10/webapps-rs">webapps-rs</a>
</sub></p>
<!-- vitrine:famille:fin -->
