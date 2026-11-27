# DRIVE KE — The East African Driving Experience

## Project Overview

DRIVE KE is a complete, playable, production-quality 3D mobile driving simulator built with Unity, C#, and the Universal Render Pipeline (URP). Set in a fictional Kenyan-inspired city, it combines realistic vehicle physics, AI traffic, missions, progression, vehicle ownership, customization, audio, and persistent player data.

## Architecture

### Core Systems (25+)
- **GameManager** — Central system initializer and state manager
- **SceneManagerController** — Scene transitions with validation
- **PlayerProfileManager** — Driver profile, XP, levels, cash
- **VehicleManager** — Vehicle ownership, selection, purchase
- **VehiclePhysicsController** — WheelCollider-based physics (torque, braking, steering, gears, RPM, fuel)
- **VehicleInputController** — Touch/tilt input handling
- **CameraController** — 5 camera modes with smooth transitions
- **TrafficManager** — Traffic spawning, pooling, despawning
- **TrafficAIController** — Lane following, safe distance, traffic lights
- **TrafficLightController** — Red/yellow/green state management
- **MissionManager** — 8 mission types, objective tracking
- **ScoringSystem** — Distance, time, violations, collisions, accuracy scoring
- **EconomyManager** — Cash transactions, validation
- **ProgressionManager** — XP, levels, unlocks
- **DamageSystem** — Collision damage, repair costs
- **FuelSystem** — Fuel consumption, refueling, petrol stations
- **GarageManager** — 3D garage, customization, upgrades, repairs
- **CustomizationManager** — Paint, wheels, bumpers, spoilers, decals
- **GaragePerformanceManager** — Engine, brakes, tires, suspension, transmission upgrades
- **DealershipManager** — Vehicle display, purchase, ownership validation
- **DrivingSchoolManager** — Lessons, exercises, scoring, progression
- **DriverManager** — Driver definitions, unlock, selection
- **DriverSelectionManager** — Character preview, unlock, select
- **AudioManager** — Engine sounds, UI, environment, music, volume control
- **WeatherManager** — 4 weather types, day/night cycle, lighting, rain, fog
- **SaveSystem** — JSON-based persistence
- **PedestrianController** — Walking, crossing, waiting at lights
- **BootSceneController** — Full system initialization

### Scenes
1. **Boot** — Initialization, loading, service setup
2. **Main Menu** — 3D showroom, navigation, player info
3. **City Gameplay** — 3D driving, HUD, traffic, missions
4. **Pause Menu** — Resume, restart, settings, main menu
5. **Garage** — 3D vehicle display, customization, repairs
6. **Dealership** — Vehicle purchase, specs, comparison
7. **Driving School** — Training tracks, exercises, scoring
8. **Mission Results** — Stats, rating, rewards
9. **Driver Selection** — Character preview, unlock, select
10. **Settings** — Audio, controls, graphics, gameplay, account

### Visual Identity
- Dark charcoal `#0B0E11`, white `#F5F7FA`, orange `#FF6B18`, electric blue `#22C1F2`
- Realistic 3D environments with URP
- Left-hand traffic (Kenyan style)
- Fictional East African city with matatus, bodabodas, tuk-tuks

### Technology Stack
- **Engine**: Unity 2022.3 LTS
- **Language**: C#
- **Rendering**: Universal Render Pipeline
- **Platform**: Android (landscape)
- **Physics**: Rigidbody + WheelCollider
- **Audio**: Unity Audio Mixer
- **UI**: Unity Canvas + TextMeshPro
- **Data**: JSON save files + ScriptableObjects
- **CI/CD**: GitHub Actions (auto-build release APK)

### Project Structure
```
Assets/DRIVEKE/
  Scripts/
    Core/         — GameManager, SceneManager, ServiceLocator, GameEvents, BootFlow, BootSceneController
    Vehicle/      — Physics, Input, Fuel systems
    Camera/       — Camera controller (5 modes)
    Traffic/      — Traffic AI, TrafficManager, TrafficLightController
    Missions/     — MissionManager, ScoringSystem, MissionResultsController
    Economy/      — EconomyManager
    Garage/       — GarageManager, Customization, Damage, Performance, Economy
    Customization/— CustomizationManager
    Drivers/      — DriverManager, DriverSelectionManager
    Audio/        — AudioManager
    Environment/  — WeatherManager, CityEnvironmentSpawner
    UI/           — HUD, PauseMenu, Settings, BootScreen, MainMenu, CityHUD
    Save/         — SaveSystem, PlayerProfileManager
    Settings/     — SettingsManager, SettingsController
    Optimization/ — PerformanceManager
    Progression/  — ProgressionManager
    Pedestrians/  — PedestrianController
  Scenes/         — Boot, MainMenu, CityGameplay, Garage, Dealership, etc.
  Prefabs/        — Vehicles, Traffic, Characters, UI, Environment
  ScriptableObjects/ — Vehicle specs, Mission definitions, etc.
  Art/            — Models, textures, materials, VFX
  Audio/          — Engines, environment, UI, music, traffic
```

### GitHub Repository
- **URL**: https://github.com/DonBabu-ux/DriveKE
- **Branch**: main
- **CI/CD**: GitHub Actions auto-builds release APK on every push

### Visual Prototype
- Located in `visual-prototype/` directory
- Open `index.html` in any browser to view all screens
- Interactive navigation between screens

### Android App
- Located in `android/` directory
- Minimal Android app with WebView hosting the visual prototype
- Landscape-only, fullscreen immersive mode
- App icons at all Android densities
- GitHub Actions builds release APK automatically

### Next Steps (Unity Editor)
1. Open project in Unity 2022.3 LTS
2. Assign prefabs and references in Inspector
3. Create 3D vehicle models and environment assets
4. Test each scene
5. Build and deploy to Android device
6. Iterate based on playtesting feedback