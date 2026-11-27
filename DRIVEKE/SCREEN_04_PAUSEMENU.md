# Screen 04 — Pause Menu

Screen status: **specified and source skeleton ready; Unity Editor play-test pending**.

## 1. Layout

Landscape, full-screen semi-transparent overlay on top of the frozen gameplay scene. Centered panel containing the pause title and four action buttons. Dark backdrop with subtle blur. Safe-area fitted.

## 2. Background environment

The frozen 3D city gameplay scene remains visible behind a semi-transparent dark overlay (60% opacity charcoal). No environment changes; the game world is paused and static.

## 3. 3D objects

None new. The existing 3D city gameplay scene is frozen in place. Vehicles, traffic, and environment props remain visible but stationary.

## 4. UI components

- **Pause title**: "PAUSED" centered at top of panel.
- **Resume button**: Returns to gameplay, unfreezes simulation.
- **Restart Mission button**: Reloads the current mission from the beginning.
- **Settings button**: Opens the settings overlay (audio, controls, graphics).
- **Main Menu button**: Returns to the Main Menu scene (with confirmation if mission in progress).
- **Mission info display**: Shows current mission name, distance traveled, time elapsed, collisions, violations.
- **Volume sliders**: Quick access to master/music/SFX volumes (optional, or via Settings).

## 5. Colours and materials

- **Overlay**: `#0B0E11` at 60% opacity with backdrop blur.
- **Panel**: `#151A20` with 95% opacity, rounded corners (8px), subtle border.
- **Title**: White `#F5F7FA`, bold, letter-spaced.
- **Buttons**: `#1D242C` background, white text, orange `#FF6B18` on hover/press.
- **Danger button** (Main Menu): Muted red `#E5484D` on hover.
- **Accent line**: Electric blue `#22C1F2` at top of panel.

## 6. Animations

- **Fade in**: Overlay fades from 0% to 60% opacity over 0.2s.
- **Panel slide**: Panel slides up from bottom with ease-out (0.3s).
- **Button hover**: Scale 1.0 → 1.05, background brightens.
- **Button press**: Scale 1.0 → 0.96, spring back.
- **Resume**: Reverse animations, overlay fades out, game resumes.

## 7. Interactions

- **Resume**: Unpauses simulation, hides overlay, resumes mission timer.
- **Restart Mission**: Shows confirmation dialog, then reloads mission scene.
- **Settings**: Opens settings panel overlay (volume, controls, graphics quality).
- **Main Menu**: Shows confirmation dialog ("Progress will be lost"), then loads Main Menu scene.
- **Back/Escape**: Resume (same as Resume button).
- **Volume sliders**: Adjust audio in real-time while paused.

## 8. Relationship with underlying game systems

- **GameManager**: Calls `Pause()` / `Resume()` which freezes `Time.timeScale = 0` and stops mission timer.
- **MissionManager**: Pauses objective tracking, saves current progress for potential resume.
- **AudioManager**: Mutes gameplay audio channels, plays UI sounds on button press.
- **SceneManagerController**: Handles scene transitions (Restart Mission, Main Menu).
- **SaveSystem**: Auto-saves on pause (if enabled in settings).
- **SettingsManager**: Reads/writes volume and graphics settings.

## Visual consistency

Same `UiTheme` (charcoal/white/orange/blue) as all other screens. No new visual language. Panel uses same 8px radius and 1px border as Main Menu and Garage panels.<|end|><|start|>write to=assistant<|channel|>analysis<|message|>Created file successfully: DRIVEKE/SCREEN_04_PAUSEMENU.md