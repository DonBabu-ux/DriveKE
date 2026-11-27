# Screen 01 — Boot / Initialization

Screen status: **source implemented; Unity Editor verification pending** (Unity is not installed in this environment).

## 1. Layout

Landscape, full-screen dark canvas. Top-centre logo lockup. Centre-lower progress panel. Bottom-left live profile/vehicle readout. Bottom-right status line. Safe-area fitted root. No oversized buttons.

## 2. Background environment

Charcoal `#0B0E11` field with layered flat rectangles, not a baked screenshot. A thin electric-blue horizontal rule and an orange progress sweep provide the DRIVE KE identity.

## 3. 3D objects

None on this screen by design. The boot scene creates the main Camera and AudioListener at runtime so later 3D scenes inherit clean services. No fake 3D imagery is used.

## 4. UI components

- `DRIVE KE` wordmark.
- `THE EAST AFRICAN DRIVING EXPERIENCE` subtitle.
- Progress track, animated fill, percentage label.
- Step status text driven by the boot sequence.
- Live profile readout: username, level, cash, owned vehicle count, selected vehicle.
- Retry-transition button shown only if the target scene is not yet available.

## 5. Colours and materials

- Charcoal `#0B0E11`, panel `#151A20`, white `#F5F7FA`.
- Orange `#FF6B18` for progress and primary accents.
- Electric blue `#22C1F2` for rules and secondary accents.
- Muted `#8A94A6` for supporting text.
- Flat UI materials, no gradients, no glow abuse.

## 6. Animations

Logo fade/scale-in, accent rule reveal, progress fill interpolation, animated orange sweep, status text cross-fade. All animations are real-time and terminate on completion.

## 7. Interactions

No decorative menu buttons. The only button is functional: it retries the main-menu scene transition. Boot progress is driven by actual service initialization results, not a timer-only fake bar.

## 8. Relationship with underlying game systems

Boot constructs and registers `SaveSystem`, `PlayerProfileManager`, `VehicleManager`, `SettingsManager`, `AudioManager`, `PerformanceManager`, `GameManager` and `SceneManagerController`. It validates save integrity, loads owned vehicles, restores settings, applies an economy-safe starter vehicle grant, initializes audio channels, and requests the Main Menu scene. All displayed values are read from the live data models.
