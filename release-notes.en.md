## Éclat Launcher 0.9.7

### Servers
- The official **Astralith** server card now shows the number of players online right now as "X / Y players online", with a green pill when players are connected.
- The number is refreshed every 60 s while the Worlds & Servers tab is open, and with the **Refresh** button.
- While checking, the card shows "Checking the server…"; if Astralith does not answer, it shows "Server offline".
- No data is saved: the number is requested directly from the server.

### Technical
- Version 0.9.7.
- New `core-stats` module `server_status`: server query with the Minecraft protocol status request (Server List Ping), bounded timeout and response limited to 1 MiB.
- New Tauri command `get_default_server_status`, online player pill in the Worlds & Servers tab, simulated browser preview, French and English translations, architecture documentation and Windows guide updated.

## Éclat Launcher 0.9.6

### Servers
- New official server **Astralith** (`nexus.exilone.fr:9014`), always shown first in the **Servers** category of the Worlds & Servers tab with a highlighted card, its icon and a button to copy the address.
- Astralith is also added automatically to the Minecraft **Multiplayer** list (the instance's `servers.dat`), with its icon and a colored name, without removing servers already saved by the player.
- The server is added or refreshed when the tab opens and on every game launch. An unreadable or oversized `servers.dat` file is never overwritten.

### Technical
- Version 0.9.6.
- `ServerInfo` exposes `defaultServer` and `iconDataUrl`; `list_servers` always includes Astralith first.
- New `core-stats` module `servers_dat`: NBT reading and writing of `servers.dat` (size and depth limits, atomic write, unknown entries kept), embedded 64 × 64 PNG icon.
- Official server card in the Worlds & Servers tab, simulated browser preview, French and English translations, architecture documentation and Windows guide updated.

## Éclat Launcher 0.9.5

### Mods
- Each installed mod now has a **Disable** / **Enable** button in the Mods tab. A disabled mod stays in the list and its file is not removed: it is renamed with the `.disabled` extension, so the game no longer loads it.
- The player can launch the game without a mod, then enable it again at any time. A "Disabled" badge and the real file name are shown.
- Updating a disabled mod keeps it disabled. A file modified by hand is not renamed, and removal also deletes the file of a disabled mod.

### Technical
- Version 0.9.5.
- `core-mods` engine: `disabled` field in the `.eclat-mods.json` manifest and `set_mod_enabled` function (rename `name.jar` ↔ `name.jar.disabled`).
- New Tauri command `set_mod_enabled`, button in the Mods tab, simulated browser preview, French and English translations, architecture documentation and Windows guide updated.

## Éclat Launcher 0.9.4

### Updates
- The automatic update check now runs every 6 hours while the launcher is open, in addition to startup (previously: once every 24 hours).
- The 6-hour interval is kept even after a restart: the check is scheduled again after the remaining time.
- After a network failure, the check is retried after one hour. A found update stops the loop until it is installed.
- The "Check for updates" button in Settings still starts an immediate check and reschedules the cycle.
- The setting is now called "Check automatically" and its text shows the 6-hour rhythm.

### Technical
- Version 0.9.4.
- Updates store: 6-hour interval, resume after the remaining time, retry after 1 hour.
- French and English translations, README, PRIVACY and architecture documentation updated.

## Éclat Launcher 0.9.3

### Badges
- **Badges** tab redesign: the page is organized into five families (Playtime, Consistency, Endurance, Collection, Special) and seven tiers (Bronze, Silver, Gold, Platinum, Diamond, Legend, Special).
- 70 badges in total, including 53 new challenges: hours played (from 15 min to 1,000 h), single-day records, day streaks (2 to 365) and days played, single-game length and average length, mods, versions, worlds, engines, early bird and weekend.
- New summary at the top of the page with a progress ring, per-tier counters and the next goal; filters by state (All, Unlocked, To unlock) and by family.
- Badges based on the number of finished games ("Regular", "Veteran", "Launch legend") were removed. "First step" now rewards starting a first game.

### Technical
- Version 0.9.3.
- The `core-stats` engine computes the new badge families (best day, days played, average length, worlds, engines, night owl, early bird, weekend) and exposes each badge's category, series and tier.
- New French and English translations; README and architecture documentation updated.

## Éclat Launcher 0.9.2

### Skins
- 70 new real YouTube creator skins in the **Creators** category, bringing the gallery to 100 skins: Dream, Technoblade, MrBeast, DanTDM, CaptainSparklez, Stampy Cat, Mumbo Jumbo, Xisuma, Vegetta777, and more.
- 19 modern skins come from the Youtubers Ingame 3.0.0 mod by Janne_MC (MIT license) and 51 classic skins from the Youtubers+ Mod 1.10.4 by supercat765 (zlib license).
- The selected skin's author and license are shown in the Skins tab.
- Credits and full license texts are installed with the launcher; skins remain visible only to the player.

### Technical
- Version 0.9.2.
- The `core-skin` catalogue contains 100 skins (30 original and 70 creator skins), each with its author and license.
- New import scripts `scripts/import_creator_skins.py` and `scripts/skins_defs_creators.py`; skin and credits generation updated.
- Catalogue tests and browser preview updated.

## Éclat Launcher 0.9.1

### Skins
- New **Skins** tab: choose from 30 built-in skins in 6 categories (Classics, Adventure, Fantasy, Winter, Neon, Mystery), with a preview of the selected skin.
- No file to import: the gallery ships with the launcher, and the Minecraft default skin remains available.
- The choice is saved in the settings and applied the next time Minecraft starts.
- The skin is visible to the player only; other players see the default skin. It is not linked to a Microsoft account.

### Technical
- Version 0.9.1.
- New `core-skin` module: catalogue of the 30 skins, choice validation and launch files preparation.
- The local OfflineSkinInjector 0.1.2 agent is included with its GPL-3.0 licence and source.
- Added tests for the gallery, the `selectedSkinId` setting and the skin JVM arguments.

## Éclat Launcher 0.9.0

### Worlds, servers and favorites
- New **Worlds & Servers** tab: the Worlds category shows the name, version, game mode, size, last played date, playtime and icon of each world. The Servers category shows the name, address, playtime and last connection.
- Add and remove favorite servers from the tab, with total playtime on each server.
- Server playtime is calculated from the Minecraft log, even if the launcher was closed during the game.

### Mods
- Check installed mods for updates on Modrinth.
- **Update** button for one mod and **Update all** for the selected version, with a summary of successes and failures.
- A manually modified mod is no longer deleted without checking during an update or removal.

### Launch and backups
- New **Close the launcher when Minecraft starts** option in Settings, off by default: the game keeps running and the launcher starts normally next time it is opened.
- A running game is no longer erased from statistics when the launcher closes: the session is closed on the next opening with the real duration.
- New **Automatic backup** option, on by default: a world backup is created at most once every 24 hours, and the last 5 automatic backups are kept.

### Interface
- Interface available in **French and English** (Language setting in Settings).
- New **What's new** tab: release notes can be read in the launcher, with a marker when a new version has not been read yet.

### Fixes
- Quilt now installs the latest stable loader version instead of an old beta version.
- Windows native libraries are filtered by the PC architecture.
- Loader libraries not needed on Windows are no longer downloaded.
- A corrupted download is retried instead of failing immediately.
- Installing a Vanilla version now selects it automatically.

### Technical
- Version 0.9.0.

## Éclat Launcher 0.8.2

### Statistics
- Removed the "Completed games", "Best day", "Days played" and "Favorite version" cards.
- The "Current streak" card is now a large animated card: a multi-layer flame that waves, follows the mouse, intensifies on hover and throws sparks on click.
- Added "Best streak" with progress from the current streak toward the record, and a "Current record" state when the record is matched.
- The flame adapts when no game is recorded, in both dark and light themes.

### Technical
- Version 0.8.2.

## Éclat Launcher 0.8.1

### Home and launch
- New home screen without the "Launcher status" card.
- Progress adapted to the task: 4 steps for a launch (Preparation, Java, Starting, In game) and 5 for an installation (Preparation, Download, Java, Verification, Done). An animated bar replaces "0%" when progress cannot be measured.
- **In game** state: as soon as Minecraft logs show the game is ready, the home screen turns green with an "In game" badge and a "Stop game" button. The Downloads page also shows "In game" and "Stop".
- README screenshots updated, with a screenshot of the "In game" state.

### Technical
- Version 0.8.1.

## Éclat Launcher 0.8.0

### Modrinth modpacks (.mrpack)
- New **Modpacks** tab: without a search, the most downloaded modpacks on Modrinth for the selected version and loader are shown; search results are sorted by relevance.
- The main `.mrpack` file is downloaded from Modrinth and checked with SHA-1, then the ZIP archive and its `modrinth.index.json` index (format 1, game `minecraft`) are checked before any write.
- The modpack's Minecraft version and loader must match the selected version (Fabric, Quilt, Forge or NeoForge; Vanilla is refused). A different loader version only shows a warning.
- Each declared file is checked with SHA-1 and size; allowed addresses are limited to `.mrpack` format hosts (`cdn.modrinth.com`, `cdn-raw.modrinth.com`, `github.com`, `raw.githubusercontent.com`, `gitlab.com`). Client `unsupported` files are ignored, `optional` files are installed.
- Overrides are applied in format order: `overrides/` then `client-overrides/` (the client wins); `server-overrides/` is ignored. Forbidden paths, reserved Windows names, symbolic links and file/folder conflicts are refused.
- Everything is prepared in a temporary folder, then installed with backup and rollback on failure. A local `.eclat-modpacks.json` manifest tracks installed files; one modpack is accepted per version, and reinstalling the same project is allowed.
- Removal deletes added files that are still intact and keeps files modified by the player. Tauri commands and the browser preview support search; real installation remains reserved for the Windows app.

### Technical
- Version 0.8.0.

## Éclat Launcher 0.7.0

### Modrinth resource packs and shaders
- Two new tabs, **Resource packs** and **Shaders**: without a search, the most downloaded on Modrinth for the selected version are shown; search results are sorted by relevance, as for mods.
- Each main file is checked with SHA-1 before being placed in the version's `resourcepacks` or `shaderpacks` folder.
- A separate local manifest (`.eclat-resourcepacks.json`, `.eclat-shaders.json`) tracks installed files; the list lets you check they are present and remove them.
- No loader is required to download a resource pack or shader. To use shaders in game, Iris or OptiFine is required.
- Tauri commands and the browser preview support both resource types; real installation remains reserved for the Windows app.

### Technical
- Version 0.7.0.

## Éclat Launcher 0.6.0

### First start and username
- New first-start screen: the player chooses their username (3 to 16 letters, digits or underscores), clicks "Confirm and enter" and arrives in the launcher.
- The username is saved in settings and in the active version so Minecraft uses that name on launch.
- Existing settings from an older version do not ask for the username again after updating.
- At the top left of the sidebar, only the player's username is shown, with the pencil button to change it.

### Simplified version selection
- Removed the **Profiles**, **Optimization** and **Hardware** tabs, as well as the **Optimize** category.
- The **Versions** tab is now the only place to choose a version: choose the type (Vanilla, Fabric, Quilt, Forge or NeoForge), install a version or select the default version.
- The **PLAY** button launches the selected version. A finished installation automatically selects the installed version.
- The home screen shows the player's username, the selected version, the loader and the installation status.
- Text in Mods, Backups, Statistics, Badges and Settings no longer mentions profiles.
- The allocated RAM and username changed in Settings apply to the selected version.

### Visual fix
- Fixed the active tab bar in the sidebar: it was shifted upward because of a double translation (CSS animation and centering utility). It is now vertically centered on the tab.

### Technical
- New `onboardingCompleted` setting (Rust and TypeScript), with migration of existing settings.
- Version 0.6.0.
