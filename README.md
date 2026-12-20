# Lenniscript

An experimental, statically checked scripting language written in Rust that transpiles to JavaScript. Node.js executes the generated JavaScript; Lenniscript does not implement a separate VM.

## Getting started

Install Rust/Cargo and Node.js. From this repository:

```powershell
cargo build --bin ls-run
cargo run --bin ls-run -- examples/hello.ls
```

The runner reads an .ls file, parses it, checks the types, translates it and runs the JavaScript with Node. The AST and type-checker print diagnostics; the program output follows them. The runner creates a process-specific temporary JavaScript file in the working directory without overwriting existing files, and removes it after execution.

```typescript
fn add(a: num, b: num) -> num {
    return a + b;
}
const answer: num = add(19, 23);
console.log(answer);
```

Expected output: **42**. There is no mandatory Main function: code can execute at the top level.

## 1. Declarations and types

```typescript
let score: num = 10;
score += 5;
const title: string = "Example";
let active: bool = true;
let inferred = 7;
```

let creates a variable, const requires an initializer and cannot be reassigned. Type annotations begin with a colon; inferred types can be used without one. Semicolons end declarations/expressions.

| Syntax | Meaning |
| --- | --- |
| num | JavaScript number |
| bool | Boolean |
| string | Text |
| array<num>, array<string>, array<bool> | Typed arrays |
| string? (or num?, bool?) | Optional type allowing null |
| type Score = num; | Alias; no distinct JavaScript type |

[examples/types.ls](examples/types.ls) demonstrates an alias and a nullable string. It prints `12 Ada` then `null`.

## 2. Functions

```typescript
fn double(x: num) -> num {
    return x * 2;
}
fn announce(text: string) {
    console.log(text);
}
announce("Hello");
console.log(double(5));
```

Parameters use name: type; -> specifies the return type. Omit the arrow for a void function. Type annotations do not appear in the JavaScript output.

## 3. Conditionals and loops

```typescript
let total: num = 0;
for (0..5 as i) {
    total += i;
}
if (total == 10) {
    console.log("correct");
} else {
    console.log("unexpected");
}
```

The range is end-exclusive (0 through 4); the current parser expects numeric range endpoints. Other loop forms include `while (condition) { ... }`, `for (let i = 0; i < 5; ++i) { ... }` and `for (let key in object) { ... }`. The latter translates to JavaScript for-in (keys, not array values). break and continue end/skip an iteration.

Switch syntax is deliberately different from JavaScript:

```typescript
switch (total) {
    case 10 => { console.log("ten"); }
    default => { console.log("other"); }
}
```

Operators include arithmetic (+ - * / %), comparison (== != < <= > >=), logical (&& || !), assignment and compound assignment. See [parser.rs](src/parser.rs) for grammar details.

## 4. Arrays and objects

```typescript
let numbers: array<num> = [2, 4, 6];
console.log(numbers[1]);
let person = { name: "Ada" };
person.name = "Grace";
console.log(person.name);
```

Arrays use zero-based indexing. Object literals use property:value pairs; dot and bracket member access are supported. JavaScript APIs known to the checker are listed in [js_stdlib.rs](src/js_stdlib.rs), including console, Math and common array/string methods. This is a type model, not an independent standard library.

Run [examples/loops.ls](examples/loops.ls) to see a range loop and array access; output is 10 then 4. [examples/control.ls](examples/control.ls) demonstrates object access, while and switch; output is Grace then three.

## 5. Experimental syntax

The parser and emitter include async fn, await, and try/catch/finally:
```typescript
async fn work() {
    try {
        console.log("working");
    } catch {
        console.log("error");
    } finally {
        console.log("done");
    }
}
```
Async functions compile to JavaScript async functions and therefore return promises at runtime. The type checker is still experimental; do not assume complete Promise or generic support. This snippet is an illustration of the grammar, not a verified end-to-end example.

## 6. Compiler internals

| Module | Responsibility |
| --- | --- |
| [lexer.rs](src/lexer.rs) | Tokenization |
| [parser.rs](src/parser.rs) | Parse source into AST |
| [ast.rs](src/ast.rs) | Expression, statement and type definitions |
| [typechecker.rs](src/typechecker.rs) | Scopes, aliases, variable and expression checks |
| [compiler.rs](src/compiler.rs) | Generate JavaScript |
| [bin/ls_run.rs](src/bin/ls_run.rs) | CLI and execution with Node.js |

The separate `cargo run --bin lenniscript` runs the hard-coded developer demo in main.rs and writes output.js if compilation succeeds. It is not the file runner.

## Verification and limitations

The four linked .ls examples were executed successfully using the current runner, including type checking. Run them yourself:

```powershell
cargo check --bin ls-run
cargo run --bin ls-run -- examples/hello.ls
cargo run --bin ls-run -- examples/loops.ls
cargo run --bin ls-run -- examples/types.ls
cargo run --bin ls-run -- examples/control.ls
cargo test --test tutorial
```

Try changing a num initializer to a string: the checker should reject it. Parsing errors may panic rather than produce polished diagnostics. The other snippets describe the implemented grammar but have not all been run as standalone tests.
