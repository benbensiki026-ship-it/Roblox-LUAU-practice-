-- Example 4: Complete Game Example
-- Save as: examples/game_example.lua
-- A simple text-based RPG battle system

print("╔═════════════════════════════════════════╗")
print("║     Luau Text RPG Battle System         ║")
print("╚═════════════════════════════════════════╝")
print()

-- Character Creation Function
function createCharacter(name, class, hp, attack, defense)
    return {
        name = name,
        class = class,
        maxHp = hp,
        currentHp = hp,
        attack = attack,
        defense = defense,
        level = 1,
        exp = 0
    }
end

-- Display Character Status
function displayCharacter(char)
    print(char.name .. " the " .. char.class)
    print("  HP: " .. char.currentHp .. "/" .. char.maxHp)
    print("  ATK: " .. char.attack)
    print("  DEF: " .. char.defense)
    print("  LVL: " .. char.level)
    print("  EXP: " .. char.exp)
end

-- Calculate Damage
function calculateDamage(attacker, defender)
    local baseDamage = attacker.attack
    local reduction = defender.defense / 2
    local damage = baseDamage - reduction
    if damage < 1 then
        damage = 1
    end
    return damage
end

-- Level Up Logic
function levelUp(char)
    char.level = char.level + 1
    char.maxHp = char.maxHp + 10
    char.currentHp = char.maxHp
    char.attack = char.attack + 2
    char.defense = char.defense + 1
    char.exp = 0
end

-- Battle Simulation
function battle(player, enemy, rounds)
    print("╔═════════════════════════════════════════╗")
    print("║          BATTLE START!                  ║")
    print("╚═════════════════════════════════════════╝")
    print()
    
    for round = 1, rounds do
        print("--- Round " .. round .. " ---")
        
        -- Player attacks
        local playerDamage = calculateDamage(player, enemy)
        enemy.currentHp = enemy.currentHp - playerDamage
        print(player.name .. " deals " .. playerDamage .. " damage!")
        
        if enemy.currentHp <= 0 then
            print()
            print("🎉 Victory! " .. player.name .. " defeated " .. enemy.name .. "!")
            player.exp = player.exp + 50
            if player.exp >= 100 then
                levelUp(player)
                print("✨ " .. player.name .. " leveled up!")
            end
            break
        end
        
        print(enemy.name .. " HP: " .. enemy.currentHp)
        print()
        
        -- Enemy attacks
        local enemyDamage = calculateDamage(enemy, player)
        player.currentHp = player.currentHp - enemyDamage
        print(enemy.name .. " deals " .. enemyDamage .. " damage!")
        
        if player.currentHp <= 0 then
            print()
            print("💀 Defeat! " .. player.name .. " was defeated by " .. enemy.name .. "!")
            break
        end
        
        print(player.name .. " HP: " .. player.currentHp)
        print()
    end
end

-- Create Characters
local hero = createCharacter("Arthas", "Warrior", 100, 20, 10)
local goblin = createCharacter("Goblin", "Minion", 30, 8, 2)
local orc = createCharacter("Orc", "Warrior", 60, 15, 8)

-- Display Initial Stats
print("=== Player Character ===")
displayCharacter(hero)
print()

print("=== Enemy: Goblin ===")
displayCharacter(goblin)
print()

-- Fight Goblin
battle(hero, goblin, 10)
print()

-- Display Updated Stats
print("=== After Battle ===")
displayCharacter(hero)
print()

-- Second Battle
print("=== Enemy: Orc ===")
displayCharacter(orc)
print()

battle(hero, orc, 10)
print()

-- Final Stats
print("=== Final Stats ===")
displayCharacter(hero)
