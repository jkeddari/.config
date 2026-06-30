local wezterm = require 'wezterm'
local right_status = require('events.right-status')

local config = {
    keys = require("keybinds"),
    leader = {
        key = "a",
        mods = "CTRL",
        timeout_milliseconds = 1000,
    },

    enable_tab_bar = true,
    hide_tab_bar_if_only_one_tab = false,
    use_fancy_tab_bar = false,
    tab_bar_at_bottom = true,

    window_background_opacity = 0.95,
    macos_window_background_blur = 10,

    -- window_decorations = "RESIZE",
    color_scheme = "Gruvbox dark, soft (base16)",
    font_size = 15,
    font = wezterm.font_with_fallback {
        "Hack Nerd Font Mono",
    },
}

wezterm.on("format-window-title", function(tab, pane, tabs)
    local workspace = wezterm.mux.get_active_workspace()
    local workspaces = wezterm.mux.get_workspace_names()

    local position = nil
    for i, name in ipairs(workspaces) do
        if name == workspace then
            position = i
            break
        end
    end

    local index = ""
    if position then
        index = string.format("[%d/%d] ", position, #workspaces)
    end

    return "🧠 " .. index .. workspace
end)


-- Setup right status bar with battery and calendar
right_status.setup({
    date_format = '%a %d %b %H:%M'
})

return config
