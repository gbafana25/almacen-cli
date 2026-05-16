# almacen-cli

- write `core` crate that ties together all other crates
- in main, move db save functions into their own scope (curly braces) to avoid clone
    - similar to db write transactions
- Rust project structure: https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html
