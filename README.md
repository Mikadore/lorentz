# Lorentz

Small Rust/Raylib/Raygui 3D simulation workbench scaffold.

## Native Build Dependencies

The `raylib` crate builds bundled Raylib on Linux. Its default desktop backend
uses GLFW with X11, so a fresh machine needs the X11/OpenGL development
packages installed before `cargo run` can compile `raylib-sys`.

On Fedora:

```bash
sudo dnf install cmake clang libX11-devel libXcursor-devel libXi-devel libXinerama-devel libXrandr-devel libXext-devel mesa-libGL-devel
```

On Debian or Ubuntu:

```bash
sudo apt install cmake clang libx11-dev libxcursor-dev libxi-dev libxinerama-dev libxrandr-dev libxext-dev libgl1-mesa-dev
```

Then run:

```bash
cargo run
```
