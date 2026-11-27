# Screen 09 — Driver Selection

Screen status: **specified and source skeleton ready; Unity Editor play-test pending**.

## 1. Layout

Landscape, full-screen driver selection screen. Left panel shows driver list with avatars. Right panel shows selected driver details and preview. Center shows 3D driver model in seated pose.

## 2. Background environment

A neutral showroom environment with:
- Soft lighting for character display.
- Simple backdrop (gradient or subtle pattern).
- Turntable platform for character preview.

## 3. 3D objects

- **Driver character**: 3D rigged character model in seated driving pose.
- **Turntable platform**: Circular platform with subtle lighting.
- **Character preview**: Full body view with zoom/rotate controls.

## 4. UI components

### 4.1. Left Panel — Driver List
- Scrollable list of available drivers.
- Each item: avatar thumbnail, name, unlock status.
- Selected driver highlighted.

### 4.2. Center — Character Preview
- 3D driver model on turntable.
- Rotate left/right buttons.
- Zoom in/out buttons.

### 4.3. Right Panel — Driver Details
- Driver name and gender.
- Outfit description.
- Unlock status and requirements.
- Select button (if unlocked).
- Unlock button (if locked, with cost).

### 4.4. Bottom Bar
- Back button (return to Main Menu).
- Select button (confirm selection).

## 5. Colours and materials

- **Background**: Neutral gray `#2A2A2A` with subtle gradient.
- **Platform**: Dark metal `#2C3E50`.
- **UI panels**: `#151A20` with 95% opacity.
- **Selected driver**: Orange `#FF6B18` highlight.
- **Locked driver**: Gray `#8A94A6` with lock icon.
- **Unlock button**: Orange `#FF6B18`.

## 6. Animations

- **Character rotation**: Smooth turntable rotation.
- **Character zoom**: Smooth FOV change.
- **Unlock animation**: Character appears from silhouette.
- **Selection confirmation**: Checkmark animation.

## 7. Interactions

- **Driver selection**: Tap driver in list → loads 3D preview.
- **Rotate**: Drag or buttons to rotate character.
- **Zoom**: Pinch or buttons to zoom.
- **Select**: Tap select → sets as active driver.
- **Unlock**: Tap unlock → deducts currency → unlocks driver.

## 8. Relationship with underlying game systems

- **DriverManager**: Provides driver list, unlock status, selection.
- **EconomyManager**: Validates unlock purchases.
- **SaveSystem**: Persists unlock status and selected driver.
- **AudioManager**: Plays selection/unlock sounds.
- **CameraController**: Orbit camera for character preview.