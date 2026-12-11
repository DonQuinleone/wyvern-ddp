# Installation

Download the latest build from the [releases page](https://github.com/DonQuinleone/wyvern-ddp/releases).

| System | Download | Requires |
| --- | --- | --- |
| macOS | `Wyvern.DDP_<version>_universal.dmg` (Apple silicon and Intel) | macOS 12 or later |
| Windows | `Wyvern.DDP_<version>_x64-setup.exe` or `.msi` | Windows 10 or 11, x64 |
| Linux | `.AppImage`, `.deb` or `.rpm` | x86_64 with WebKitGTK 4.1 |

- **macOS:** open the `.dmg` and drag Wyvern DDP to Applications. Builds are not yet signed with an Apple Developer ID, so the first launch is refused. Open **System Settings > Privacy & Security** and choose **Open Anyway** next to the message about Wyvern DDP. You do this once.
- **Windows:** run the `-setup.exe`, or the `.msi` if you deploy with Group Policy. If SmartScreen warns, choose **More info**, then **Run anyway**.
- **Linux:** make the `.AppImage` executable and run it, or install the `.deb` (Debian, Ubuntu) or `.rpm` (Fedora, openSUSE).

To build from source you need Rust, Node 26 or later and pnpm. See [CONTRIBUTING.md](https://github.com/DonQuinleone/wyvern-ddp/blob/master/CONTRIBUTING.md).
