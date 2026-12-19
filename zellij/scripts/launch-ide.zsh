#!/bin/zsh
set -e

config_dir=${0:A:h:h}

# Like the old WezTerm shortcut, use the focused shell for GitUI and add two tabs.
if [[ ${ZELLIJ_ORIGIN_PANE_ID:-} == terminal_* ]]; then
    zellij action rename-tab gitui
    zellij action write-chars --pane-id "$ZELLIJ_ORIGIN_PANE_ID" gitui
    zellij action send-keys --pane-id "$ZELLIJ_ORIGIN_PANE_ID" Enter
    zellij action new-tab --name helix --layout "$config_dir/layouts/helix.kdl" --cwd "$PWD"
    zellij action new-tab --name shell --cwd "$PWD"
else
    zellij --layout "$config_dir/layouts/ide.kdl"
fi

