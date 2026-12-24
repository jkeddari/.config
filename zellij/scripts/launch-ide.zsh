#!/bin/zsh
set -e

config_dir=${0:A:h:h}

# Reuse the initial tab as the IDE shell so its pending input stays in place.
if [[ -n ${ZELLIJ:-} && ${ZELLIJ_ORIGIN_PANE_ID:-} == terminal_* &&
      $(zellij action query-tab-names) == 'Tab #1' ]]; then
    zellij action new-tab --name gitui --cwd "$PWD" --no-focus -- \
        /bin/zsh -ic 'gitui; exec /bin/zsh -i'
    zellij action new-tab --name helix --cwd "$PWD" --no-focus \
        --layout "$config_dir/layouts/helix.kdl"
    zellij action rename-tab shell
    zellij action move-tab right
    zellij action move-tab right
else
    exec zellij --layout "$config_dir/layouts/ide.kdl"
fi
