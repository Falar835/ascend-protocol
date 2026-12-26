# Ascend Protocol

A Minecraft mod about starting with nothing and working your way up. It is written in Rust for Horizon and tries to follow real life as closely as Minecraft allows: how heavy things are, where they form, and how they behave.

> **Early test version.** Many parts are missing, and worlds may break between versions. Do not use it in a world you care about.

## Why vanilla content is turned off

Vanilla crafting recipes, mobs and structures are off on purpose, and the Nether and the End are closed. Ascend Protocol is building its own from the ground up, and the vanilla versions would let you skip that. New ones are added step by step, so some things are simply missing for now.

## Controls

| Key | What it does |
|---|---|
| G | Open the menu |
| V | Place the held item on the ground |

## What you need

- Minecraft 26.4.1
- Horizon `nightly-2026-12-25-0342a42`. Other versions may not build

## Install

1. Zip everything in this repository, with `horizon-mod.toml` at the top level of the zip
2. Rename the zip to `ascend_protocol.hmod`
3. Put it in `%APPDATA%\horizon\horizon-native-mods`
4. Turn it on in the Mods page of the launcher
5. Build it with the Horizon launcher:

```
horizon-launcher native-build --instance horizon --version nightly-2026-12-25-0342a42 --trust-native-code
```

6. Start the game and create a new world

This is native code, so read it before you trust it, as with any mod.

## License

Free to use, change and share. **Not for sale.** Keep the license and the author's name with every copy.

The full text is in [LICENSE](LICENSE) (MIT with the Commons Clause). Because selling is not allowed, this is "source available" and not Open Source in the strict sense.

Made by film9746. Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
