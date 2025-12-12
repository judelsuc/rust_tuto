# Control Flow

In this chapter, you'll learn how to control the flow of your Rust programs using conditionals and loops.

## if/else Statements
- Use `if`, `else if`, and `else` to make decisions in your code.
- Example:
  ```rust
  let number = 7;
  if number < 5 {
      println!("less than five");
  } else {
      println!("five or more");
  }
  ```


## match Expressions
`match` is a powerful control flow operator, similar to `switch` in C, but much more powerful.

### Why is `match` more powerful than `switch`?
- `match` can match on any type, not just integers or enums (e.g., strings, tuples, custom types).
- Patterns can include ranges, multiple values, destructuring, and guards (extra conditions).
- All possible cases must be covered (exhaustiveness checking), making code safer.
- No implicit fall-through between cases (each arm is independent).

**Example:**
```rust
let n = 2;
match n {
    1 => println!("one"),
    2 | 3 => println!("two or three"),
    _ => println!("something else"),
}
```


## Loops
Rust has three kinds of loops: `loop`, `while`, and `for`.

### Is `loop` safe? What if there is no exit condition?
- The `loop` keyword creates an infinite loop unless you explicitly break out of it with a `break` statement.
- If you forget to add an exit condition, your program will run forever (infinite loop), which can cause it to hang or consume resources.
- Rust does not prevent infinite loops, but the compiler will warn you if code after a `loop` is unreachable.
- Always make sure to include a clear exit condition (e.g., `if ... { break; }`) when using `loop`.
- For most cases, prefer `while` or `for` loops, which have built-in exit conditions and are less error-prone.

**Examples:**
```rust
// loop
let mut count = 0;
loop {
    if count == 3 {
        break;
    }
    println!("count = {}", count);
    count += 1;
}

// while
let mut n = 3;
while n != 0 {
    println!("{}!", n);
    n -= 1;
}

// for
for i in 1..4 {
    println!("i = {}", i);
}
```

---

**Next:** Functions and modules in Rust.