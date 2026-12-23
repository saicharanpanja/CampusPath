A Rust student project developed for the *Softwareentwicklungspraktikum* at LMU Munich. It renders floor plans with plotted routes from entrances to individual rooms, supporting barrier-free pathfinding and multi-floor route highlighting. The interface is currently in German.
<br></br>
[Check out the live demo](https://campuspath.de)
<br></br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://github.com/user-attachments/assets/bf79b988-9b3b-420d-b2af-9d4c2c85132c">
  <img alt="How CampusPath works" src="https://github.com/user-attachments/assets/d8a2b099-44a8-488f-ad80-dde0dd42e79b" width="900">
</picture>
<br></br>

## Quick setup

### Option 1: Pre-built container (quickest)

Make sure Docker is installed and running — no Rust toolchain or local compile required:

```bash
docker run --rm -p 3000:3000 ghcr.io/saicharanpanja/campuspath:v0.1.0
```

Open `http://localhost:3000`.

--

### Option 2: Build container locally

Use this to test local changes inside Docker:

1. Clone the repository: `git clone https://github.com/saicharanpanja/CampusPath.git`
2. Move into the project root: `cd CampusPath`
3. Build the image: `docker build -t campuspath .`
4. Run the container: `docker run --rm -p 3000:3000 campuspath`

> **Note:** On Docker Desktop, allocate around 8 GiB of RAM before building from scratch—compiling `trunk` with LTO can trigger out-of-memory kills under a 2 GiB limit.

--

### Option 3: Local development (from source)

Before proceeding, make sure you have Rust (`rustup`) and `trunk` installed (`rust-toolchain.toml` handles the toolchain and target automatically).

1. Clone the repository: `git clone https://github.com/saicharanpanja/CampusPath.git`
2. Move into the project root: `cd CampusPath`
3. Start the backend server (defaults to `http://127.0.0.1:3000`):
   ```bash
   cargo run -p server
   ```
4. In a second terminal, start the frontend dev server:
   ```bash
   cd frontend
   trunk serve
   ```
5. Open the local URL printed by Trunk.

To bind the server to a different host or port, set `BIND_ADDR` (for example, `BIND_ADDR=0.0.0.0:3000`).

---