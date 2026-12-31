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
  hl.exec_cmd("~/.local/bin/nivra-start")
  hl.exec_cmd("hypridle")
  hl.exec_cmd("systemctl --user start hyprpolkitagent.service")
end)

local function exec(key, cmd)
  hl.bind(key, hl.dsp.exec_cmd(cmd))
end
exec("SUPER + Return", nivra .. "terminal")
exec("SUPER + E", nivra .. "files")
exec("SUPER + L", "hyprlock")
exec("SUPER + SHIFT + R", nivra .. "reload")
exec("SUPER + CTRL + R", "~/.local/bin/nivra-start restart")
exec("SUPER + A", nivra .. "launcher")
exec("SUPER + D", nivra .. "control")
exec("SUPER + N", nivra .. "history")
exec("SUPER + SHIFT + T", nivra .. "theme")
exec("SUPER + SHIFT + C", nivra .. "calendar")
exec("SUPER + Escape", nivra .. "power")
exec("Print", nivra .. "area")
exec("SHIFT + Print", nivra .. "shot")
exec("SUPER + P", nivra .. "area")

hl.bind("SUPER + Q", hl.dsp.window.close())
hl.bind("CTRL + W", hl.dsp.window.float({ action = "toggle" }))
hl.bind("CTRL + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind("CTRL + mouse:273", hl.dsp.window.resize(), { mouse = true })
hl.bind("CTRL + ALT + W", hl.dsp.send_shortcut({mods="CTRL", key="w"}))
hl.bind("SUPER + W", hl.dsp.window.float({ action = "toggle" }))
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
exec("SUPER + SHIFT + W", nivra .. "wallpapers")
exec("SUPER + grave", nivra .. "scratch")
exec("SUPER + Tab", nivra .. "windows")
exec("SUPER + H", nivra .. "hud")
exec("SUPER + CTRL + P", nivra .. "focus")
hl.window_rule({
    name = "nivra-drop", match = { class = "^nivra-drop$" },
    workspace = "special:nivra silent", float = true,
    size = "monitor_w*0.76 monitor_h*0.50", move = "monitor_w*0.12 76",
})
hl.animation({ leaf = "specialWorkspace", enabled = true, speed = 2.0, bezier = "nivra", style = "slidevert" })
exec("SUPER + Space", nivra .. "dashboard")
exec("SUPER + M", nivra .. "media")
exec("SUPER + T", nivra .. "terminal")
exec("SUPER + ALT + T", nivra .. "scratch")
exec("SUPER + slash", nivra .. "keys")
exec("SUPER + SHIFT + K", nivra .. "calc")
exec("CTRL + SHIFT + Escape", nivra .. "performance")
exec("CTRL + ALT + Delete", nivra .. "power")
exec("SUPER + Delete", nivra .. "power")
exec("SUPER + B", "xdg-open https://duckduckgo.com")
exec("SUPER + C", "kitty nano")
exec("F10", nivra .. "mute")
exec("F11", nivra .. "quieter")
exec("F12", nivra .. "louder")
exec("SUPER + SHIFT + P", "hyprpicker -a")
hl.bind("ALT + F4", hl.dsp.window.close())
hl.bind("ALT + Tab", hl.dsp.window.cycle_next())
hl.bind("ALT + SHIFT + Tab", hl.dsp.window.cycle_next({next=false}))
hl.bind("SUPER + J", hl.dsp.layout("togglesplit"))
hl.bind("ALT + P", hl.dsp.window.pseudo())
hl.bind("SUPER + S", hl.dsp.workspace.toggle_special("stash"))
hl.bind("SUPER + SHIFT + S", hl.dsp.window.move({workspace="special:stash"}))
hl.bind("SUPER + SHIFT + left", hl.dsp.window.resize({x=-30,y=0,relative=true}))
hl.bind("SUPER + CTRL + SHIFT + left", hl.dsp.window.move({direction="left"}))
hl.bind("SUPER + SHIFT + right", hl.dsp.window.resize({x=30,y=0,relative=true}))
hl.bind("SUPER + CTRL + SHIFT + right", hl.dsp.window.move({direction="right"}))
hl.bind("SUPER + SHIFT + up", hl.dsp.window.resize({x=0,y=-30,relative=true}))
hl.bind("SUPER + CTRL + SHIFT + up", hl.dsp.window.move({direction="up"}))
hl.bind("SUPER + SHIFT + down", hl.dsp.window.resize({x=0,y=30,relative=true}))
hl.bind("SUPER + CTRL + SHIFT + down", hl.dsp.window.move({direction="down"}))
hl.bind("SUPER + CTRL + left", hl.dsp.focus({workspace="e-1"}))
hl.bind("SUPER + CTRL + right", hl.dsp.focus({workspace="e+1"}))
hl.bind("SUPER + mouse_down", hl.dsp.focus({workspace="e+1"}))
hl.bind("SUPER + mouse_up", hl.dsp.focus({workspace="e-1"}))
hl.bind("SUPER + CTRL + down", hl.dsp.focus({workspace="empty"}))

exec("SUPER + I", nivra .. "settings")
hl.bind("SUPER + ALT + F", hl.dsp.window.fullscreen({ mode = "maximized", action = "toggle" }))
hl.bind("SUPER + ALT + P", hl.dsp.window.pin())
hl.window_rule({name="nivra-tools",match={class="^(org.pulseaudio.pavucontrol|pavucontrol|blueman-manager|networkmanager_dmenu|wdisplays)$"},float=true,center=true})
hl.window_rule({name="nivra-file-dialogs",match={title="^(Open File|Save As|Open Folder|Открыть файл|Сохранить как|Выберите папку)$"},float=true,center=true})
require("nivra_desktop")

-- Nivra game mode
hl.define_submap("nivra-game", function()
    hl.bind("SUPER + G", hl.dsp.submap("reset"))
    hl.bind("SUPER + F", hl.dsp.window.fullscreen({ mode = "fullscreen", action = "toggle" }))
    hl.bind("ALT + Tab", hl.dsp.window.cycle_next())
end)
hl.bind("SUPER + G", hl.dsp.submap("nivra-game"))
-- End Nivra game mode

hl.window_rule({name="nivra-mixer-floating",match={title="^Nivra · Микшер$"},float=true,center=true})
