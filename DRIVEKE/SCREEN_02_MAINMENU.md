# Screen 02 — Main Menu

Screen status: **specified and source skeleton ready; Unity Editor play-test pending**.

## 1. Layout

Landscape 16:9 full-screen canvas. Top-centre 3D environment background. Primary navigation displayed vertically in the lower‑middle area. Player info displayed top‑right. Bottom‑centre contains a single prominent Start button.

## 2. Background environment

A detailed 3D showroom scene rendered to a RenderTarget and displayed as a textured full‑screen quad. The centre of the showroom hosts the player's currently selected vehicle (initially the MAMBA 100 starter) with subtle idle lighting, gentle rotational camera sweep, and environmental reflections. Ambient city ambient sound layer is audible. No UI overlay in the background — everything is 3D.

## 3. 3D objects

- Background environment showroom (static, rendered once per frame to texture, then used as material).
- Player's selected vehicle (instantiated from the VehicleManager spec; includes idle lighting, animated idle wheel rotation, and a subtle rotating camera orbit around the vehicle).
- No fake 2D sprites used for the background.

## 4. UI components

- **Top‑right player info panel**: username (string), driver level (progress bar + XP number), available cash (KSh numeric), owned vehicle count, current selected vehicle name.
- **Main navigation**: 8 vertically stacked buttons — PLAY, CAREER, FREE DRIVE, GARAGE, DEALERSHIP, DRIVERS, MISSIONS, SETTINGS.
- **Bottom‑centre Start / Play button**: larger than the navigation buttons, primary accent colour (#FF6B18).
- All buttons have transition animation: scale up on hover, subtle press‑down scaling, visible outline highlight.
- The panel background uses the UI theme panel colour (#151A20) with a slight soft‑shadow extrusion.

## 5. Colours and materials

- Background showroom: realistic charcoal/white/orange/blue palette consistent with the overall visual identity.
- Navigation panel: `#151A20` with 4 % alpha‑lifted accent along the top edge.
- Primary button: `#FF6B18` orange with white text.
- Secondary text: `#8A94A6` muted.
- All UI uses flat materials with very slight edge‑softness; no gradients, no drop‑shadows larger than 2 px.

## 6. Animations

- Vehicle idle lighting cycle (subtle color temperature shift).
- Camera orbit around the vehicle: smooth 3‑second circular motion at a moderate distance.
- Button hover: scale from 1.0 → 1.08 → 1.0.
- Button press: quick scale‑down to 0.96, then back.
- Panel text cross‑fade when profile updates.

## 7. Interactions

- Every navigation button loads its designated scene when pressed (Boot → 03_CityGameplay, 05_Garage, 06_Dealership, 07_DrivingSchool, 08_MissionResults, 02_MainMenu reload, 04_PauseMenu, 10_Settings).
- Main Menu itself can be returned to from any scene via a functional "Back" button that stops any active simulation and re‑loads the Main Menu.
- The player info panel updates live when the player selects a different vehicle in the Garage or Dealership.
- No decorative button that does nothing; every button has a visible, testable action.

## 8. Relationship with underlying game systems

- Main Menu reads live data from `ServiceLocator.Get<GameManager>()` to display username, level, XP, cash, owned vehicle count, and selected vehicle name.
- It queries `VehicleManager.GetSelectedSpec()` to know which vehicle to spawn in the 3D background.
- It registers with `GameEvents.PlayerCashChanged` and `GameEvents.RaisePlayerXpChanged` so the UI can refresh when the player earns/receives anything during gameplay.
- Scene transitions are performed by `SceneManagerController.LoadSceneRoutine()` which validates Build Settings presence and reports failures gracefully instead of a frozen loading screen.
- Audio: `AudioManager.PlayNotice()` on button press, `AudioManager.PlayConfirm()` on successful transition.