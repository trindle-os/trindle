> [!IMPORTANT]
> **Trindle is still being built.** It changes fast, so expect things to move around and sometimes break. Come and help shape it: join us at [trindle.org](https://trindle.org), with Join the community at the top right.

<div align="center">

<img src="docs/images/banner.png" width="1280" alt="Trindle: a small desktop, ring or bar, for Debian">

<a href="START-HERE.md"><img src="docs/images/ai-welcome.png" width="600" alt="AI Contributions Welcome"></a>

[![Version](https://img.shields.io/badge/version-0.9.5-fbc711?style=flat-square&labelColor=18181b)](CHANGELOG.md)
[![Licence](https://img.shields.io/badge/licence-GPL--3.0--or--later-fbc711?style=flat-square&labelColor=18181b)](LICENSE)
[![Base](https://img.shields.io/badge/base-Debian%2013-fbc711?style=flat-square&labelColor=18181b)](https://trindle.org/install.html)
[![Telemetry](https://img.shields.io/badge/telemetry-none-fbc711?style=flat-square&labelColor=18181b)](SECURITY.md)

[trindle.org](https://trindle.org) · [A look round](https://trindle.org/tour.html) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

## Before you install

**Most of what is described here is written and running; a few parts are still being built.** What it has not had is a year of other people's hardware,
other people's printers and other people's ideas about what a computer ought to
do. Please put it on a spare machine and tell us what breaks.

**Back up anything that matters first.** Installing changes how a machine
starts, logs in and handles disks, and it replaces or resizes what is on the
disk you choose.

**Trindle starts on 64-bit computers with UEFI or the older BIOS.** A few tablets
and mini PCs have a 64-bit processor but 32-bit UEFI (Intel Bay Trail and Cherry
Trail, such as the Asus T100). The stick starts on those too, and Trindle installs
on a whole disk there; it cannot be installed beside another system on them. This
has been tried in a virtual machine, not yet on such a computer.

<img src="docs/img/ring-desktop.png" width="520" alt="The ring: a few favourite apps round it, rows of round buttons for tools, sound and power in the middle, and the time and date">

</div>

Comments are stripped from the published code to keep it lean.

Trindle is a desktop with a ring or a bar, whichever suits you. It is written in Rust, down to the
compositor that puts every window on the screen, with Debian 13 underneath. With the ring, nothing
sits on the screen while you work but your windows and the wallpaper: click at the very edge of the
screen, or press Super, and the ring opens in the middle, your programs round it and the clock in the
centre. With the bar, a menu, your favourites, a button for each open window, tools and the clock sit
along the foot of the screen. The choice is made on the first screen of the USB stick or while
installing, and can be changed in Settings.

It is built for a cursor and a fingertip, and once the optional voice extra is
added in Settings you can open an app by saying its name, understood on the
machine itself with nothing sent anywhere.

Free, open source, and no account, no telemetry and no company behind a login.

## New in beta 5

**Install beta 5 fresh from the new image** rather than updating beta 4.

- A bar can be used in place of the ring.
- An app in its sandbox that wants to record asks first, and one that will not open in its sandbox asks whether to turn the sandbox off for that app.
- Changes that let another program act for you ask for the administrator password every time, in Trindle's own box, which says what it is for.
- Up to nine desktops, and a main screen can be chosen.
- Debian's own apps are in Apps beside Flathub and AppImageHub.

The full list is in the [changelog](CHANGELOG.md).

<div align="center">
<img src="docs/img/bar-desktop.jpg" width="900" alt="The bar with its menu open: a volume slider and a line of letters on the left, the apps beside them, and along the foot the menu button, favourites, tools and the clock">
</div>

## How it works

<div align="center">
<img src="docs/images/how-it-works.png" width="900" alt="Three steps: write the image to a USB stick, install, then click the edge of the screen to open the ring">
</div>

## What is in it

| | |
| --- | --- |
| **The ring** | Open windows, favourites, everything else under All apps, the clock, and round buttons for sound, Bluetooth, Wi-Fi, brightness and battery. Opens with a click at the very edge of the screen, a double click on the empty desktop, or Super. |
| **The bar** | In place of the ring: a menu that rises out of it, favourites, a button for each open window, tools, the battery, notifications and the clock. |
| **Quick panels** | Press a button and a page opens in the middle of the ring: volume and microphone, Bluetooth pairing, Wi-Fi with a password box, brightness, battery and power modes. |
| **Tools in the ring** | Round buttons in the middle of the ring for Settings, Apps, Activity, Drives, Screenshot, the clipboard, notifications, the magnifier, the eye dropper and Report a problem, and the tray icons of other programs. At most four tray icons show; a button opens the rest. |
| **Apps** | Flathub apps, AppImages, Debian's own, software sources, and backups of app settings you can carry to another computer. |
| **Snapshots** | On Btrfs, the system is photographed before and after every software change. Put it back from Settings, or from the boot menu when it will not start. |
| **Clipboard** | What you copied, with a filter, pins, and forgetting after a time you choose. Never pastes into anything by itself. |
| **Voice** | Optional, added in Settings. Tap the middle of the ring and speak; it stops when you stop talking. It runs on the computer and nothing you say is sent anywhere. |
| **Light or dark** | Chosen in Settings, Appearance, with twenty colours for the highlight, or one you type; the whole desktop follows at once. |
| **Magnifier** | A round button in the ring turns on a circle of magnified screen that follows your finger or pointer, at 2.6 times life size. |
| **On-screen keyboard** | A round button in the ring, once it is switched on in Settings, for a touchscreen. |
| **Printers** | Settings finds printers on the network, looks for the driver each one wants, and adds it. |
| **Updates** | Your apps, Debian and Trindle itself on one page, each with one button, and a snapshot taken round every change. |

## Quick start

Trindle comes as an installation image, built from `tools/iso/`. Write it to a USB stick, start the computer from it and press **Install Trindle**. Nothing else is needed; the steps are below. Once installed with the ring, click at the very edge of the screen, or press Super, and the ring opens.

## Installing

**From the image.** Write the ISO to a USB stick with Impression, balenaEtcher
or `dd`, start the computer from it, look around first if you like, then press
**Install Trindle**. The Trindle Installer asks four things: your language, which the keyboard
and time follow; the disk, whole or shared with Windows or another Linux; a lock
for the disk if you want one, opened by a password or by the computer's own TPM
chip; and your name and password. Other systems on the disk are listed in the
boot menu afterwards.

<div align="center">
<img src="docs/img/installer-welcome.jpg" width="700" alt="The Trindle Installer, with the mark rolling along its line of steps and boxes for language, keyboard and time">
</div>

There is no other way in. There is no install script to clone and run, and no
package to add to a Debian you already have: the image is the only way to get
Trindle.

If the login screen ever fails, **Ctrl+Alt+F2** gives a text login: Trindle uses
only VT 7 and leaves the other consoles alone.

> Trindle is provided as is, with no warranty of any kind, and you use it at
> your own risk. It changes how the computer starts, logs in and handles disks,
> so back up anything that matters first. See sections 15 and 16 of `LICENSE`.
> It is tested on Debian stable only; on testing or unstable it has not been
> tried and nothing can be promised.

## Keys

| Keys | What happens |
| --- | --- |
| Super, or Super + Space | The ring opens or closes |
| Super + Enter, or Ctrl + Alt + T | Terminal |
| Super + I | Settings |
| Super + Q | Close the window |
| Super + Up / Super + Down | Fill the screen, or tuck the window away |
| Super + D | Show the desktop, and bring the windows back |
| Super + L | Lock the screen, once locking is switched on |
| Super + K | Every keyboard shortcut, in a list |
| Super + Alt + S | Will turn Trindle's own screen reader on or off; it is being built, and for now says so |
| Super + N | The keyboard into the notifications |
| Ctrl + Shift + Esc | Activity, to see and stop what is running |
| Alt + Tab | Each open window to the front in turn |
| Print, or Super + Shift + S | Screenshot: the screen freezes, you drag out a part or take it all and mark it, and Enter saves it into ~/Pictures/Screenshots and copies it |
| Shift + Print | Screenshot of the whole screen at once |

## How it is put together

One Rust program answers to almost every `trindle-*` name; `trindle --names`
lists them. Two are programs of their own, built from the same source:
`trindle-compose`, the compositor, which puts every window on the screen, from
the login screen on; and `trindle-unlock`, the
disk-password screen, which runs before the desktop is there.

These run as root, each with only the powers it needs:

- `trindle-admin`, through pkexec or a system timer: it checks every argument
  and reads passwords from standard input alone.
- `trindle-thunder`, the Thunderbolt guard: may only read folders.
- `trindle-usb-retry`, which retries a USB port that failed: may only read the
  kernel log, and nothing at all when it lets go of USB hubs before a restart.
- `trindle-controller`, which makes game controllers: may only change user.
- `trindle-dns --started` and `--stopped`, which point the system at the
  blocker and back; the blocker itself runs as its own user.
- `trindle-boxed --patch`, which puts security fixes into the packages inside app folders.
- `trindle-unlock`, the disk-password screen and the start-up and shut-down picture.
- `trindle-chip-close`, which closes the security chip for the rest of the start where the start-up image did
  not: may only use the chip and write in /run.
- `trindle-keyring`, which opens your keyring with your password as you log in.

| Path | What is in it |
| --- | --- |
| `src/` | The program. Installed in `/usr/lib/trindle`. |
| `share/` | Stylesheet, icons, wallpapers, fonts, GRUB theme. |
| `config/` | The compositor's shortcuts and the session's environment (`config/desktop/`), the terminal's and GTK's settings, and the starting favourites. |
| `system/` | The system's own files Trindle installs: greetd, polkit, PAM, GRUB, initramfs, systemd, apt, dpkg, udev, sysctl, tmpfiles, the portal and kernel settings. |
| `tools/iso/` | The installation image builder. |
| `docs/` | The pictures this page shows. The website at trindle.org is its own repository, trindle-site. |

Your own settings live outside the repository, in `~/.config/trindle/`:
`trindle.conf`, `environment` (the keyboard layout chosen in Settings) and, if
you add one, your own `shortcuts.xml`.

## Building it

Trindle is built on Debian 13. Cargo fetches the Trindle Toolkit from its
repository at the commit `Cargo.toml` names. `share/style.css`,
`share/themes`, `src/said.rs` and `src/compose/protocols/own_press.xml` are
copies of the Toolkit's own, and `cargo test` fails if one differs from the
Toolkit it was built with.

```bash
sudo apt install cargo rustc rust-clippy pkg-config libpam0g-dev libxkbcommon-dev libpixman-1-dev \
    libseat-dev libinput-dev libudev-dev libgbm-dev libdrm-dev libdisplay-info-dev
cargo build --release
cargo test --release
```

To work on the Toolkit and Trindle together, check the Toolkit out beside
this folder and put this in `.cargo/config.toml` (not committed). While it
stands, cargo writes the local copy into `Cargo.lock` in place of the commit,
so `tools/build.sh` does not hold that build to the lock; run `tools/lock.sh`
before committing the lock. A clean clone has no such file, and
`tools/build.sh` builds it with `--locked`:

```toml
[patch."https://github.com/trindle-os/trindle-toolkit"]
trindle-toolkit = { path = "../trindle-toolkit" }
```

Help is a program and a repository of its own, trindle-help. The tests that
tie Trindle's "More" messages to Help's pages take its small library from the
commit Cargo.toml names, so a clean clone needs nothing beside it. To work on
both together, patch it to the folder beside this one:

```toml
[patch."https://github.com/trindle-os/trindle-help"]
trindle-help = { path = "../trindle-help" }
```

The installation image (`tools/iso/build.sh`) takes Trindle's other packages (the icon sets, Folders, Help,
Welcome and the rest) only from a list of their hashes named by `TRINDLE_OWN_DEBS`; the script says what is
missing before it does anything.

Inside a Trindle session, any part can be run by name:

```bash
target/release/trindle ring
target/release/trindle apps
target/release/trindle settings --panel network
```

A new Settings page is one file in `src/settings/panels/` and one line in that
folder's `mod.rs`.

### The Debian packages Trindle installs

Installed with `--no-install-recommends`; nothing else is pulled in.

<!-- packages -->
| Package | For |
| --- | --- |
| `xwayland` | older X11 programs |
| `libseat1` | the screen, keyboard and mouse, handed over by logind |
| `libpam-systemd` | logind itself, named so libseat1 never brings seatd, which hands the keyboards to group video |
| `libinput10` | keyboard, mouse, touchpad and touchscreen |
| `libgbm1` | buffers the graphics card draws into |
| `libdisplay-info2` | what each screen says it can do |
| `libegl1` | drawing with the graphics card, or the processor without one |
| `libegl-mesa0` | the graphics driver behind it |
| `libgles2` | what the compositor draws with |
| `libgl1-mesa-dri` | the drivers themselves, and llvmpipe for no graphics chip |
| `mesa-vulkan-drivers` | Vulkan on AMD, Intel and the processor, for games and for boxed programs that borrow it |
| `mesa-va-drivers` | video decoding on AMD graphics, which saves battery |
| `intel-media-va-driver` | video decoding on Intel graphics, which saves battery |
| `libpixman-1-0` | the compositor's cursor and fallback drawing |
| `libxkbcommon0` | keyboard layouts in the compositor |
| `trindle-folders` | the file manager, a package of its own |
| `trindle-help` | Help, a package of its own; one of the programs a person cannot uninstall |
| `trindle-welcome` | the Welcome tour at the first login, a package of its own |
| `trindle-toolkit-lang` | the Toolkit's words in every language, shared with Folders and Help |
| `trindle-voice` | speech for the screen reader and Talk; the models (253 MB) are added by the image build |
| `trindle-reporting` | Reporting: the crash window and the report button, a package of its own |
| `libvpx9` | moving wallpapers, played by Trindle itself |
| `appstream` | asks apt to fetch Debian's list of desktop apps (DEP-11) and their icons, which Apps searches |
| `zstd` | app settings backups |
| `unzip` | fonts added in Settings |
| `xdg-desktop-portal` | file and link access for programs in their own folder |
| `hunspell-en-gb` | spelling in Text, British English |
| `libfuse2t64` | older AppImages |
| `fuse3` | newer AppImages |
| `greetd` | login manager |
| `curl` | release download |
| `systemd-coredump` | keeps the details of a crash, for a report the person chooses to send |
| `ca-certificates` | TLS for the download |
| `fonts-noto-core` | wide language coverage |
| `fonts-noto-cjk` | Chinese, Japanese and Korean |
| `fonts-dejavu-core` | monospace |
| `fonts-noto-color-emoji` | colour emoji |
| `xdg-utils` | xdg-open |
| `xdg-user-dirs` | the xdg-user-dir command other programs ask for their folders (Trindle makes the folders itself) |
| `libglib2.0-bin` | gio, default apps |
| `dbus-user-session` | session bus |
| `trindle-circle-icon-theme` | the round app icons, the default; from Trindle's own repository |
| `trindle-square-icon-theme` | the same icons on rounded squares, the other choice |
| `trindle-cursor-theme` | Trindle's own mouse pointer, normal and big |
| `trindle-keyboard` | the on-screen keyboard at login and on touch screens |
| `papirus-icon-theme` | what both build on, and the pictures inside the icons Trindle makes |
| `apparmor` | loads the guard profiles packages ship, such as the printing service's |
| `pipewire-audio` | sound |
| `alsa-ucm-conf` | sound jacks and microphones on laptops with a DSP or SoundWire chip |
| `alsa-topology-conf` | sound chip layouts the same laptops need |
| `libasound2-plugins` | lets a boxed program that opens ALSA reach the sound guard (pulse plugin) |
| `network-manager` | networking |
| `network-manager-config-connectivity-debian` | spots Wi-Fi that wants a sign-in first, through Debian's own check; always on |
| `network-manager-openvpn` | imports and runs OpenVPN files in Settings > Network (WireGuard is in the kernel and NetworkManager); never the -gnome one |
| `wpasupplicant` | Wi-Fi: NetworkManager finds no network without it |
| `wireless-regdb` | Wi-Fi country rules: without them 5 GHz channels are slow to appear and 6 GHz is off |
| `ppp` | DSL logins (PPPoE) and some mobile broadband: NetworkManager only recommends it |
| `modemmanager` | mobile broadband, on laptops with a SIM: NetworkManager cannot use a modem without it; kept so Trindle works on any computer, and started only when a modem shows up |
| `bluez` | Bluetooth |
| `upower` | battery |
| `power-profiles-daemon` | power modes |
| `iio-sensor-proxy` | tablets and 2-in-1s: lets the screen turn with the device; asleep with no accelerometer |
| `bolt` | Thunderbolt: lets fwupd update the controller and lets a docked device be approved |
| `switcheroo-control` | laptops with two graphics cards: lists them so a program can start on the other one |
| `fprintd` | fingerprint readers: started only when asked, so nothing runs without one |
| `libpam-fprintd` | a finger unlocks the lock screen beside the password; its profile for logins is switched off |
| `polkitd` | authorisation |
| `pkexec` | runs trindle-admin |
| `bubblewrap` | walls round debs installed in their own folder, and round plugins |
| `passt` | pasta: the network room of a plugin allowed to reach the home network only |
| `xdg-dbus-proxy` | the filtered session bus of a boxed AppImage |
| `cups` | printing |
| `cups-client` | lpstat, lpadmin, lp |
| `cups-filters` | driverless printer discovery |
| `colord` | printing: colour profiles for printers, which cups asks for; started only when asked |
| `printer-driver-all` | drivers for older printers |
| `hplip` | HP printers and scanners |
| `libsane1` | scanner support |
| `libsane-common` | scanner support files |
| `ipp-usb` | scanners and printers that need no driver, over USB |
| `sane-airscan` | scanners that need no driver, over the network |
| `libsane-hpaio` | HP scanners |
| `sane-utils` | scanner tools |
| `avahi-daemon` | network printer discovery |
| `libnss-mdns` | names ending in .local, for network printers and storage boxes by name |
| `systemd-zram-generator` | compressed memory swap, on by default, so a computer with little memory slows down later; a switch in Settings |
| `nftables` | the firewall that keeps out connections this computer did not ask for |
| `fwupd` | firmware updates for the computer and its parts |
| `fwupd-amd64-signed` | the signed piece fwupd starts at boot to put new firmware in place |
| `unattended-upgrades` | Debian's security fixes, installed by themselves every day from apt's daily timer; its all-day watcher is not kept |
| `systemd-timesyncd` | network time |
| `locales` | languages |
| `xkb-data` | keyboard layouts |
| `console-setup` | the chosen keyboard at the disk-password screen |
| `udisks2` | drives: mounting, formatting and their parts |
| `exfatprogs` | exFAT, for drives shared with Windows and Macs |
| `dosfstools` | FAT, for small sticks and older devices |
| `ntfs-3g` | NTFS: making, resizing and repairing Windows drives |
| `eject` | ejecting discs and memory cards |
<!-- /packages -->

No X11 session and no GNOME session, and Trindle's own windows use neither GTK
nor Qt. Xwayland is there for older programs
written for X11: Trindle's compositor starts it with the desktop, never at the
login screen.

## Where your data lives

Your own settings live outside the repository, in `~/.config/trindle/`. There is no account and no telemetry. By default Trindle looks for updates by itself soon after login and every few hours; one switch in Settings, About this computer, turns that off, and then it looks only when you ask. That switch also stops the daily refresh of the lists of sites the blocker keeps out, if you have switched it on. Debian's security fixes still install by themselves every day. Beyond that, the clock is set from time servers on the internet and NetworkManager checks from time to time whether a Wi-Fi network wants a sign-in. Everything else happens only when you ask, and every contact is listed on the [privacy page](https://trindle.org/privacy.html). A problem report goes only when you press Send.

| File | What it holds |
| --- | --- |
| `trindle.conf` | Your settings, as chosen in Settings |
| `environment` | The keyboard layout chosen in Settings |
| `shortcuts.xml` | Your own shortcuts, if you add one |

## Security

Only the programs listed under [How it is put together](#how-it-is-put-together) run as root, each with only the powers it needs. Programs and plugins run in their own sealed boxes. To report a problem privately, see [SECURITY.md](SECURITY.md).

Software sources you add yourself are other people's programs. They come from a signed apt repository that apt checks.

## Contributing

**AI is welcome.** Build Trindle with your own AI assistant, no coding knowledge needed: [START-HERE.md](START-HERE.md). The rules for assistants are in [AGENTS.md](AGENTS.md).

Report bugs at [trindle.buildmorphic.com/report](https://trindle.buildmorphic.com/report) and ask questions on the [Buildmorphic community](https://trindle-community.buildmorphic.com). Trindle is free to fork. See [CONTRIBUTING.md](CONTRIBUTING.md). Contact: [distro@trindle.org](mailto:distro@trindle.org).

## Licence

Trindle is free software under the GPL-3.0-or-later. The full text is in [LICENSE](LICENSE). Copyright 2026 the Trindle project. Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## Disclaimer

Trindle is provided as is, with no warranty of any kind, and you use it at your own risk. It changes how the computer starts, logs in and handles disks, so back up anything that matters first. See sections 15 and 16 of `LICENSE`.
