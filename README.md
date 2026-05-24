# almacen-cli


- cli should allow "items" to be all kinds of data (passwords, files, etc.)
    - tui can handle only regular text credentials/secrets
- cache password on login
- add better formatted text output
- build more functionality into core utilities, keep operations dependant on certain data up to date
- see if clap arguments can be shared differently (pointer, Arc), use derive for subcommands
    - better organization of actions' dependant arguments
- secret should be shared manually (text/qr code) when setting up new device
- Rust project structure: https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html
