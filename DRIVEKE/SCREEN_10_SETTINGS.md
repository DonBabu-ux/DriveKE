# Screen 10 — Settings

Screen status: **specified and source skeleton ready; Unity Editor play-test pending**.

## 1. Layout

Landscape, full-screen settings panel. Left sidebar with settings categories. Right panel shows settings for the selected category. Bottom bar with back button.

## 2. Background environment

A simple dark background with subtle gradient. No 3D environment. Focus on UI clarity.

## 3. 3D objects

None. Settings screen is purely UI.

## 4. UI components

### 4.1. Left Sidebar — Categories
- **Audio**: Volume sliders, mute toggles.
- **Controls**: Touch/tilt steering, sensitivity, camera inertia.
- **Graphics**: Quality level, resolution, shadows, effects.
- **Gameplay**: Traffic density, fuel consumption, damage, weather.
- **Account**: Username, profile, save management.

### 4.2. Right Panel — Settings
- **Audio settings**: Master volume, music volume, SFX volume, engine volume sliders.
- **Control settings**: Touch/tilt toggle, steering sensitivity slider, camera inertia slider, vibration toggle.
- **Graphics settings**: Quality level (Low/Medium/High/Ultra), shadow quality, effect quality, anti-aliasing toggle.
- **Gameplay settings**: Traffic density slider, fuel consumption toggle, damage toggle, weather toggle, camera shake toggle.
- **Account settings**: Username input, save export/import, reset progress (with confirmation).

### 4.3. Bottom Bar
- **Back button**: Returns to previous screen.
- **Apply button**: Saves settings (auto-save on change).
- **Reset to defaults button**: Restores default settings.

## 5. Colours and materials

- **Background**: Dark charcoal `#0B0E11`.
- **Sidebar**: `#151A20` with 95% opacity.
- **Panel**: `#1D242C` with subtle border.
- **Sliders**: Orange `#FF6B18` thumb, gray track.
- **Toggles**: Orange `#FF6B18` when active.
- **Buttons**: `#1D242C` with orange hover.
- **Text**: White `#F5F7FA` primary, muted `#8A94A6` secondary.

## 6. Animations

- **Panel transition**: Slide in/out when switching categories.
- **Slider movement**: Smooth value change.
- **Toggle switch**: Smooth toggle animation.
- **Save confirmation**: Brief "Settings saved" toast.

## 7. Interactions

- **Category selection**: Tap category → shows settings.
- **Slider adjustment**: Drag slider → real-time preview (audio volume changes immediately).
- **Toggle**: Tap toggle → switches on/off.
- **Apply**: Tap apply → saves settings to SaveSystem.
- **Reset to defaults**: Tap → confirmation dialog → restores defaults.
- **Back**: Tap back → returns to previous screen.

## 8. Relationship with underlying game systems

- **SettingsManager**: Reads/writes all settings.
- **AudioManager**: Applies volume changes in real-time.
- **PerformanceManager**: Applies graphics quality changes.
- **SaveSystem**: Persists settings between sessions.
- **VehicleInputController**: Reads control settings (tilt steering, sensitivity).
- **CameraController**: Reads camera shake setting.
- **WeatherManager**: Reads weather toggle.
- **TrafficManager**: Reads traffic density setting.