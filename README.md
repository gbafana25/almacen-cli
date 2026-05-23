# almacen-cli

- add command line args for update commands
- a lot of functions are repeatedly called to load data into the app state on each run (device, vault data), automatically check if empty and fetch
    - could be useful for the tui
- implement clap for parsing command line arguments
    - should allow "items" to be all kinds of data (passwords, files, etc.)
    - tui can handle only regular text credentials/secrets
- cache password or prompt when needed (stdin)
- add better formatted text output
- secret should be shared manually (text/qr code) when setting up new device
- Rust project structure: https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html
