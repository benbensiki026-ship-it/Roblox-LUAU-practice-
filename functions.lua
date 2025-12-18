-- Example 2: Functions and Closures
-- Save as: examples/functions.lua

print("=== Functions ===")

-- Basic Function
function add(a, b)
    return a + b
end

print("add(5, 3) = " .. add(5, 3))

-- Function with Multiple Returns
function divmod(a, b)
    return a / b, a % b
end

-- Function with Default Parameters (using conditionals)
function greet(name)
    if name == nil then
        name = "Guest"
    end
    return "Hello, " .. name .. "!"
end

print(greet("Alice"))
print(greet())

-- Function Expression (Lambda)
local multiply = function(x, y)
    return x * y
end

print("multiply(4, 5) = " .. multiply(4, 5))

-- Higher Order Functions
function apply(func, a, b)
    return func(a, b)
end

print("apply(add, 2, 3) = " .. apply(add, 2, 3))
print("apply(multiply, 2, 3) = " .. apply(multiply, 2, 3))

-- Recursion Example: Factorial
function factorial(n)
    if n <= 1 then
        return 1
    else
        return n * factorial(n - 1)
    end
end

print("factorial(5) = " .. factorial(5))

-- Fibonacci
function fib(n)
    if n <= 1 then
        return n
    end
    return fib(n - 1) + fib(n - 2)
end

print("fib(10) = " .. fib(10))
