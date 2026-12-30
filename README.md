# Langton's Ant with Rust and Bevy

**[Run it in your browser](https://wr8fdy.github.io/langtons-ant/)**

[Langton's ant](https://en.wikipedia.org/wiki/Langton%27s_ant) walks on a grid of cells. On each step it turns left or right depending on the state of the cell it stands on, switches that cell to its next state, and moves forward one cell. With the classic two-state rule, it wanders chaotically for about 10,000 steps, then starts building an endless diagonal "highway".

This version is written in Rust with the [Bevy](https://bevyengine.org) game engine and runs on the desktop and in the browser.

## Controls

| Input | Action |
| --- | --- |
| `Space` | Pause or resume |
| Mouse drag, arrow keys or `WASD` | Move the camera |
| Mouse wheel | Zoom |

## Options

| Option | Command line | URL | Default |
| --- | --- | --- | --- |
| Steps per second, from 1 to 10000 | `--rate`, `-r` | `rate` | `60` |
| Turn for each cell state, at least two `L` or `R` | `--pattern`, `-p` | `pattern` | `RL` |

Some patterns to try in the browser:

- [`RL`](https://wr8fdy.github.io/langtons-ant/?rate=1000), the classic ant, sped up
- [`RLR`](https://wr8fdy.github.io/langtons-ant/?rate=1000&pattern=RLR)
- [`RRLLLRLLLRRR`](https://wr8fdy.github.io/langtons-ant/?rate=1000&pattern=RRLLLRLLLRRR)

## Running locally

You need [Rust](https://www.rust-lang.org/tools/install). On Linux, also install [Bevy's system dependencies](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md).

```shell
cargo run --release
cargo run --release -- --rate 1000 --pattern RRLLLRLLLRRR
```

While developing, use `cargo run --features dev` to link Bevy dynamically and get faster rebuilds.

### In a browser

You need the wasm target and [Trunk](https://trunkrs.dev):

```shell
rustup target add wasm32-unknown-unknown
trunk serve --release --open
```

Every push to `main` is deployed to GitHub Pages by [this workflow](.github/workflows/pages.yml).

## License

MIT, see [LICENSE](LICENSE).
