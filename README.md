# Nictus

> [!WARNING]
> Nictus is in early development. Features described in this README are planned and may
> not be implemented yet.

Nictus is a performance-focused clip recorder. It continuously records in the background
and saves a configurable length of footage when a trigger occurs, such as a kill in a game
or a hotkey press. Unlike other clip recorders, Nictus is designed to switch automatically
between capturing a game and the desktop.

Nictus is privacy-first without compromising on core functionality. An optional
self-hostable backend lets you store your clips and share them with friends,
without relying on third-party servers.

> [!NOTE]
> This is my second attempt at Nictus. I first started development in early 2026,
> but the project stalled because I lacked a solid understanding of concurrency
> and parallelism. I had underestimated its complexity.

## Why

I had a few reasons for building my own clip recorder:

- I wanted to understand how a clip recorder works under the hood.
- I wanted a real project to learn from, instead of only solving LeetCode problems.
- When I was in a call with friends but not in a game, I couldn't clip the moment.

I don't use AI-generated code. The point of this project is to understand how everything
works, not just to have it work.

The name comes from the Latin word _nictare_, meaning "to blink".

## Plans

Roughly in the order I plan to work on them:

- [ ] Tracing and debugging
- [ ] Video capture backends
  - [ ] DXGI
  - [ ] WGC
  - [ ] DLL hooking
- [ ] Video encoders
  - [ ] AMF
  - [ ] NVENC
  - [ ] QSV
  - [ ] Software encoder fallback
- [ ] Audio capture
  - [ ] System audio
  - [ ] Microphone
  - [ ] Custom audio sources
- [ ] Ring buffer and saving clips
- [ ] Triggers (hotkey, game events)
- [ ] Game detection and automatic source switching
- [ ] Config file with hot reload
- [ ] UI
- [ ] Self-hostable backend
- [ ] Support for other platforms
- [ ] ... other features

## Pipeline

A rough overview of the planned pipeline:

```rust
           game detection
         +--------+--------+
     in game           desktop
  WGC / DLL hook      WGC / DXGI
         +--------+--------+                    audio sources
                  |  frames                 system / mic / custom
                  v                                   |
            video encoder                             v
          AMF / NVENC / QSV                      audio encoder
                  |                                   |
                  +-----------------+-----------------+
                                    |  encoded packets
                                    v
        trigger  ------------> ring buffer
  hotkey / game event        last N seconds
                                    |
                                    |  copy on trigger
                                    v
                                  muxer
                                    |
                                    v
                                clip file
```

## Build from source

There's nothing to build yet, but once there is:

```bash
git clone https://github.com/pootato2758/nictus.git
cd nictus
cargo build --release
```

## Contributing

Contributions are welcome! There's no `CONTRIBUTING.md` yet, so for anything bigger
than a small fix, please open an issue first so we can talk about it.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE).
