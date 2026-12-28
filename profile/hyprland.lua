-- Hyprland 0.55+. UI and services are implemented by Nivra.
local nivra = "~/.local/bin/nivra "
hl.monitor({ output = "", mode = "preferred", position = "auto", scale = "auto" })
hl.config({
  general = {
    gaps_in = 5, gaps_out = 12, border_size = 2, layout = "dwindle",
    col = { active_border = "rgba(ffab90ff)", inactive_border = "rgba(383947aa)" },
  },
  decoration = {
    rounding = 10,
    blur = { enabled = true, size = 5, passes = 2 },
    shadow = { enabled = true, range = 16, render_power = 3, color = 0x66000000 },
  },
  input = {
    kb_layout = "us,ru", kb_options = "grp:alt_shift_toggle", follow_mouse = 1,
    touchpad = { natural_scroll = true, tap_to_click = true },
  },
  animations = { enabled = true },
  misc = { disable_hyprland_logo = true, disable_splash_rendering = true },
})
hl.on("hyprland.start", function()
  hl.exec_cmd(nivra .. "run")
  hl.exec_cmd("hypridle")
  hl.exec_cmd("systemctl --user start hyprpolkitagent.service")
end)

local function exec(key, cmd)
  hl.bind(key, hl.dsp.exec_cmd(cmd))
end
exec("SUPER + Return", "kitty fish")
exec("SUPER + E", "xdg-open ~")
exec("SUPER + L", "hyprlock")
exec("SUPER + SHIFT + R", nivra .. "reload")
exec("SUPER + CTRL + R", nivra .. "run")
exec("SUPER + D", nivra .. "launcher")
exec("SUPER + A", nivra .. "control")
exec("SUPER + N", nivra .. "history")
exec("SUPER + T", nivra .. "theme")
exec("SUPER + C", nivra .. "calendar")
exec("SUPER + Escape", nivra .. "power")
exec("Print", nivra .. "shot")
exec("SUPER + SHIFT + S", nivra .. "area")

hl.bind("SUPER + Q", hl.dsp.window.close())
hl.bind("SUPER + V", hl.dsp.window.float({ action = "toggle" }))
hl.bind("SUPER + F", hl.dsp.window.fullscreen({ mode = "fullscreen", action = "toggle" }))
hl.bind("SUPER + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind("SUPER + mouse:273", hl.dsp.window.resize(), { mouse = true })
for _, dir in ipairs({"left", "right", "up", "down"}) do
  hl.bind("SUPER + " .. dir, hl.dsp.focus({ direction = dir }))
end
for i = 1, 10 do
  hl.bind("SUPER + " .. (i % 10), hl.dsp.focus({ workspace = i }))
  hl.bind("SUPER + SHIFT + " .. (i % 10), hl.dsp.window.move({ workspace = i }))
end
for key, action in pairs({
  XF86AudioRaiseVolume = "louder", XF86AudioLowerVolume = "quieter",
  XF86AudioMute = "mute", XF86AudioMicMute = "mic",
  XF86MonBrightnessUp = "brighter", XF86MonBrightnessDown = "dimmer",
  XF86AudioPlay = "play", XF86AudioNext = "next", XF86AudioPrev = "prev",
}) do
  local repeats = action == "louder" or action == "quieter" or action == "brighter" or action == "dimmer"
  hl.bind(key, hl.dsp.exec_cmd(nivra .. action), { repeating = repeats })
end
hl.curve("nivra", { type = "bezier", points = {{0.18, 0.82}, {0.26, 1}} })
hl.animation({ leaf = "windows", enabled = true, speed = 2.2, bezier = "nivra", style = "popin 96%" })
hl.animation({ leaf = "workspaces", enabled = true, speed = 1.8, bezier = "nivra", style = "slide" })
hl.animation({ leaf = "layers", enabled = true, speed = 1.4, bezier = "nivra", style = "fade" })
hl.animation({ leaf = "fade", enabled = true, speed = 1.4, bezier = "nivra" })
exec("SUPER + W", nivra .. "wallpapers")
exec("SUPER + grave", nivra .. "scratch")
exec("SUPER + Tab", nivra .. "windows")
exec("SUPER + H", nivra .. "hud")
exec("SUPER + P", nivra .. "focus")
hl.window_rule({
    name = "nivra-drop", match = { class = "^nivra-drop$" },
    workspace = "special:nivra silent", float = true,
    size = "monitor_w*0.76 monitor_h*0.50", move = "monitor_w*0.12 76",
})
hl.animation({ leaf = "specialWorkspace", enabled = true, speed = 2.0, bezier = "nivra", style = "slidevert" })
exec("SUPER + Space", nivra .. "dashboard")
exec("SUPER + M", nivra .. "media")
