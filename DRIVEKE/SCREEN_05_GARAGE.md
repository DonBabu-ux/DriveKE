# Screen 05 — Garage

Screen status: **specified and source skeleton ready; Unity Editor play-test pending**.

## 1. Layout

Landscape, full-screen 3D garage environment. The selected vehicle is placed inside a premium showroom with a display platform. UI panels overlay on the sides: left panel for vehicle selection, right panel for customization/repair/performance sections. Bottom bar for camera controls (rotate, zoom).

## 2. Background environment

A premium indoor garage/showroom with:
- Polished concrete floor with subtle reflections.
- Vehicle display platform (circular or rectangular, slightly elevated).
- Ambient lighting: soft overhead lights, accent lights on vehicle.
- Background elements: tool racks, tire stacks, workbenches, spare parts.
- Optional: repair station area with hydraulic lift, paint booth, customization bay.

No outdoor elements. Clean, controlled lighting environment.

## 3. 3D objects

- **Selected vehicle**: The player's currently owned vehicle, placed on the display platform. Supports swipe-to-rotate, pinch-to-zoom.
- **Display platform**: Circular or rectangular platform with subtle edge lighting.
- **Garage props**: Tool cabinets, tire racks, workbenches, spare parts, hydraulic lift (for repair section).
- **Lighting rigs**: Overhead spotlights, accent lights, underglow (optional for showcase).
- **Camera**: Orbit camera around vehicle, with zoom limits.

## 4. UI components

### 4.1. Left Panel — Vehicle Selection
- **"MY VEHICLES"** section header.
- Scrollable list of owned vehicles with thumbnail, name, status (Owned/Locked).
- Selected vehicle highlighted with orange border.
- Vehicle count display.

### 4.2. Right Panel — Sections
- **Section tabs**: MY VEHICLES, CUSTOMIZATION, PERFORMANCE, REPAIRS, VEHICLE DETAILS.
- **Customization sub-menu**: Paint color picker, wheel/rim selector, bumper/spoiler/mirror options, decal selector, number plate editor.
- **Performance sub-menu**: Engine upgrade levels, brake upgrade levels, tire upgrade levels, suspension upgrade levels, transmission upgrade levels.
- **Repairs sub-menu**: Damage display, repair cost calculator, repair button.
- **Vehicle Details sub-menu**: Full spec sheet (max speed, acceleration, handling, braking, weight, fuel capacity, efficiency, durability).

### 4.3. Bottom Bar
- **Rotate left/right buttons** (or swipe gesture).
- **Zoom in/out buttons** (or pinch gesture).
- **Headlight test button** (toggles headlights on/off).
- **Brake light test button** (toggles brake lights).
- **Engine start button** (plays engine sound, subtle vibration).
- **Paint preview button** (applies selected paint to vehicle).

### 4.4. Top Bar
- **Garage title**: "GARAGE".
- **Back button**: Returns to Main Menu.
- **Currency display**: "KSh 12,340".

## 5. Colours and materials

- **Garage floor**: Polished concrete `#3A3A3A` with reflection.
- **Display platform**: Dark metal `#2C3E50` with subtle orange edge glow.
- **Vehicle paint**: Per-vehicle color with clear coat shader.
- **UI panels**: `#151A20` with 95% opacity.
- **Section tabs**: `#1D242C` inactive, `#FF6B18` active.
- **Buttons**: `#1D242C` with orange hover.
- **Accent**: Electric blue `#22C1F2` for highlights.

## 6. Animations

- **Vehicle rotation**: Smooth orbit camera rotation (swipe or button).
- **Zoom**: Pinch or button, smooth FOV/distance change.
- **Paint application**: Color lerps over 0.5s when changed.
- **Headlight test**: Headlight intensity ramps up over 0.3s.
- **Engine start**: Subtle vehicle vibration, exhaust particle burst.
- **Panel transitions**: Slide in/out when switching sections.

## 7. Interactions

- **Swipe to rotate**: Horizontal drag rotates vehicle around Y-axis.
- **Pinch to zoom**: Two-finger pinch changes camera distance.
- **Vehicle selection**: Tap vehicle in list → loads it on platform.
- **Paint change**: Tap color → applies to vehicle (with cost deduction).
- **Wheel change**: Tap wheel → swaps wheel mesh (with cost).
- **Performance upgrade**: Tap upgrade → deducts currency, applies stat change.
- **Repair**: Tap repair → deducts repair cost, restores condition to 100%.
- **Headlight test**: Toggles headlights on/off.
- **Brake light test**: Toggles brake lights on/off.
- **Engine start**: Plays engine sound, subtle vibration.

## 8. Relationship with underlying game systems

- **VehicleManager**: Provides owned vehicles list, selected vehicle, purchase/ownership validation.
- **CustomizationManager**: Handles paint changes, wheel swaps, bumper/spoiler/mirror modifications. Validates costs and applies changes to vehicle prefab.
- **PerformanceManager**: Applies engine/brake/tire/suspension/transmission upgrades. Updates vehicle specs.
- **DamageSystem**: Calculates repair cost from actual damage. Restores condition on repair.
- **EconomyManager**: Validates transactions, deducts currency, prevents double-purchase.
- **AudioManager**: Plays engine sounds, UI clicks, upgrade sounds.
- **SaveSystem**: Persists customization changes, repair state, performance upgrades.
- **CameraController**: Orbit camera with zoom limits, smooth transitions.<|end|><|start|>write to=assistant<|channel|>analysis<|message|>Created file successfully: DRIVEKE/SCREEN_05_GARAGE.md