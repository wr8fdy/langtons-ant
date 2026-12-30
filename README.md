### Langton's Ant with Rust and Bevy

Welcome to the [Langton's Ant](https://en.wikipedia.org/wiki/Langton%27s_ant) implementation using Rust and [Bevy](https://bevyengine.org)! This project demonstrates Langton's Ant, a classic algorithmic system that exhibits complex emergent behavior from simple rules. The project leverages the Bevy game engine to visualize the ant's movement on a grid.

## Getting Started

To get started with the project, you'll need to have Rust and Cargo installed on your machine. If you haven't installed Rust yet, you can get it from [the official Rust website](https://www.rust-lang.org/).

### Usage

```shell
cargo run
```

While developing, use `cargo run --features dev` to link Bevy dynamically and get faster rebuilds.

### Simulation speed in steps per second (60 is default, up to 10000)

```shell
cargo run -- --rate 1000
cargo run -- -r 1000
```

### Pattern support

A sequence of at least two `L` and `R` turns, one for each cell state.

```shell
cargo run -- --pattern RRLLLRLLLRRR
cargo run -- -p RRLLLRLLLRRR
```

### Running in a browser

Needs the wasm target and [Trunk](https://trunkrs.dev):

```shell
rustup target add wasm32-unknown-unknown
trunk serve --release --open
```

Options go in the URL: `http://localhost:8080/?rate=1000&pattern=RRLLLRLLLRRR`

`trunk build --release` puts a static site in `dist/`.

### Controls

Use `space` - pause/unpause iteration

## License

This project is licensed under the MIT License - see the LICENSE file for details.
