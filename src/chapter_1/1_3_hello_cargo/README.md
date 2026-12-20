Let’s recap what we’ve learned so far about Cargo:

We can create a project using: 
```powershell
cargo new
```

We can build a project using:
```powershell
cargo build
```
We can build and run a project in one step using:
```powershell
cargo run
```

We can build a project without producing a binary to check for errors using:
```powershell
cargo check
```

Instead of saving the result of the build in the same directory as our code, Cargo stores it in the target/debug directory.