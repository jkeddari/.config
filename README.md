# Dotfiles

My personal development configuration.

## Helix

The Helix configuration requires my [custom Helix fork](https://github.com/jkeddari/helix/tree/helix-auto-reload). The standard release does not support these settings.

- Automatic saving and formatting.
- Automatic reload of externally modified files, even with unsaved local edits.

### Install with Homebrew

Install the prebuilt [custom Helix release](https://github.com/jkeddari/helix/releases) on macOS or Linux.

```sh
brew tap jkeddari/tap
brew trust --formula jkeddari/tap/helix-custom
brew install jkeddari/tap/helix-custom
```

This installs `hx` and its matching runtime. If the standard Helix formula is installed, unlink it first with `brew unlink helix`.

## Other tools

- Zellij: custom shortcuts, IDE layout and session bar.
- Zsh: aliases and native completions.
- Starship: shell prompt.
