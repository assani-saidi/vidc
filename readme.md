
# 🎬 vidc (Video Compressor CLI)

A lightweight cross-platform command-line tool built in Rust to validate and compress videos with zero manual setup. 

## ✨ Features

* **Instant Verification**: Leverages raw magic-byte sniffing to ensure files are structurally valid videos.
* **Auto-Dependency Management**: Automatically fetches and configures an isolated FFmpeg runtime engine on first launch.
* **Aggressive H.264 Compression**: Optimizes file streams to dramatically cut down layout byte size via tuned CRF parameters.
* **Safe CLI Boundary Matching**: Strict bounds checking prevents unexpected syntax panics.

---

## 🛠️ Usage

### Quick Start
To compress a video file directly, specify your asset using the `-s` or `--source` flags:
```bash
vidc -s path/to/my_heavy_video.mp4
```

### Help & Documentation
Access built-in structural documentation using the `-h` or `--help` flags:
```bash
vidc -h
```

---