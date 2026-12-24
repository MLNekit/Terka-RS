# ADR-0007: Rendering and audio on the Rust ecosystem

- Status: accepted for the prototype (M5), the audio part is still open
- Date: 2026-12-20

## Context

We need fast 2D rendering with sprite batching, lighting, and shaders, as well as audio with
music and effects from XACT banks.

## Decision

- Rendering: `wgpu` 31 (Vulkan/DX12/Metal, a modern API) + our own batches and
  WGSL shaders.
- Window/input: `winit` 0.30 (stable branch), `pollster` for synchronous
  GPU initialization, `bytemuck` for vertex data.
- First vertical slice: textured quads of tiles and walls with an orthographic
  camera; atlas batching and lighting are added in `terraria-render`
  as the next step.
- Audio: `cpal` for output; our own mixing (or `kira` for music) after parsing
  XACT banks.
- UI: our own immediate-mode layer or `egui` for menus/debugging.

## Verified

- `terraria-client --world <RustTest.wld> --install <game> --frames 2` creates
  a window, initializes the GPU, loads the world and atlases, draws 2 frames:
  `10 textures loaded, 0 missing, 10 draw calls`.

## Open questions

- Do we need `bevy` as an ECS foundation or our own minimal ECS?
- How to achieve pixel-perfect parity with the original's lighting?
- Audio: the exact XACT behavior (categories, variations, looping) before implementation.
