# How to reproduce

First,
```
cd driver/
cargo flux # this should show a `UnresolvedTraitMethod` error (which is good!)
```

Then, go into `./iface/Cargo.toml` and comment out lines 8-10.
```
cd driver/
cargo flux # ICE!
```
