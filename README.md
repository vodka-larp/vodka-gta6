# gta-6-vodka

RTX preflight diagnostics and launcher configuration suite in **Rust** for **VODKA (`skuza-oss/vodka`)**—the high-performance `larp`-based Direct3D 12 compatibility fork featuring **VODKA Launcher (`vodka-launcher.exe`)**, **Direct3D 12 Agility SDK 1.620.2** checks, elevated NVIDIA shader cache sizing (reducing `0x887A0005` device resets), **DLSS Frame Generation / Reflex**, and native **DualSense** controller layouts.

> [!NOTE]
> Configuration and hardware preflight utilities only. Zero copyrighted game binaries, archives, caches, or console dumps are included.

<p align="center">
<img width="1280" height="859" alt="images1" src="https://github.com/user-attachments/assets/6c79463b-d203-4df9-b5e5-04d13286c5e5" />
<img width="1280" height="720" alt="images2" src="https://github.com/user-attachments/assets/7c16f8b9-62ad-4db9-8370-0109d7179c64" />

## RTX Preflight & Shader-Heap Stability Checks

- **Hardware Gate (`src/rtx_preflight.rs`)** — verifies NVIDIA GeForce RTX SM 6.6 / Resource Binding Tier 3 readiness, AVX2 CPU support, custom 32GB pagefile headroom, elevated driver shader-heap cap, and Hardware-Accelerated GPU Scheduling (`HAGS`) for DLSS Frame Generation.
- **Runtime Profile (`configs/vodka_rtx.toml`)** — pins Agility SDK `1.620.2`, NVIDIA Streamline / Reflex low-latency toggles, and DualSense trigger mappings.
<img width="1280" height="719" alt="images3" src="https://github.com/user-attachments/assets/e664653a-4c7c-4ca0-9323-2026190e1520" />

```bash
cargo run -- --vram-gb 12 --pagefile-gb 32 --hags --agility 1.620.2
```

<p align="center">
<img width="1280" height="712" alt="images4" src="https://github.com/user-attachments/assets/bb882795-a54e-467e-b51c-e92fe478db3c" />


## VRAM Pool Telemetry & Frame-Pacing Presets

Live HUD readouts break down `streamed textures`, `geometry pieces`, `ray tracing`, and `alias pool` budgets so 8GB–12GB RTX cards stay under eviction thresholds during open-world traversal.

<p align="center">
<img width="1280" height="719" alt="images5" src="https://github.com/user-attachments/assets/62ff86a3-d1a5-43f0-acb4-85d57630d4ba" />
