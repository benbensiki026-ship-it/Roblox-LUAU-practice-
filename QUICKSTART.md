# Quick Start Guide 🚀

## Installation & Setup

### 1. Clone the Repository
```bash
git clone https://github.com/yourusername/roblox-luau-practice.git
cd roblox-luau-practice
```

### 2. Build the Project
```bash
cargo build --release
```

### 3. Run the Interpreter
```bash
cargo run --release
```

## First Steps

### Try the REPL
```
luau> local x = 10
luau> local y = 20
luau> print(x + y)
30
```

### Run Examples
Copy any example from the `examples/` folder and paste it into the REPL:

```bash
# View available examples
ls examples/

# Examples included:
# - basics.lua: Variables and arithmetic
# - functions.lua: Functions and recursion
# - tables.lua: Data structures
# - game_example.lua: Complete RPG example
```

## Project Structure

```
roblox-luau-practice/
├── src/
│   └── main.rs              # Main interpreter (5000+ lines)
├── examples/
│   ├── basics.lua
│   ├── functions.lua
│   ├── tables.lua
│   └── game_example.lua
├── Cargo.toml               # Project manifest
├── README.md                # Full documentation
├── LICENSE                  # MIT License
└── .gitignore              # Git ignore rules
```

## What's Included

### Complete Luau Implementation ✨
- **Lexer**: Tokenizes source code
- **Parser**: Builds Abstract Syntax Tree
- **Interpreter**: Executes Luau code
- **REPL**: Interactive command-line

### Language Features 🎯
- Variables (local and global)
- Functions (first-class, with closures)
- Tables (arrays and dictionaries)
- Control flow (if/else, loops, break)
- All operators (arithmetic, logical, comparison, string)
- Comments support

### 4 Complete Examples 📚
1. **basics.lua** - Learn core Luau concepts
2. **functions.lua** - Function definition and recursion
3. **tables.lua** - Table manipulation and nesting
4. **game_example.lua** - Full RPG battle system (200+ lines)

## Common Commands in REPL

```lua
-- Variables
local name = "Luau"
local age = 1

-- Functions
function add(a, b)
    return a + b
end

-- Tables
local player = {name = "Hero", level = 5}

-- Control Flow
if age > 0 then
    print("Luau is alive!")
end

-- Loops
for i = 1, 5 do
    print(i)
end

-- Special Commands
help    -- Show help
clear   -- Clear screen
exit    -- Exit REPL
```

## Troubleshooting

### Build fails
- Ensure Rust 1.70+ is installed: `rustc --version`
- Try: `cargo clean && cargo build --release`

### REPL not responding
- Type `exit` to quit
- Press Ctrl+C as a last resort

### Errors in code
- Check syntax carefully (Luau is whitespace-insensitive)
- Review examples for correct syntax
- Read error messages for hints

## Next Steps

1. **Learn Luau Basics**
   - Start with `examples/basics.lua`
   - Practice in the REPL

2. **Build Something**
   - Try modifying the game example
   - Create your own scripts

3. **Understand the Implementation**
   - Read through `src/main.rs`
   - Understand lexer → parser → interpreter flow

4. **Contribute**
   - Add new built-in functions
   - Improve error messages
   - Optimize performance

## Resources

- **Full README**: See [README.md](README.md)
- **Roblox Luau Docs**: https://roblox.github.io/luau/
- **Lua Reference**: https://www.lua.org/manual/5.1/

## Tips for Success

1. **Start Small**: Test simple expressions first
2. **Use Comments**: Document your code with `--`
3. **Check Examples**: Look at game_example.lua for patterns
4. **Read Errors**: They tell you what went wrong
5. **Practice**: The best way to learn is by doing

---

Happy coding! 🎮✨

For more help, type `help` in the REPL or check the full [README.md](README.md)
