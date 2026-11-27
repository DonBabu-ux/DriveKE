# Screen 03 — City Gameplay

Screen status: **specified and source skeleton ready; Unity Editor play-test pending**.

## 1. Layout

Landscape 16:9 full-screen canvas. Split into three logical zones:
- **Top third**: HUD overlay (speedometer, RPM, gear, fuel, health, mini-map, mission objective, cash/XP).
- **Middle‑lower third**: 3D driving world (road network, city surroundings, traffic, environment). Player vehicle lower‑middle area.
- **Bottom third**: Touch control overlay (steering wheel left, accelerator/bottom‑right brake, gear controls, indicator buttons, camera switch, horn, headlight switch).

Safe‑area margins respected on all Android screen sizes.

## 2. Background environment

A realistic East African city environment:
- Grid of streets occupying most of the view, driving on the LEFT.
- Road surface with high‑quality textures, road markings, sidewalks.
- Distant city skyline, residential estates, commercial areas, markets, bus stops, traffic lights, roundabouts, bridges, highways.
- Level of Detail (LOD) and occlusion culling used to keep performance on low‑end Android devices.
- Dynamic lighting: sun/sky, daylight/night cycle, headlights, brake lights, indicator animations.
- Wet road surface and puddles when it is raining.

No flat 2D backgrounds; everything is actual 3D geometry that the player can drive through.

## 3. 3D objects

- **Player vehicle**: instantiated from the currently selected vehicle spec (MAMBA 100 by default). Includes Rigidbody, four WheelColliders, suspension, steering, transmission, engine sound, particle systems (tire smoke, dust), and damage/fuel state.
- **Road network**: prefabricated road segments (straight, curve, intersection, roundabout, T‑junction) laid out using a simple waypoint graph or spline system. All roads use left‑hand traffic.
- **AI traffic vehicles**: pooled pool of vehicle prefabs (matatus, bodabodas, tuk‑uks, taxis, buses, trucks, private cars). Each follows a lane‑based AI script, maintains safe distance, stops at red lights, reacts to green lights, navigates roundabouts, changes lanes when appropriate.
- **Dynamic objects**: traffic lights (state changes), moving pedestrian groups, moving vendors, dynamic road signs, falling debris (optional).
- **Environment props**: trees, fences, streetlights, billboards, market stalls, parked vehicles, cones (for driving school), barrels, signage.
- **HUD elements**: canvas‑space UI, rendered on top of 3D view, scaled with safe‑area and resolution.

All 3D objects use PBR materials, optimized mesh counts, and appropriate colliders. Vehicle models have separate wheel meshes and pivots.

## 4. UI components

### 4.1. Top‑Left cluster
- **Driver level** (e.g., "L3 PROFESSIONAL").
- **XP progress bar** with numeric XP (e.g., "1,240/3,600").
- **Current mission** label (e.g., "Parking Test").

### 4.2. Top‑Center
- **Speedometer** circular or analog gauge, shows current speed in km/h.
- **RPM gauge** (optional bar).
- **Gear indicator** (P/R/N/D or 1‑6).
- **Vehicle condition** icon bar (0‑100% health).

### 4.3. Top‑Right
- **Money** display: "KSh 12,340".
- **Mission timer** (if mission has timer), shows time remaining mm:ss.
- **Mini‑map** top‑right corner, shows player position, road ahead, upcoming junctions, AI vehicles (simplified).
- **Pause button** (top‑right corner).

### 4.4. Bottom‑Left
- **Steering wheel** graphic (touch‑drag or tilt‑steering toggle).
- **Left indicator** toggle (button with arrow).
- **Right indicator** toggle.
- **Hazard lights** button (optional).

### 4.5. Bottom‑Right
- **Accelerator** pedal button (press/hold).
- **Brake** pedal button.
- **Handbrake** toggle (if supported).
- **Gear controls** (up/down buttons or automatic shift display).
- **Camera switch** button (cycles through 5 camera modes).
- **Horn** button (press to honk).

### 4.6. Pause overlay (when paused)
- Semi‑transparent dark overlay.
- Buttons: Resume, Restart Mission, Settings, Main Menu.
- Mission timer frozen.

All UI elements use the DRIVE KE `UiTheme` (charcoal `#0B0E11`, panel `#151A20`, orange `#FF6B18`, electric‑blue `#22C1F2`, muted `#8A94A6`). Font: LiberationSans SDF (or similar). UI scales with Canvas Scaler (Scale With Screen Size, match width or height 0.55). SafeAreaFitter ensures no clipping.

## 5. Colours and materials

- **Background road**: dark asphalt gray `#2C3E50` with subtle wear texture.
- **Road markings**: white `#FFFFFF`, yellow `#FFDA44`.
- **Traffic lights**: standard red `#E5484D`, yellow `#FFC107`, green `#27AE60`.
- **Vehicle paint**: per‑vehicle color from spec, clear coat shader.
- **UI panels**: `#151A20` with 4 % alpha lift.
- **Accent/orange**: `#FF6B18` for primary buttons, active elements.
- **Blue accent**: `#22C1F2` for secondary highlights.
- **Text**: white `#F5F7FA` primary, muted `#8A94A6` secondary.
- **Danger/violation**: `#E5484D` for warning indicators.

All materials are Physically Based (URP Lit/Unlit), no excessive gradients, no glowing borders unless intentionally used for indicators.

## 6. Animations

- **Vehicle idle**: subtle engine pulsing light, gentle tire rotation, exhaust particle loop.
- **Speedometer needle**: rotates with speed, eased interpolation.
- **RPM bar**: fills proportionally to engine RPM.
- **Gear indicator**: transitions with gear change animation.
- **Fuel gauge**: decreases smoothly over time/distance.
- **Health bar**: flashes red on damage, settles at new level.
- **Mini‑map**: player dot moves, road lines update.
- **HUD elements**: fade‑in/out on scene transition, subtle pulse on active indicator (left/right turn).
- **Weather effects**: rain droplets animation on screen, puddle splashes, tire smoke particles.
- **Camera transitions**: smooth lerp/fov change when switching camera modes.

All animations use `Mathf.Lerp` or DOTween‑style coroutines, frame‑rate independent via `unscaledDeltaTime` where appropriate.

## 7. Interactions

### 7.1. Touch / tilt controls
- **Steering**: touch‑drag on steering wheel graphic, or device tilt (optional, toggleable in Settings).
- **Accelerator**: press‑and‑hold button increases engine torque.
- **Brake**: press button reduces torque, activates brake lights.
- **Indicators**: tap left or right button toggles indicator on/off; auto‑cancel after a turn.
- **Handbrake**: double‑tap or hold for drift/parking.
- **Gear up/down**: press buttons to shift (if manual transmission enabled).
- **Camera switch**: tap button cycles through 5 modes (third‑person chase → close chase → front → cockpit → first‑person driver).
- **Horn**: tap button plays horn sound.
- **Pause**: tap pause button pauses simulation, shows pause menu.

### 7.2. AI traffic interactions
- Vehicles keep left, stay in lane, maintain headway.
- Player collision with AI vehicle triggers damage/fuel consumption.
- Player running red light triggers violation penalty, possible police stop (optional).

### 7.3. Mission objectives (real‑time tracking)
- Objectives shown in HUD top‑left ("Park inside marked space", "Pick up passenger at X", "Del package before timer").
- Progress filled proportionally (e.g., distance to park, time remaining).
- Failure conditions: too many collisions, running red lights, time out, vehicle flipped.
- Success: objectives met, mission complete screen appears.

### 7.4. Settings persistence
- Control mapping (touch/tilt), audio volumes, graphics quality, traffic density, weather toggle, camera inertia, safe‑area calibration.

## 8. Relationship with underlying game systems

- **VehiclePhysicsController**: provides current speed, RPM, gear, throttle/brake inputs, fuel consumption rate, damage state, engine sound pitch. HUD reads live values from this controller each frame.
- **TrafficAIController**: manages spawning, despooling, lane following, traffic light obedience, lane changing, safe distance. Provides list of nearby AI vehicles for collision checks.
- **MissionManager**: tracks mission objectives (distance to parking spot, passenger on board, delivery timer), evaluates failure/success, raises events `MissionCompleted`, `MissionFailed`. HUD mission label updates via this event.
- **CameraController**: handles five camera modes, smooth transitions, speed‑dependent FOV, collision avoidance with world geometry. Receives input from `VehicleInputController`.
- **VehicleInputController**: maps touch/tilt inputs to steering angle, acceleration, brake, gear shift, handbrake. Sends `Steer`, `Accel`, `Brake`, `GearChange` events.
- **EconomyManager**: tracks cash (KSh), spends on repairs, fuel, upgrades. UI cash display reads from this manager.
- **ProgressionManager**: tracks XP, level, unlocks new vehicles/missions. XP gain from mission completion displayed in HUD.
- **SaveSystem**: persists player profile, vehicle ownership, mission progress, economy state between sessions.
- **AudioManager**: plays engine sounds, UI button clicks, horn, ambient city sound, weather effects (rain, wind). UI sound buttons control volume via this manager.
- **WeatherManager**: cycles weather (clear, cloudy, rain, fog), affects road friction, visual puddles, tire smoke, visibility. HUD weather icon updates.
- **All systems register with `GameEvents` bus** so UI can subscribe without tight coupling.

## Visual consistency

- One art direction: realistic charcoal/white/orange/blue palette.
- All vehicle models share common modular parts (bumpers, doors, wheels, lights) but with unique specifications.
- UI uses same theme across all screens (Boot, Main Menu, Gameplay, Garage, Dealership, etc.).
- No copyrighted branding; all fictional MAMBA/SAFARI/EXECUTIVE branding.

## Performance targets (Android)

- **Target frame rate**: 30 fps minimum on low‑end, 60 fps on high‑end.
- **Poly budget**: < 15k tris per vehicle, < 30k tris for road segment batch.
- **Texture size**: max 1024 × 1024, compressed (ETC2/ASTC).
- **Draw calls**: < 50 per frame (batched meshes, instance rendering).
- **Particle count**: ≤ 20 active particle systems.
- **AI vehicles**: pool of 12‑20 vehicles, despawning far behind player.

## Next steps (after this screen)

- Implement `CityEnvironmentSpawner` prefab system.
- Implement basic `TrafficAIController` waypoint following.
- Implement `VehiclePhysicsController` with WheelColliders.
- Implement HUD script reading live data.
- Implement `CameraController` with five modes.
- Connect mission objectives tracking.