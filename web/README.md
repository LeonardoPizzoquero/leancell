# leancell in the browser

The page at [leancell.leonardopizzoquero.dev](https://leancell.leonardopizzoquero.dev). It runs the Rust library of this
repository, compiled to WebAssembly, in a worker. No file leaves the computer of the visitor.

```console
npm ci
npm run wasm    # compiles ./wasm into src/wasm; needs Rust
npm run dev
```

The quick mode is the default: the slower search saves about 3 points more and takes far longer on one thread. In both modes the
bytes are the same as those of the command.

Cloudflare builds and publishes the page on each push to `main`, with `npm run wasm && npm run build` in this folder. The visits
are counted with Google Analytics, on that address only.
