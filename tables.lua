-- Example 3: Tables and Data Structures
-- Save as: examples/tables.lua

print("=== Tables ===")

-- Basic Table
local config = {
    name = "Game",
    version = 1.0,
    debug = true
}

print("Game Name: " .. config.name)
print("Version: " .. config["version"])

-- Array-like Table
local numbers = {1, 2, 3, 4, 5}
print("First number: " .. numbers[1])
print("Last number: " .. numbers[5])

-- Mixed Table
local player = {
    name = "Hero",
    level = 10,
    position = {x = 100, y = 50, z = 0},
    items = {"sword", "shield", "potion"}
}

print("Player: " .. player.name)
print("Level: " .. player.level)
print("X Position: " .. player.position.x)
print("First item: " .. player.items[1])

-- Table Iteration
local colors = {red = "#FF0000", green = "#00FF00", blue = "#0000FF"}

for color_name, color_code in pairs(colors) do
    -- Note: pairs() not implemented, use for loop instead
end

-- Manual iteration with for loop
local rgb = {255, 128, 64}
for i = 1, 3 do
    print("RGB[" .. i .. "] = " .. rgb[i])
end

-- Table Construction with Keys
local settings = {
    width = 800,
    height = 600,
    resolution = "1080p"
}

-- Dynamic Table Access
local key = "width"
print("Width setting: " .. settings[key])

-- Nested Tables
local world = {
    name = "MyWorld",
    regions = {
        forest = {enemies = 5, loot = 10},
        cave = {enemies = 15, loot = 30},
        castle = {enemies = 20, loot = 50}
    }
}

print("Forest enemies: " .. world.regions.forest.enemies)

-- Table as Accumulator
local scores = {10, 20, 30, 40, 50}
local total = 0
for i = 1, 5 do
    total = total + scores[i]
end
print("Total score: " .. total)
