## Introduction

Welcome to the repository of my upcoming game. This game is a top-down 2D multiplayer arena brawler set in a destructible arena. Players will engage in fast-paced combat, wielding a variety of weapons and spells.

## Run

```sh
cargo run -p client
```

From inside tmux on macOS the window opens but gets no keyboard input. Launch it through `open` instead:

```sh
cargo build -p client && open --env BEVY_ASSET_ROOT=$PWD/client ./target/debug/client
```

Move with the arrow keys or WASD, reverse the sword's rotation with Space, go back to the menu with Esc, show or hide the hitboxes with F1.
