<p align="left">
  <img src="./banner/banner_twitter.png" alt="Twitter Video Downloader Banner" style="max-width: 100%;"/>
</p>

# Twitter video downloader CLI

[![CI (Test + SCA + SBOM)](https://github.com/reneboygarcia/twitter_video/actions/workflows/ci.yml/badge.svg)](https://github.com/reneboygarcia/twitter_video/actions/workflows/ci.yml)
[![CodeQL](https://github.com/reneboygarcia/twitter_video/actions/workflows/codeql-analysis.yml/badge.svg)](https://github.com/reneboygarcia/twitter_video/actions/workflows/codeql-analysis.yml)

A command-line tool written in Rust that downloads videos from Twitter and X using `yt-dlp`.

---

## Features

- **Interactive mode**: Guided prompt flow powered by inquire.
- **Direct command mode**: Download a video by passing a tweet URL (`twitdl <url>`).
- **Progress indicator**: Real-time progress bar powered by indicatif.
- **Quality selection**: Choose `best`, `medium`, or `low`.
- **Custom output path**: Save to your Downloads directory or to a path you specify.
- **Update command**: `twitdl update` checks for a newer release and upgrades a Homebrew install.
- **Shell completions**: Generates completion scripts for Zsh, Bash, Fish, and PowerShell.
- **Write safety**: Refuses output paths in system directories and removes the partial file when a download fails or is interrupted with Ctrl+C.

---

## Quick start

**Install with Homebrew**

```bash
brew tap reneboygarcia/tap
brew trust reneboygarcia/tap
brew install twitdl
```

**Run**

```bash
twitdl                                                          # Interactive menu
twitdl <tweet-url>                                              # Direct download (best quality)
twitdl <tweet-url> --quality best --output ~/Desktop/video.mp4  # Custom quality and output path
twitdl update                                                   # Check for updates and upgrade
twitdl update --check-only                                      # Check for updates without upgrading
twitdl completions zsh                                          # Shell tab completion for Zsh
twitdl --help                                                   # Show help text
twitdl --version                                                # Show version information
```

<details>
<summary><strong>Install from source</strong></summary>

### Prerequisites
1. **Rust toolchain**: Install Rust and Cargo from [rust-lang.org](https://www.rust-lang.org/tools/install).
2. **yt-dlp**: Install `yt-dlp` and make sure it is on your `PATH`.

### Steps
```bash
git clone https://github.com/reneboygarcia/twitter_video.git
cd twitter_video
cargo install --path .
```

</details>

---

## Command options

- `-q, --quality <QUALITY>`: Video quality (`best`, `medium`, `low`).
- `-o, --output <PATH>`: Output directory or file path.
- `-g, --guide`: Force interactive guided mode.
- `-u, --update`: Check for updates and upgrade.
- `-V, --version`: Print version information.
- `-h, --help`: Show help text.

---

## Updating

```sh
twitdl update              # Check for a new release and upgrade
twitdl update --check-only # Check without upgrading
```

For a Homebrew install, `twitdl update` runs `brew upgrade reneboygarcia/tap/twitdl`.

---

## Shell completions

```sh
twitdl completions zsh > ~/.zsh/completion/_twitdl
```

Supported shells are `zsh`, `bash`, `fish`, and `powershell`.

---

## Security

- **Dependency scanning**: CI runs Trivy on every push and pull request and publishes a CycloneDX SBOM.
- **Static analysis**: CodeQL scans the Rust code and the workflow files.
- **Path validation**: Output paths that escape the downloads directory or point into system directories are rejected.

To report a vulnerability, see [SECURITY.md](SECURITY.md).

---

## Development

Developer workflows are defined in the [Makefile](Makefile).

- CLI entry point: [src/main.rs](src/main.rs)
- Download engine: [src/downloader.rs](src/downloader.rs)
- Update checker: [src/update_checker.rs](src/update_checker.rs)
- Tests: [tests/](tests/)

---

## License

MIT. See [LICENSE](LICENSE).

---

## Author

[Reneboy Garcia](https://github.com/reneboygarcia)
