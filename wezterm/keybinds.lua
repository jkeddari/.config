local wezterm = require("wezterm")


wezterm.on("next-workspace", function(window, pane)
    local mux = wezterm.mux
    local current = mux.get_active_workspace()
    local list = mux.get_workspace_names()

    table.sort(list)

    local index = nil
    for i, name in ipairs(list) do
        if name == current then
            index = i
            break
        end
    end

    if index then
        local next_index = (index % #list) + 1
        local next_name = list[next_index]

        window:perform_action(
            wezterm.action.SwitchToWorkspace { name = next_name },
            pane
        )
    end
end)

wezterm.on("prev-workspace", function(window, pane)
    local mux = wezterm.mux
    local current = mux.get_active_workspace()
    local list = mux.get_workspace_names()

    table.sort(list)

    local index = nil
    for i, name in ipairs(list) do
        if name == current then
            index = i
            break
        end
    end

    if index then
        local prev_index = (index - 2 + #list) % #list + 1 -- boucle inverse
        local prev_name = list[prev_index]

        window:perform_action(
            wezterm.action.SwitchToWorkspace { name = prev_name },
            pane
        )
    end
end)

local keys = {
    -- Panes actions
    { key = "LeftArrow",  mods = "ALT",       action = wezterm.action.ActivatePaneDirection("Left"), },
    { key = "RightArrow", mods = "ALT",       action = wezterm.action.ActivatePaneDirection("Right"), },
    { key = "UpArrow",    mods = "ALT",       action = wezterm.action.ActivatePaneDirection("Up"), },
    { key = "DownArrow",  mods = "ALT",       action = wezterm.action.ActivatePaneDirection("Down"), },
    { key = "-",          mods = "LEADER",    action = wezterm.action.SplitPane({ direction = "Down", size = { Percent = 50 }, }), },
    { key = ")",          mods = "LEADER",    action = wezterm.action.SplitPane({ direction = "Right", size = { Percent = 50 }, }), },
    { key = "w",          mods = "LEADER",    action = wezterm.action.CloseCurrentPane({ confirm = false }), },

    -- Tab actions
    { key = "LeftArrow",  mods = "ALT|CTRL",  action = wezterm.action.ActivateTabRelative(-1), },
    { key = "RightArrow", mods = "ALT|CTRL",  action = wezterm.action.ActivateTabRelative(1), },
    { key = "x",          mods = "LEADER",    action = wezterm.action.CloseCurrentTab({ confirm = false }), },
    { key = "t",          mods = "LEADER",    action = wezterm.action.SpawnTab("CurrentPaneDomain"), },

    -- Workspaces actions
    { key = "RightArrow", mods = "SHIFT|ALT", action = wezterm.action.EmitEvent("next-workspace"), },
    { key = "LeftArrow",  mods = "SHIFT|ALT", action = wezterm.action.EmitEvent("prev-workspace"), },
    { key = "W",          mods = "LEADER",    action = wezterm.action.ShowLauncherArgs { flags = "WORKSPACES", }, },
    {
        key = "R",
        mods = "LEADER",
        action = wezterm.action.PromptInputLine {
            description = "Rename current workspace",
            action = wezterm.action_callback(function(window, pane, line)
                if line and #line > 0 then
                    local mux = wezterm.mux
                    local current = mux.get_active_workspace()
                    mux.rename_workspace(current, line)
                end
                window:set_config_overrides(window:get_config_overrides() or {})
            end),
        },
    },

    -- Launch IDE
    {
        key = "i",
        mods = "LEADER",
        action = wezterm.action_callback(function(window, pane)
            -- Tab 1: gitui
            local gituiTab = pane:tab()
            pane:send_text("gitui\n")
            gituiTab:set_title("gitui")

            -- Tab 2: helix + shell
            local helixTab, top_pane, _ = window:mux_window():spawn_tab({})
            top_pane:send_text("hx\n")
            top_pane:split({
                direction = "Bottom",
                size = 0.2,
            })
            helixTab:set_title("helix")

            -- Tab 3: shell
            local shellTab, _, _ = window:mux_window():spawn_tab({})
            shellTab:set_title("shell")
        end),
    },
}

return keys
