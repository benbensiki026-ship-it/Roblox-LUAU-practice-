-- Example 1: Basic Variables and Arithmetic
-- Save as: examples/basics.lua

print("=== Luau Basics ===")

-- Variables
local name = "Luau"
local version = 1.0
local is_awesome = true

print("Language: " .. name)
print("Version: " .. version)

-- Arithmetic Operations
local a = 10
local b = 3

print("Addition: " .. a + b)
print("Subtraction: " .. a - b)
print("Multiplication: " .. a * b)
print("Division: " .. a / b)
print("Modulo: " .. a % b)
print("Power: " .. a ^ 2)

-- Comparisons
if a > b then
    print("a is greater than b")
end

-- Logical Operations
if is_awesome and version >= 1.0 then
    print("Luau is awesome!")
end
