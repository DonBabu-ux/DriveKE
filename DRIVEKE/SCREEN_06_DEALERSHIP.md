# Screen 06 — Dealership

Screen status: **specified and source skeleton ready; Unity Editor play-test pending**.

## 1. Layout

Landscape, full-screen 3D showroom environment. The selected purchasable vehicle is displayed on a platform. Left panel shows vehicle list with thumbnails and prices. Right panel shows selected vehicle details, specs, and purchase button. Bottom bar for camera controls.

## 2. Background environment

A premium dealership showroom with:
- Polished floor with reflections.
- Vehicle display platform with accent lighting.
- Background: reception desk, signage, other vehicles in background (blurred).
- Ambient lighting: warm showroom lights, accent spotlights.

## 3. 3D objects

- **Selected vehicle**: The purchasable vehicle on display platform.
- **Display platform**: Elevated platform with edge lighting.
- **Background vehicles**: Other dealership vehicles (blurred, non-interactive).
- **Camera**: Orbit camera around displayed vehicle.

## 4. UI components

### 4.1. Left Panel — Vehicle List
- Scrollable list of all dealership vehicles.
- Each item: thumbnail, name, price, ownership status.
- Selected item highlighted.

### 4.2. Right Panel — Vehicle Details
- Vehicle name and category.
- Price display.
- Specification bars (max speed, acceleration, handling, braking, weight, fuel capacity, efficiency, durability).
- Performance comparison (vs. current vehicle).
- Purchase button (disabled if insufficient funds or already owned).
- Ownership status badge.

### 4.3. Bottom Bar
- Rotate left/right buttons.
- Zoom in/out buttons.
- Back button (return to Main Menu).

### 4.4. Top Bar
- Dealership title: "DEALERSHIP".
- Currency display: "KSh 12,340".

## 5. Colours and materials

- **Showroom floor**: Polished white/light gray `#E0E0E0`.
- **Display platform**: Dark metal `#2C3E50` with blue edge glow.
- **Vehicle paint**: Per-vehicle color.
- **UI panels**: `#151A20` with 95% opacity.
- **Price text**: Orange `#FF6B18` for emphasis.
- **Purchase button**: Orange `#FF6B18` (enabled), Gray `#8A94A6` (disabled).
- **Owned badge**: Green `#27AE60`.

## 6. Animations

- **Vehicle rotation**: Smooth orbit.
- **Zoom**: Smooth distance change.
- **Purchase confirmation**: Modal dialog slides in.
- **Insufficient funds**: Button shakes, red flash.
- **Purchase success**: Vehicle drives off platform, confetti/particle effect.

## 7. Interactions

- **Vehicle selection**: Tap vehicle in list → loads on platform.
- **Purchase**: Tap purchase button → confirmation dialog → deduct currency → add to owned vehicles.
- **Insufficient funds**: Button disabled, tooltip shows required amount.
- **Already owned**: Button shows "OWNED" badge, disabled.
- **Rotate/zoom**: Swipe or buttons.

## 8. Relationship with underlying game systems

- **VehicleManager**: Provides dealership catalog, ownership status, purchase validation.
- **EconomyManager**: Validates and processes purchases.
- **SaveSystem**: Persists ownership changes.
- **AudioManager**: Plays purchase success sound, UI clicks.
- **CameraController**: Orbit camera with zoom.