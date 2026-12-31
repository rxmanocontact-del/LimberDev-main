-- The gate's driver mod (docs/lua-modding.md, "The gate's driver mod"). Ships disabled: a run enables a copy of it.
-- It needs LIMBERDEV_GAME_ACTIONS=1 for the player's position. An optional gate.txt beside this file sets
-- `mode = idle` or `mode = roam` and any number of driver.lua's defaults (`give_up = 600`, ...), one a line.

local driver = require("driver")

local config = {}
local text = limberdev.read_file("gate.txt")
if text then
  for line in text:gmatch("[^\r\n]+") do
    local key, value = line:match("^%s*([%w_]+)%s*=%s*(.-)%s*$")
    if key == "mode" and (value == "idle" or value == "roam") then
      config.mode = value
    elseif key and type(driver.defaults[key]) == "number" and tonumber(value) then
      config[key] = tonumber(value)
    end
  end
end

local d = driver.new({
  time = limberdev.time,
  frame = limberdev.frame,
  position = limberdev.player_position,
  hold = limberdev.hold_keys,
  release = limberdev.release_keys,
  shot = limberdev.screenshot,
  log = limberdev.log,
}, config)
limberdev.log("GATE", "loaded", "mode=" .. d.cfg.mode)
limberdev.on("frame", function() d:step() end)
