<div align="center">

**English** · [Deutsch](README.de.md)

<img src="docs/art/banner-en.svg" width="100%" alt="TaskDeck: Your computer is up to something. Let's find out what.">

<br><br>

![License: MIT](https://img.shields.io/badge/License-MIT-7c5cff?style=flat-square)
![Platform: Linux](https://img.shields.io/badge/Linux-Arch_%7C_Debian_%7C_Fedora_%7C_openSUSE-0f7c93?style=flat-square)
![Made with Rust and egui](https://img.shields.io/badge/Made_with-Rust_%2B_egui-cf5a22?style=flat-square)
![Version 1.2.0](https://img.shields.io/badge/Version-1.2.0-28a745?style=flat-square)
[![Buy me a coffee](https://img.shields.io/badge/Buy_me_a_coffee-ffdd00?style=flat-square&logo=buymeacoffee&logoColor=black)](https://buymeacoffee.com/elbecode)
[![Website](https://img.shields.io/badge/Web-www.elbecode.dev-22b8cf?style=flat-square)](https://www.elbecode.dev)
[![A fork of taskman](https://img.shields.io/badge/Fork_of-aufkrawall%2Ftaskman-555555?style=flat-square)](https://github.com/aufkrawall/taskman)

[**Install**](#-install) · [**Look around**](#-a-little-house-tour) · [**What's new**](#-what-changed-compared-to-the-original) · [**Is it safe?**](#-a-task-manager-with-manners) · [**Questions**](#-frequently-asked)

</div>

## 👋 Hi there!

<img src="docs/art/pulsi.svg" align="right" width="132" alt="Pulsi, the TaskDeck mascot: a small curious monitor">

The fan spins up. The mouse gets sticky. Something is eating 6 GB of memory and it is *not* going to introduce itself.

**TaskDeck shows you who it is, how hungry it is, and lets you politely show it the door.** (The little one on the right is Pulsi. Pulsi watches.) Processes, live graphs, autostart, services: everything in one window, in calm glass colors instead of a spreadsheet from 1998.

<div align="center">
<img src="docs/images/en/hero.webp" width="900" alt="The processes page with apps and background processes, live device meters on the left and details of the selected app on the right">
</div>

> [!NOTE]
> **TaskDeck is a fork of [taskman](https://github.com/aufkrawall/taskman) by [aufkrawall](https://github.com/aufkrawall).** The engine, the collectors, the whole solid foundation: that is their work, and it is excellent. We took version 0.1.49, moved it onto a Linux desktop, repainted the house and added a few rooms. If you are on Windows, use the original.

## 🏠 A little house tour

| | |
|:---:|:---:|
| <img src="docs/images/en/perf.webp" alt="CPU graph with temperature and clock speed"> | <img src="docs/images/en/cores.webp" alt="One graph for each of the 24 logical processors"> |
| **The engine room: Performance**<br>Graphs that glide instead of hop. Now with the CPU temperature, so you know *why* it sounds like that. | **The choir: every core**<br>One button, 24 little graphs. Find the one core doing all the work while 23 watch. |
| <img src="docs/images/en/gpu.webp" alt="Graphics card page with engines and video memory"> | <img src="docs/images/en/mem.webp" alt="Memory page with usage graph and composition bar"> |
| **The art studio: GPU**<br>Load, video memory, temperature. In a calm blue, because orange looked worried. | **The pantry: Memory**<br>What is in use, what is cached, what is still free. No, "free RAM" is not wasted RAM. |
| <img src="docs/images/en/history.webp" alt="CPU time per program since the history was started"> | <img src="docs/images/en/startup.webp" alt="Programs that start with the desktop, enabled or disabled"> |
| **The diary: App history**<br>Who has used the most CPU time? Scripts are now counted one by one, so Python can no longer hide behind Python. | **The alarm clocks: Startup apps**<br>Who gets up with your desktop, and who may sleep in. |
| <img src="docs/images/en/services.webp" alt="List of system services with status and startup type"> | <img src="docs/images/en/details.webp" alt="Process tree with PID, user and memory"> |
| **The boiler room: Services**<br>Start, stop, enable, disable. Your desktop asks for the password before anything happens. | **The family album: Details**<br>The full process tree. Finally see who started whom, and who has to take responsibility. |

### 🖱️ Right click, and things happen

<div align="center">
<img src="docs/images/en/menu.webp" width="820" alt="Context menu of a process with end task, priority, affinity, dump and more">
</div>

End it, end its whole family, freeze it, nudge its priority, pin it to certain cores, find its file or ask the internet what on earth it is.

### 🏷️ Don't like the name? Change it.

Call it *CyberDeck*, *Control Room* or *Gerald*. Click the little pencil next to the name, right-click the title bar, or use the settings. The sidebar, the window title and your start menu follow along.

| 1. Click the pencil | 2. Type | 3. Done |
|:---:|:---:|:---:|
| <img src="docs/images/en/pencil.webp" width="270" alt="A pencil appears next to the name"> | <img src="docs/images/en/rename.webp" width="270" alt="The rename dialog"> | <img src="docs/images/en/renamed.webp" width="270" alt="The sidebar now says CyberDeck"> |

### 🎨 Pick your mood

Aurora, Ocean, Forest, Amber or Rose, each in dark and light. On KDE Plasma, **Desktop** borrows the accent color you already chose there. And the new **About** window sits right in the sidebar, no scrolling through the settings to find it.

<div align="center">
<img src="docs/images/en/colors.webp" width="820" alt="Four color themes on the performance page: ocean, amber, rose and a light forest">
</div>

| Settings → Appearance | Sidebar → About |
|:---:|:---:|
| <img src="docs/images/en/themes.webp" width="380" alt="The color theme buttons in the settings"> | <img src="docs/images/en/about.webp" width="380" alt="The About window"> |

### ☀️ For people who open the curtains

<div align="center">
<img src="docs/images/en/light.webp" width="820" alt="The processes page in the light theme"><br>
<sub>All screenshots come from a demo machine called <code>cachy-demo</code> with a user called <code>demo</code>.</sub>
</div>

## ✨ What changed compared to the original

The starting point is taskman 0.1.49. Here is what TaskDeck does differently on Linux.

| | Original | TaskDeck |
|---|---|---|
| **Home** | Windows first, Linux alongside | Linux, tuned on CachyOS with KDE Plasma |
| **Look** | Windows 11 style | Rounded glass panels, a deep blue dark theme with soft violet and cyan lights, a pale blue light theme |
| **Window** | System title bar | Its own title bar with three friendly dots that show what they do on hover |
| **Sidebar** | Page list | Page list with colored icons plus live meters for CPU, memory, disks, network and GPU |
| **Right column** | | Details of the selected process and the top CPU consumers, on wide windows |
| **Name** | taskman | TaskDeck, or whatever you like |

<details open>
<summary><b>🆕 Added</b></summary>

- Enable and disable services, with the password prompt from Polkit
- The last 30 journal lines of a selected service (windows from 1420 px)
- CPU temperature
- Buttons to switch between the overall CPU graph and one graph per core
- Grouped background processes: all those `akonadi`, `gvfs` and portal helpers share one row each
- Your own program name
- Cog and terminal symbols for processes without an icon

</details>

<details>
<summary><b>💅 Improved</b></summary>

- Graphs glide continuously between two measurements
- Linux sampling needs about a third less processor time (the gliding graphs cost a little while you watch them)
- Larger text, taller rows, and your KDE system font
- Calmer tables: soft tints instead of solid color blocks, dimmed zeros, no more cut-off column headers
- Memory in MB below 1 GB and in GB above
- Startup types of services translated, long names readable
- The CPU graph grows with the window, drives are named by device

</details>

<details>
<summary><b>🔧 Fixed</b></summary>

- Startup apps that your desktop never starts are no longer shown as enabled
- Programs run through Python, Node, Java or a shell are counted one by one in the app history
- Many more programs show their real icon
- Virtualization and platform show an answer instead of a dash where the system knows it
- CPU and memory stay visible in small windows
- Arrows in the F1 help, contrast in the light theme, "animations off" is respected

</details>

<details>
<summary><b>🧹 Removed</b></summary>

- The Drivers page, which had nothing to show on Linux

</details>

The long version is in the [changelog](CHANGELOG.md).

## 📦 Install

One script for (almost) every Linux. It finds out what you run, fetches the matching file from the latest release, checks it and installs it:

```sh
curl -LO https://github.com/elbecode-dev/TaskDeck/releases/latest/download/install-taskdeck.sh
bash install-taskdeck.sh
```

| You run | You get | Tried on |
|---|---|---|
| CachyOS, Arch, Manjaro, EndeavourOS | pacman package | CachyOS |
| Debian, Ubuntu, Mint, Pop!_OS | `.deb` | Debian 13, Ubuntu 24.04 |
| Fedora, openSUSE | `.rpm` | Fedora, openSUSE Tumbleweed |
| SteamOS, Silverblue, systems without systemd | a copy just for you in `~/.local` | |
| anything else with glibc | the portable archive | |

You will find **TaskDeck** in your application menu. Prefer to do it by hand? All files are on the [release page](https://github.com/elbecode-dev/TaskDeck/releases/latest), each with its checksum. On Arch you can also build it yourself: clone the repository and run `makepkg -si` in `packaging/arch`.

> [!IMPORTANT]
> A system install also switches on a small background service, `taskdeck-core`. It runs as root and does the privileged jobs, so you are not asked for a password all the time. If you would rather not have it: `sudo systemctl disable --now taskdeck-core`. TaskDeck works without it, but an update switches it on again. `bash install-taskdeck.sh --local` installs without it.

| I want to … | Then … |
|---|---|
| **update** | run the script again |
| **say goodbye** | run `bash install-taskdeck.sh --uninstall`. No hard feelings! |
| **see what would happen first** | add `--dry-run` |

**Coming from 1.0.0?** The package used to be called `taskman`. Say yes when your package manager asks to replace it; your settings stay.

## 🤝 A task manager with manners

- **It asks before it breaks things.** Ending several processes or disabling a service needs your yes.
- **It never makes numbers up.** If something cannot be measured, you see "—", not a comforting zero.
- **No account, no ads, no tracking.** The web only gets involved when *you* click a link or "Search online".
- **No root for the window.** The interface runs as you. Privileged jobs go through Polkit or the small service.

## 💬 Frequently asked

**Will my computer be faster afterwards?**<br>
Only if you end the thing that made it slow. TaskDeck points, you decide.

**Can I end everything?**<br>
You can try. Your desktop will have opinions.

**Does it run on Windows?**<br>
The Windows code from the original is still in here, but we neither test nor ship it. Please use [the original](https://github.com/aufkrawall/taskman).

**Wayland?**<br>
Yes. "Always on top" and remembering the window position belong to your compositor there, for example as a KWin window rule.

**Why is there still a `taskman` somewhere?**<br>
Your settings stay in `~/.config/taskman`, and `taskman` still starts TaskDeck, so that nothing from before breaks.

## ⌨️ For keyboard people

| Keys | Action |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>9</kbd> | Jump to a page |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> | Search processes |
| <kbd>Ctrl</kbd>+<kbd>N</kbd> | Run a new task |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Settings |
| <kbd>Del</kbd> | End the selected processes (asks first) |
| <kbd>F5</kbd> | Refresh |
| <kbd>F1</kbd> | Show all shortcuts |

## 🛠️ Lend a hand

Found a bug or have an idea? [Open an issue](https://github.com/elbecode-dev/TaskDeck/issues), in English or German. If the bug also happens in the original, its author will be glad to hear about it too.

<details>
<summary>For developers</summary>

<br>

You need Rust 1.95 or later and Python 3.10 or later.

```sh
cargo run --release -p tm-app            # start TaskDeck (cargo names the binary taskman)
cargo test --workspace                   # all tests
python3 build.py --check --host-only     # formatting, clippy, tests, release build
```

| Path | What it is |
|---|---|
| `crates/tm-core` | Model, engine, settings, translations |
| `crates/tm-platform` | Collectors and actions per operating system |
| `crates/tm-ui` | Theme and fonts |
| `crates/tm-app` | The interface |
| `crates/tm-service` | The background service |
| `llm-wiki/` | Maintainer notes, inherited from the original and extended |

</details>

## ☕ Fuel for Pulsi

TaskDeck is free and stays free. No paid version, no locked buttons, no "upgrade to end this process".

But if it has ever helped you catch the thing that was eating your memory, you can buy me a coffee. It is converted into evenings of bug hunting with remarkably little loss.

<div align="center">

<a href="https://buymeacoffee.com/elbecode"><img src="docs/art/coffee-qr.webp" width="240" alt="QR code to buymeacoffee.com/elbecode, with a winking coffee mug in the middle"></a>

**[☕ buymeacoffee.com/elbecode](https://buymeacoffee.com/elbecode)**

<sub>Scan it or click it. Thank you! 💜 (This one goes to TaskDeck. The author of the original has links of their own, just below.)</sub>

</div>

## 💜 Credits

- **[aufkrawall](https://github.com/aufkrawall)** wrote [taskman](https://github.com/aufkrawall/taskman), the foundation of everything here, and the [egui-clearcpu](https://github.com/aufkrawall/egui-clearcpu) fork that renders it so crisply. If TaskDeck makes you happy, consider supporting them: [GitHub Sponsors](https://github.com/sponsors/aufkrawall) · [Ko-fi](https://ko-fi.com/aufkrawall) · [Buy Me a Coffee](https://buymeacoffee.com/aufkrawall)
- **TaskDeck** is continued by **Christian** ([elbecode-dev](https://github.com/elbecode-dev)), with help from Claude. Contact: [christiangit@icloud.com](mailto:christiangit@icloud.com) · [Buy me a coffee](https://buymeacoffee.com/elbecode)

<div align="center">

<br>

**Thanks for stopping by! Please close your tabs on the way out.**

<sub>© 2026 aufkrawall · © 2026 Christian (elbecode-dev) · <a href="LICENSE">MIT License</a></sub>

</div>
